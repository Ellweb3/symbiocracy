//! Chapter 1 — "Quotas that burn": the second contour of the Charter.
//!
//! The quota rules are not reimplemented: every issue / expire / consume goes through
//! `symb_core::quota::PersonQuota`, the same code the simulator uses.

use crate::chapter::{Auto, Chapter};
use crate::telemetry::{V, log};
use crate::valley::Valley;
use serde_json::{Value, json};
use symb_core::quota::PersonQuota;
use symb_core::{Bundle, Tick};

pub const LIFETIME: Tick = 14;
pub const ISSUE: Bundle = Bundle::new(30, 20, 10);

pub struct Spend {
    pub label: &'static str,
    pub cost: Bundle,
}

pub const SPENDS: [Spend; 3] = [
    Spend {
        label: "Поездка к морю",
        cost: Bundle::new(45, 5, 25),
    },
    Spend {
        label: "Мастерская",
        cost: Bundle::new(30, 15, 10),
    },
    Spend {
        label: "Проект с ИИ",
        cost: Bundle::new(10, 60, 0),
    },
];

fn total(b: Bundle) -> u64 {
    b.energy + b.compute + b.land
}

fn cap() -> Bundle {
    ISSUE.saturating_mul(LIFETIME)
}

fn bundle(b: Bundle) -> Value {
    json!([b.energy, b.compute, b.land])
}

pub struct Ch1 {
    pub t: Tick,
    pub quota: PersonQuota,
    consumed: u64,
    burned: u64,
    rejected: u32,
    /// Expiry ticks of the tranches that burned on the last month (for the burn animation).
    just_burned: Vec<Tick>,
    auto: Auto,
    toast: Option<String>,
    valley: Valley,
}

impl Ch1 {
    pub fn new() -> Self {
        let mut quota = PersonQuota::default();
        quota.issue(ISSUE, LIFETIME);
        Self {
            t: 0,
            quota,
            consumed: 0,
            burned: 0,
            rejected: 0,
            just_burned: Vec::new(),
            auto: Auto::default(),
            toast: None,
            valley: Valley::new(false),
        }
    }

    fn balance_ratio(&self) -> f64 {
        total(self.quota.balance()) as f64 / total(cap()) as f64
    }

    /// One month passes: the referee expires old tranches and issues a new one.
    pub fn advance(&mut self) {
        self.t += 1;
        self.just_burned.clear();
        for tr in self.quota.expire_at(self.t) {
            self.burned += total(tr.amount);
            self.just_burned.push(tr.expires_at);
        }
        self.quota.issue(ISSUE, self.t + LIFETIME);
        self.valley.month = (self.t % 12) as usize;
        log(
            1,
            "advance",
            &[
                ("month", V::I(self.t as i64)),
                ("balance", V::F(self.balance_ratio())),
                ("auto", V::B(self.auto.on)),
            ],
        );
    }

    fn spend(&mut self, i: usize) {
        let Some(s) = SPENDS.get(i) else { return };
        let ok = self.quota.consume(s.cost).is_ok();
        log(
            1,
            "spend",
            &[
                ("kind", V::S(s.label)),
                ("ok", V::B(ok)),
                ("month", V::I(self.t as i64)),
                ("balance", V::F(self.balance_ratio())),
            ],
        );
        if ok {
            self.consumed += total(s.cost);
            self.valley.celebrate();
            self.toast = Some(format!("{}: списано с самых старых долей", s.label));
        } else {
            self.toast = Some("Не хватает квоты. Подождите месяц-другой.".into());
        }
    }
}

impl Chapter for Ch1 {
    fn cmd(&mut self, name: &str, arg: &str) {
        match name {
            "advance" => self.advance(),
            "auto" => {
                self.auto.on = !self.auto.on;
                log(
                    1,
                    "auto",
                    &[("on", V::B(self.auto.on)), ("month", V::I(self.t as i64))],
                );
            }
            "spend" => self.spend(arg.parse().unwrap_or(usize::MAX)),
            "transfer" => {
                self.rejected += 1;
                log(
                    1,
                    "transfer_attempt",
                    &[
                        ("month", V::I(self.t as i64)),
                        ("balance", V::F(self.balance_ratio())),
                    ],
                );
                self.toast = Some("Такой операции не существует. Квоты нельзя передать, продать или подарить — поэтому их нельзя превратить в богатство или власть.".into());
            }
            _ => {}
        }
    }

    fn tick(&mut self, dt: f32) {
        if self.auto.fire(dt, 0.55) {
            self.advance();
        }
    }

    fn state(&self) -> Value {
        let bal = self.quota.balance();
        json!({
            "t": self.t,
            "lifetime": LIFETIME,
            "issue": bundle(ISSUE),
            "cap": bundle(cap()),
            "balance": bundle(bal),
            "ratio": self.balance_ratio(),
            "tranches": self.quota.tranches.iter().map(|tr| json!({
                "exp": tr.expires_at, "left": tr.expires_at.saturating_sub(self.t), "amt": bundle(tr.amount)
            })).collect::<Vec<_>>(),
            "burnedNow": self.just_burned,
            "spends": SPENDS.iter().map(|s| json!({
                "label": s.label, "cost": bundle(s.cost), "can": s.cost.le(bal)
            })).collect::<Vec<_>>(),
            "consumed": self.consumed,
            "burned": self.burned,
            "rejected": self.rejected,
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

    #[test]
    fn balance_never_exceeds_cap() {
        let mut c = Ch1::new();
        for _ in 0..100 {
            c.advance();
            assert!(c.quota.balance().le(cap()));
        }
        assert_eq!(c.quota.balance(), cap());
    }
}
