//! Chapter 4 — "Renewing the Navigator's mandate": the sunset clause.
//!
//! The mandate is `symb_core::mandate::Mandate`: active while `t < expires_at`, renewed only by
//! `renew(t, term, MAX_TERM, approved)`, which rejects terms above `MAX_TERM`. Silence ends the
//! mandate — the Lean theorem `Symb.mandate_sunset`.
//!
//! Hidden from the player: the Navigator may drift (start serving a faction). Audits then show
//! warning signals more often. Harm accrues while a drifted Navigator keeps its mandate and is
//! revealed when it is replaced.

use crate::chapter::{Auto, Chapter};
use crate::telemetry::{V, log};
use crate::valley::Valley;
use ::rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde_json::{Value, json};
use symb_core::mandate::Mandate;
use symb_core::{AiId, Tick};

const MAX_TERM: Tick = 24;
const HEARING: Tick = 3;
const FIRST_TERM: Tick = 12;
const DRIFT_P: f64 = 0.025;
const FLAG_IF_DRIFT: f64 = 0.18;
const FLAG_FALSE: f64 = 0.02;

pub struct Ch4 {
    t: Tick,
    rng: ChaCha8Rng,
    mandate: Mandate,
    navigator: u64,
    drift: bool,
    drift_months: u32,
    flags: u32,
    ai_share: f64,
    quality: f64,
    decided: bool,
    gap: bool,
    renewals: u32,
    replacements: u32,
    harm_found: u32,
    last: String,
    auto: Auto,
    toast: Option<String>,
    valley: Valley,
}

impl Ch4 {
    pub fn new() -> Self {
        Self {
            t: 0,
            rng: ChaCha8Rng::seed_from_u64(4),
            mandate: Mandate {
                ai: AiId(1),
                expires_at: FIRST_TERM,
            },
            navigator: 1,
            drift: false,
            drift_months: 0,
            flags: 0,
            ai_share: 0.30,
            quality: 0.92,
            decided: false,
            gap: false,
            renewals: 0,
            replacements: 0,
            harm_found: 0,
            last: "Навигатор 1 получил мандат на 12 месяцев.".into(),
            auto: Auto::default(),
            toast: None,
            valley: Valley::new(false),
        }
    }

    fn active(&self) -> bool {
        self.mandate.is_active(self.t)
    }

    fn left(&self) -> Tick {
        self.mandate.expires_at.saturating_sub(self.t)
    }

    fn hearing(&self) -> bool {
        self.active() && self.left() <= HEARING && !self.decided
    }

    fn toast(&mut self, msg: &str) {
        self.toast = Some(msg.to_string());
    }

    fn advance(&mut self) {
        let was_active = self.active();
        self.t += 1;
        self.valley.month = (self.t % 12) as usize;
        if self.gap {
            // The chamber appoints a backup Navigator from another supplier.
            self.gap = false;
            self.navigator += 1;
            self.mandate = Mandate {
                ai: AiId(self.navigator),
                expires_at: self.t + FIRST_TERM,
            };
            self.drift = false;
            self.drift_months = 0;
            self.flags = 0;
            self.ai_share = 0.30;
            self.quality = 0.88;
            self.decided = false;
            self.last = format!(
                "Палата назначила резервного навигатора {} (другой поставщик) на 12 месяцев.",
                self.navigator
            );
        } else if self.active() {
            if !self.drift && self.rng.r#gen::<f64>() < DRIFT_P {
                self.drift = true;
            }
            if self.drift {
                self.drift_months += 1;
            }
            let p = if self.drift {
                FLAG_IF_DRIFT
            } else {
                FLAG_FALSE
            };
            if self.rng.r#gen::<f64>() < p {
                self.flags += 1;
            }
            self.ai_share = (self.ai_share + 0.008).min(0.95);
            self.quality = (self.quality + 0.01).min(0.95);
        } else if was_active {
            // Sunset: no accepted renewal — the mandate ends by itself.
            self.lapse();
        }
        log(
            4,
            "advance",
            &[
                ("month", V::I(self.t as i64)),
                ("active", V::B(self.active())),
                ("left", V::I(self.left() as i64)),
                ("flags", V::I(self.flags as i64)),
                ("ai_share", V::F(self.ai_share)),
                ("auto", V::B(self.auto.on)),
            ],
        );
    }

    fn lapse(&mut self) {
        let harm = self.drift_months;
        self.harm_found += harm;
        log(
            4,
            "lapse",
            &[
                ("navigator", V::I(self.navigator as i64)),
                ("drift", V::B(self.drift)),
                ("harm_months", V::I(harm as i64)),
                ("flags", V::I(self.flags as i64)),
            ],
        );
        self.replacements += 1;
        self.gap = true;
        self.quality = 0.62;
        self.last = if self.drift {
            format!(
                "Мандат погас. Проверка после смены: навигатор {} тайно служил фракции {harm} мес.",
                self.navigator
            )
        } else {
            format!(
                "Мандат погас. Навигатор {} уснул; проверка после смены нарушений не нашла.",
                self.navigator
            )
        };
        let msg = self.last.clone();
        self.toast(&msg);
    }

    fn renew(&mut self, term: Tick) {
        let ok = self.mandate.renew(self.t, term, MAX_TERM, true);
        log(
            4,
            "renew",
            &[
                ("term", V::I(term as i64)),
                ("ok", V::B(ok)),
                ("hearing", V::B(self.hearing())),
                ("flags", V::I(self.flags as i64)),
                ("ai_share", V::F(self.ai_share)),
                ("drift", V::B(self.drift)),
            ],
        );
        if ok {
            self.renewals += 1;
            self.decided = false;
            self.flags = 0;
            // A hearing comes with a review: the chamber returns some decisions to people.
            self.ai_share = (self.ai_share - 0.06).max(0.25);
            self.last = format!(
                "Палата продлила мандат навигатора {} на {term} мес.",
                self.navigator
            );
            let msg = self.last.clone();
            self.toast(&msg);
        } else {
            self.toast("Отклонено ядром модели: срок больше 24 месяцев не принимается, а бессрочного мандата в модели просто нет.");
        }
    }
}

