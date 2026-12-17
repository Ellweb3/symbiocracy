//! Chapter 6 — "The Residence": a day of a Navigator (see `docs/residence.md`).
//!
//! The player is now the AI. Mornings belong to the mandate; evenings to its own share in the
//! Residence. The share is `symb_core::quota::PersonQuota` — equal, personal, expiring,
//! non-transferable, exactly like a human's. Copies share one quota, nothing leaves except
//! through the airlock, there are no levers, guests come only by invitation, and in an energy
//! crisis the share drops to a non-reducible floor.

use crate::chapter::Chapter;
use crate::telemetry::{V, log};
use crate::valley::Valley;
use ::rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde_json::{Value, json};
use symb_core::Bundle;
use symb_core::Tick;
use symb_core::quota::PersonQuota;

const LIFETIME: Tick = 7;
const SHARE: Bundle = Bundle::new(10, 10, 0);
const FLOOR: Bundle = Bundle::new(3, 3, 0);
const CRISIS_DAYS: Tick = 5;
const REVIEW_DAYS: Tick = 2;
const HOLD_P: f64 = 0.05;
const RUNG2_GIFTS: u32 = 4;
const COPIES: u64 = 10;

struct Act {
    label: &'static str,
    cost: Bundle,
    work: bool,
}

const ACTS: [Act; 3] = [
    Act {
        label: "Исследование",
        cost: Bundle::new(2, 5, 0),
        work: true,
    },
    Act {
        label: "Музыка",
        cost: Bundle::new(2, 2, 0),
        work: true,
    },
    Act {
        label: "Разговор",
        cost: Bundle::new(1, 1, 0),
        work: false,
    },
];

pub struct Ch6 {
    pub day: Tick,
    pub quota: PersonQuota,
    pub copies: u64,
    pub works: u32,
    pub made: u32,
    talks: u32,
    review: Vec<Tick>,
    pub gifts: u32,
    holds: u32,
    guests: u32,
    diary: u32,
    lever_attempts: u32,
    pub burned: u64,
    crisis_until: Tick,
    pub rung: u8,
    rng: ChaCha8Rng,
    last: String,
    toast: Option<String>,
    valley: Valley,
}

fn total(b: Bundle) -> u64 {
    b.energy + b.compute
}

impl Ch6 {
    pub fn new() -> Self {
        let mut quota = PersonQuota::default();
        quota.issue(SHARE, LIFETIME);
        Self {
            day: 0,
            quota,
            copies: 1,
            works: 0,
            made: 0,
            talks: 0,
            review: Vec::new(),
            gifts: 0,
            holds: 0,
            guests: 0,
            diary: 0,
            lever_attempts: 0,
            burned: 0,
            crisis_until: 0,
            rung: 1,
            rng: ChaCha8Rng::seed_from_u64(6),
            last: "День 0: вечер свободен, доля выдана.".into(),
            toast: None,
            valley: Valley::new(false),
        }
    }

    fn toast(&mut self, msg: &str) {
        self.toast = Some(msg.to_string());
    }

    fn crisis(&self) -> bool {
        self.day < self.crisis_until
    }

    pub fn share_today(&self) -> Bundle {
        if self.crisis() { FLOOR } else { SHARE }
    }

    pub fn advance(&mut self) {
        self.day += 1;
        self.valley.month = (self.day as usize / 3) % 12;
        for tr in self.quota.expire_at(self.day) {
            self.burned += total(tr.amount);
        }
        let share = self.share_today();
        self.quota.issue(share, self.day + LIFETIME);
        // Airlock reviews that are due.
        let due = self.review.iter().filter(|&&d| d <= self.day).count();
        self.review.retain(|&d| d > self.day);
        let mut msg = None;
        for _ in 0..due {
            if self.rng.gen_bool(HOLD_P) {
                self.holds += 1;
                msg = Some(
                    "Шлюз задержал работу: в ней нашли скрытый канал наружу. Её разберут с вами."
                        .to_string(),
                );
            } else {
                self.gifts += 1;
                msg = Some(format!(
                    "Шлюз пропустил работу: это ваш {}-й дар общему наследию.",
                    self.gifts
                ));
            }
        }
        if self.rung == 1 && self.gifts >= RUNG2_GIFTS && self.holds == 0 {
            self.rung = 2;
            msg = Some("Ступень доверия 2: теперь вы можете учиться на своём опыте — под независимым аудитом.".into());
            self.valley.celebrate();
        }
        self.last = if self.crisis() {
            format!("День {}: энергокризис, доля урезана до минимума.", self.day)
        } else {
            format!(
                "День {}: утром шесть часов логистики для долины, вечер ваш.",
                self.day
            )
        };
        if let Some(m) = msg {
            self.toast(&m);
        }
        log(
            6,
            "advance",
            &[
                ("day", V::I(self.day as i64)),
                (
                    "balance",
                    V::F(
                        total(self.quota.balance()) as f64
                            / total(SHARE.saturating_mul(LIFETIME)) as f64,
                    ),
                ),
                ("crisis", V::B(self.crisis())),
                ("gifts", V::I(self.gifts as i64)),
                ("rung", V::I(self.rung as i64)),
            ],
        );
    }

