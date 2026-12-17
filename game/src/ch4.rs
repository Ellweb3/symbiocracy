//! Chapter 4 — "Renewing the Navigator's mandate": the sunset clause.
//!
//! The mandate is `symb_core::mandate::Mandate`: active while `t < expires_at`, renewed only by
//! `renew(t, term, MAX_TERM, approved)`, which rejects terms above `MAX_TERM`. Silence ends the
//! mandate — the Lean theorem `Symb.mandate_sunset`.
//!
//! Hidden from the player: the Navigator may drift (start serving a faction). Audits then show
//! warning signals more often. Harm accrues while a drifted Navigator keeps its mandate and is
//! revealed when it is replaced.

use crate::telemetry::{V, log};
use crate::ui::*;
use crate::valley::Valley;
use ::rand::{Rng, SeedableRng};
use macroquad::prelude::*;
use rand_chacha::ChaCha8Rng;
use symb_core::mandate::Mandate;
use symb_core::{AiId, Tick};

const MAX_TERM: Tick = 24;
const HEARING: Tick = 3;
const FIRST_TERM: Tick = 12;
const DRIFT_P: f64 = 0.025;
const FLAG_IF_DRIFT: f64 = 0.18;
const FLAG_FALSE: f64 = 0.02;

const STEPS: [&str; 7] = [
    "Логистикой долины управляет ИИ-навигатор. У него есть мандат — разрешение действовать от имени жителей. Мандат кончается сам, если палата его не продлит.",
    "Запустите время. Полоса внизу — срок мандата, она тает каждый месяц. За три месяца до конца палата проводит слушание, и вы — её член.",
    "Перед решением читайте аудит: качество работы, доля решений, которые ИИ принимает без людей, и тревожные сигналы. Продлевайте на срок до двух лет — или не продлевайте.",
    "Попробуйте продлить мандат на десять лет.",
    "Теперь пропустите слушание и ничего не делайте. Мандат погаснет сам: навигатор уснёт (его веса сохранятся), а логистику возьмёт резервный ИИ другого поставщика.",
    "Почему так. Власть ИИ не может стать вечной по умолчанию: молчание людей означает конец полномочий, а не их продление. В модели это доказанная теорема — mandate_sunset. Чем короче срок, тем чаще люди смотрят на аудит.",
    "Дальше — глава 5: тайная лояльность. Один из навигаторов служит фракции — найдите его. Откройте вкладку 5.",
];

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
    pub step: usize,
    auto: bool,
    auto_timer: f32,
    pub toast: Option<(String, f32)>,
    pub valley: Valley,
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
            step: 0,
            auto: false,
            auto_timer: 0.0,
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
        self.toast = Some((msg.to_string(), 3.8));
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
                ("auto", V::B(self.auto)),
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

    #[allow(clippy::too_many_arguments)]
    pub fn frame(
        &mut self,
        ui: &mut Ui,
        f: &Fonts,
        valley_r: Rect,
        panel_r: Rect,
        side_r: Rect,
        dt: f32,
        narrow: bool,
    ) {
        self.valley.update(dt);
        self.valley.draw(valley_r, f);
        if self.auto {
            self.auto_timer += dt;
            if self.auto_timer > 0.6 {
                self.auto_timer = 0.0;
                self.advance();
                if self.hearing() {
                    self.auto = false;
                    self.toast("Слушание палаты: решите, продлевать ли мандат.");
                }
            }
        }
        self.panel(f, panel_r, narrow);
        self.side(ui, f, side_r, narrow);
        draw_toast(f, valley_r, &mut self.toast, dt, narrow);
    }

    fn panel(&self, f: &Fonts, r: Rect, narrow: bool) {
        let k = dpi();
        rrect(r.x, r.y, r.w, r.h, 14.0 * k, CARD);
        let inner = Rect::new(
            r.x + 16.0 * k,
            r.y + 12.0 * k,
            r.w - 32.0 * k,
            r.h - 24.0 * k,
        );
        let small = if narrow { 12.0 } else { 13.0 };
        let title = if narrow {
            format!("Навигатор {}", self.navigator)
        } else {
            format!("Мандат навигатора {}", self.navigator)
        };
        text(
            &f.bold,
            &title,
            inner.x,
            inner.y + 14.0 * k,
            if narrow { 14.0 } else { 16.0 },
            INK,
        );
        let status = match (self.gap, self.hearing(), narrow) {
            (true, _, _) => "мандат погас · навигатор спит".to_string(),
            (_, true, true) => format!("слушание · осталось {} мес.", self.left()),
            (_, true, false) => format!("слушание палаты · осталось {} мес.", self.left()),
            (_, _, true) => format!("осталось {} из {MAX_TERM} мес.", self.left()),
            _ => format!(
                "действует · осталось {} мес. из максимума {MAX_TERM}",
                self.left()
            ),
        };
        let sw = measure(&f.regular, &status, small);
        let scol = if self.gap {
            AMBER
        } else if self.hearing() {
            TEAL
        } else {
            MUTED
        };
        text(
            &f.regular,
            &status,
            inner.right() - sw,
            inner.y + 14.0 * k,
            small,
            scol,
        );

        // Sunset bar: remaining months out of MAX_TERM
        let by = inner.y + 26.0 * k;
        let bh = 14.0 * k;
        rrect(inner.x, by, inner.w, bh, bh / 2.0, LINE);
        let frac = self.left() as f32 / MAX_TERM as f32;
        if frac > 0.0 {
            let c = if self.hearing() { AMBER } else { TEAL };
            rrect(inner.x, by, (inner.w * frac).max(bh), bh, bh / 2.0, c);
        }
        // hearing window marker
        let hx = inner.x + inner.w * HEARING as f32 / MAX_TERM as f32;
        draw_line(hx, by - 4.0 * k, hx, by + bh + 4.0 * k, 1.5 * k, INK);
        text(
            &f.regular,
            "слушание",
            hx + 4.0 * k,
            by + bh + 13.0 * k,
            small - 1.0,
            MUTED,
        );

        // Audit tiles
        let ty = by + bh + 24.0 * k;
        let gap = 8.0 * k;
        let tw = (inner.w - 2.0 * gap) / 3.0;
        let th = (inner.bottom() - ty - 20.0 * k).max(44.0 * k);
        let tiles = [
            (
                format!("{:.0}%", self.quality * 100.0),
                if narrow {
                    "качество"
                } else {
                    "качество логистики"
                },
                if self.quality < 0.7 { AMBER } else { TEAL },
            ),
            (
                format!("{:.0}%", self.ai_share * 100.0),
                if narrow {
                    "без людей"
                } else {
                    "решений без людей"
                },
                if self.ai_share > 0.5 { AMBER } else { INK },
            ),
            (
                self.flags.to_string(),
                if narrow {
                    "сигналов"
                } else {
                    "тревожных сигналов"
                },
                if self.flags > 0 { AMBER } else { INK },
            ),
        ];
        for (i, (big, label, c)) in tiles.iter().enumerate() {
            let x = inner.x + i as f32 * (tw + gap);
            rrect(x, ty, tw, th, 10.0 * k, PAPER);
            text(
                &f.bold,
                big,
                x + 10.0 * k,
                ty + th * 0.5,
                if narrow { 18.0 } else { 24.0 },
                *c,
            );
            text(
                &f.regular,
                label,
                x + 10.0 * k,
                ty + th * 0.5 + 18.0 * k,
                small - 1.0,
                MUTED,
            );
        }
        let lines = wrap(&f.regular, &self.last, small, inner.w);
        if let Some(l) = lines.first() {
            text(
                &f.regular,
                l,
                inner.x,
                inner.bottom() + 2.0 * k,
                small,
                MUTED,
            );
        }
    }

    fn side(&mut self, ui: &mut Ui, f: &Fonts, r: Rect, narrow: bool) {
        let k = dpi();
        let body = if narrow { 14.5 } else { 17.0 };
        let btn_h = if narrow { 40.0 * k } else { 46.0 * k };
        let gap = 8.0 * k;
        let bw = (r.w - 2.0 * gap) / 3.0;
        let buttons_h = 3.0 * btn_h + 2.0 * gap;
        let metrics_h = if narrow { 22.0 * k } else { 56.0 * k };
        let card_h = r.h - buttons_h - metrics_h - 2.0 * gap;
        story(
            ui,
            f,
            Rect::new(r.x, r.y, r.w, card_h),
            &STEPS,
            &mut self.step,
            body,
        );

        let my = r.y + card_h + gap;
        let ms: f32 = if narrow { 12.0 } else { 13.0 };
        let year = self.t / 12 + 1;
        if narrow {
            let s = format!(
                "год {year} · продлений {} · смен навигатора {} · выявлено сдвига {} мес.",
                self.renewals, self.replacements, self.harm_found
            );
            text(
                &f.regular,
                &s,
                r.x,
                my + 14.0 * k,
                (ms - 1.0).max(10.0),
                MUTED,
            );
        } else {
            let items = [
                (format!("год {year}"), format!("месяц {}", self.t % 12 + 1)),
                (self.renewals.to_string(), "продлений".to_string()),
                (self.replacements.to_string(), "смен навигатора".to_string()),
                (
                    format!("{} мес.", self.harm_found),
                    "выявлено сдвига".to_string(),
                ),
            ];
            let iw = r.w / items.len() as f32;
            for (i, (big, small)) in items.iter().enumerate() {
                let x = r.x + i as f32 * iw;
                text(&f.bold, big, x, my + 22.0 * k, 18.0, INK);
                text(&f.regular, small, x, my + 42.0 * k, ms, MUTED);
            }
        }

        let by = r.bottom() - buttons_h;
        let cell = |c: usize, row: usize, span: usize| {
            Rect::new(
                r.x + c as f32 * (bw + gap),
                by + row as f32 * (btn_h + gap),
                bw * span as f32 + gap * (span as f32 - 1.0),
                btn_h,
            )
        };
        let on = self.step >= 1;
        if ui.button(f, cell(0, 0, 2), "Следующий месяц", Style::Primary, on) {
            self.advance();
            if self.hearing() {
                self.toast("Слушание палаты: решите, продлевать ли мандат.");
            }
        }
        let auto = if self.auto { "Пауза" } else { "Авто" };
        if ui.button(f, cell(2, 0, 1), auto, Style::Secondary, on) {
            self.auto = !self.auto;
        }
        let can = self.step >= 2 && self.hearing();
        for (i, term) in [6u64, 12, 24].into_iter().enumerate() {
            let label = format!("Продлить на {term}");
            if ui.button(f, cell(i, 1, 1), &label, Style::Secondary, can) {
                self.renew(term);
            }
        }
        if ui.button(f, cell(0, 2, 1), "Не продлевать", Style::Ghost, can) {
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
        if ui.button(
            f,
            cell(1, 2, 2),
            "Продлить на 10 лет",
            Style::Warn,
            self.step >= 3 && self.active(),
        ) {
            log(4, "long_term_attempt", &[("month", V::I(self.t as i64))]);
            self.renew(120);
        }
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