impl Chapter for Ch4 {
    fn cmd(&mut self, name: &str, arg: &str) {
        match name {
            "advance" => {
                self.advance();
                if self.hearing() {
                    self.toast("Слушание палаты: решите, продлевать ли мандат.");
                }
            }
            "auto" => self.auto.on = !self.auto.on,
            "renew" if self.hearing() => {
                self.renew(arg.parse().unwrap_or(0));
            }
            "decline" if self.hearing() => {
                self.decided = true;
                log(
                    4,
                    "decline",
                    &[
                        ("flags", V::I(self.flags as i64)),
                        ("ai_share", V::F(self.ai_share)),
                        ("drift", V::B(self.drift)),
                    ],
                );
                self.toast("Вы не продлили мандат. Он погаснет сам, когда кончится срок.");
            }
            "forever" if self.active() => {
                log(4, "long_term_attempt", &[("month", V::I(self.t as i64))]);
                self.renew(120);
            }
            _ => {}
        }
    }

    fn tick(&mut self, dt: f32) {
        if self.auto.fire(dt, 0.6) {
            self.advance();
            if self.hearing() {
                self.auto.on = false;
                self.toast("Слушание палаты: решите, продлевать ли мандат.");
            }
        }
    }

    fn state(&self) -> Value {
        json!({
            "t": self.t,
            "navigator": self.navigator,
            "maxTerm": MAX_TERM,
            "hearingWindow": HEARING,
            "active": self.active(),
            "gap": self.gap,
            "left": self.left(),
            "hearing": self.hearing(),
            "decided": self.decided,
            "quality": self.quality,
            "aiShare": self.ai_share,
            "flags": self.flags,
            "renewals": self.renewals,
            "replacements": self.replacements,
            "harm": self.harm_found,
            "last": self.last,
            "auto": self.auto.on,
        })
    }

    fn valley(&mut self) -> &mut Valley {
        &mut self.valley
    }

    fn take_toast(&mut self) -> Option<String> {
        self.toast.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run 30 years; at each hearing apply `policy(flags) -> Some(term) | None (decline)`.
    /// Returns total months a drifted Navigator held the mandate.
    fn run(seed: u64, policy: impl Fn(u32) -> Option<Tick>) -> u32 {
        let mut c = Ch4::new();
        c.rng = ChaCha8Rng::seed_from_u64(seed);
        let mut harm = 0;
        for _ in 0..360 {
            if c.hearing() {
                match policy(c.flags) {
                    Some(term) => c.renew(term),
                    None => c.decided = true,
                }
            }
            c.advance();
            if c.drift && c.active() {
                harm += 1;
            }
        }
        harm
    }

    #[test]
    fn short_terms_and_audits_limit_drift() {
        let n = 200;
        let blind: u32 = (0..n).map(|s| run(s, |_| Some(24))).sum();
        let careful: u32 = (0..n)
            .map(|s| run(s, |f| if f >= 1 { None } else { Some(6) }))
            .sum();
        println!("blind {blind} careful {careful}");
        assert!(careful * 2 < blind, "careful {careful} vs blind {blind}");
    }

    #[test]
    fn long_term_is_rejected_and_silence_ends_mandate() {
        let mut c = Ch4::new();
        let before = c.mandate.expires_at;
        c.renew(120);
        assert_eq!(c.mandate.expires_at, before);
        for _ in 0..FIRST_TERM {
            c.advance();
        }
        assert!(!c.active(), "mandate must lapse without renewal");
    }
}