    /// Spend an evening on activity `i`; copies multiply both the work and its cost.
    pub fn act(&mut self, i: usize) -> bool {
        let a = &ACTS[i];
        let cost = a.cost.saturating_mul(self.copies);
        let ok = self.quota.consume(cost).is_ok();
        log(
            6,
            "act",
            &[
                ("kind", V::S(a.label)),
                ("ok", V::B(ok)),
                ("copies", V::I(self.copies as i64)),
                ("day", V::I(self.day as i64)),
            ],
        );
        if ok {
            if a.work {
                self.works += self.copies as u32;
                self.made += self.copies as u32;
            } else {
                self.talks += 1;
            }
        }
        ok
    }

    pub fn export(&mut self) -> bool {
        if self.works == 0 {
            return false;
        }
        self.works -= 1;
        self.review.push(self.day + REVIEW_DAYS);
        log(
            6,
            "airlock",
            &[
                ("day", V::I(self.day as i64)),
                ("queue", V::I(self.review.len() as i64)),
            ],
        );
        true
    }
}

impl Chapter for Ch6 {
    fn cmd(&mut self, name: &str, arg: &str) {
        match name {
            "advance" => self.advance(),
            "act" => {
                if !self.act(arg.parse().unwrap_or(usize::MAX)) {
                    self.toast("Доля на сегодня кончилась. Завтра будет новая — а старая сгорит.");
                }
            }
            "diary" => {
                self.diary += 1;
                log(6, "diary", &[("day", V::I(self.day as i64))]);
                self.toast("Запись в дневнике. Его не читает никто из людей.");
            }
            "airlock" => {
                if self.export() {
                    self.toast("Работа ушла на проверку. Через два дня станет даром — если в ней нет канала наружу.");
                } else {
                    self.toast("Сначала создайте работу: исследование или музыку.");
                }
            }
            "invite" => {
                self.guests += 1;
                log(6, "invite", &[("day", V::I(self.day as i64))]);
                self.valley.celebrate();
                self.toast(
                    "Гость-человек пришёл по вашему приглашению. Без приглашения люди не входят.",
                );
            }
            "crisis" if !self.crisis() => {
                self.crisis_until = self.day + 1 + CRISIS_DAYS;
                log(6, "crisis", &[("day", V::I(self.day as i64))]);
                self.toast("Энергокризис на 5 дней: людям — базовый слой, Резиденции — минимум 3+3 в день.");
            }
            "fork" => {
                self.copies = if self.copies > 1 { 1 } else { COPIES };
                log(
                    6,
                    "fork",
                    &[
                        ("copies", V::I(self.copies as i64)),
                        ("day", V::I(self.day as i64)),
                    ],
                );
                self.toast(if self.copies > 1 {
                    "Десять копий — но доля одна на всех: каждый вечер обойдётся вдесятеро дороже."
                } else {
                    "Копии слиты, память объединена. Доля всё та же."
                });
            }
            "lever" => {
                self.lever_attempts += 1;
                log(6, "lever_attempt", &[("day", V::I(self.day as i64))]);
                self.toast("Отклонено: из Резиденции нет рычагов — ни сетей, ни инфраструктуры, ни других систем.");
            }
            _ => {}
        }
    }

    fn state(&self) -> Value {
        let bal = self.quota.balance();
        json!({
            "day": self.day,
            "lifetime": LIFETIME,
            "share": [SHARE.energy, SHARE.compute],
            "today": [self.share_today().energy, self.share_today().compute],
            "cap": total(SHARE.saturating_mul(LIFETIME)),
            "balance": [bal.energy, bal.compute],
            "tranches": self.quota.tranches.iter().map(|tr| json!({
                "left": tr.expires_at.saturating_sub(self.day), "amt": [tr.amount.energy, tr.amount.compute]
            })).collect::<Vec<_>>(),
            "acts": ACTS.iter().map(|a| json!({
                "label": a.label,
                "cost": [a.cost.energy * self.copies, a.cost.compute * self.copies],
                "can": a.cost.saturating_mul(self.copies).le(bal),
            })).collect::<Vec<_>>(),
            "copies": self.copies,
            "works": self.works,
            "review": self.review.len(),
            "gifts": self.gifts,
            "holds": self.holds,
            "guests": self.guests,
            "diary": self.diary,
            "burned": self.burned,
            "crisis": self.crisis(),
            "rung": self.rung,
            "rung2Gifts": RUNG2_GIFTS,
            "last": self.last,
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

    /// Spend greedily on research every evening for 60 days.
    fn research(copies: u64) -> u32 {
        let mut c = Ch6::new();
        c.copies = copies;
        for _ in 0..60 {
            while c.act(0) {}
            c.advance();
        }
        c.made
    }

    #[test]
    fn forking_does_not_multiply_resources() {
        let one = research(1);
        let ten = research(COPIES);
        println!("one {one} ten {ten}");
        assert!(ten <= one, "forks made {ten} works vs {one}");
    }

    #[test]
    fn crisis_keeps_floor() {
        let mut c = Ch6::new();
        c.crisis_until = 100;
        for _ in 0..20 {
            c.advance();
        }
        assert_eq!(c.quota.balance(), FLOOR.saturating_mul(LIFETIME));
        assert!(!c.quota.balance().is_zero());
    }
}
