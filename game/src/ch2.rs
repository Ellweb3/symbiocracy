//! Chapter 2 — "The seaside lottery": the third contour, goods that cannot be multiplied.
//!
//! Four seaside houses are use-rights for a fixed term, allocated by the weighted lottery of
//! `symb_core::lottery::ScarceSlot` (weight = 1 + waiting / wait_scale), then returned to the
//! lottery. The game keeps every waiting person in every house's queue with the same
//! `waiting_since`, so the four slots behave as one shared queue.

use crate::chapter::{Auto, Chapter};
use crate::telemetry::{V, log};
use crate::valley::Valley;
use ::rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use symb_core::lottery::{Applicant, ScarceSlot};
use symb_core::{AgentId, SlotId, Tick};

const HOUSES: usize = 4;
const VILLAGERS: u64 = 30;
const TERM: Tick = 6;
const WAIT_SCALE: f64 = 3.0;
const UNIFORM_SCALE: f64 = 1e12;
const PLAYER: AgentId = AgentId(0);

pub struct Ch2 {
    t: Tick,
    slots: Vec<ScarceSlot>,
    since: BTreeMap<u64, Tick>,
    rng: ChaCha8Rng,
    applied: bool,
    weighted: bool,
    auto: Auto,
    toast: Option<String>,
    valley: Valley,
    wins: u32,
    buy_attempts: u32,
    longest_ever: Tick,
}

impl Ch2 {
    pub fn new() -> Self {
        let mut since = BTreeMap::new();
        for a in 1..=VILLAGERS {
            since.insert(a, 0);
        }
        Self {
            t: 0,
            slots: (0..HOUSES as u64)
                .map(|i| ScarceSlot::new(SlotId(i)))
                .collect(),
            since,
            rng: ChaCha8Rng::seed_from_u64(2026),
            applied: false,
            weighted: true,
            auto: Auto::default(),
            toast: None,
            valley: Valley::new(true),
            wins: 0,
            buy_attempts: 0,
            longest_ever: 0,
        }
    }

    fn reset(&mut self) {
        let weighted = self.weighted;
        *self = Self::new();
        self.weighted = weighted;
    }

    fn holder_of(&self, a: u64) -> Option<usize> {
        self.slots.iter().position(|s| s.is_holder(AgentId(a)))
    }

    /// Mirror the shared queue into every slot's applicant list.
    fn sync(&mut self) {
        for s in &mut self.slots {
            s.applicants = self
                .since
                .iter()
                .map(|(&a, &w)| Applicant {
                    agent: AgentId(a),
                    waiting_since: w,
                })
                .collect();
        }
    }

    fn weight(&self, a: u64) -> f64 {
        let scale = if self.weighted {
            WAIT_SCALE
        } else {
            UNIFORM_SCALE
        };
        self.since
            .get(&a)
            .map_or(0.0, |&w| 1.0 + self.t.saturating_sub(w) as f64 / scale)
    }

    fn longest_now(&self) -> Tick {
        self.since
            .values()
            .map(|&w| self.t.saturating_sub(w))
            .max()
            .unwrap_or(0)
    }

    fn advance(&mut self) {
        self.t += 1;
        self.valley.month = (self.t % 12) as usize;
        // Terms end: houses return to the lottery, holders rejoin the queue with zero wait.
        for k in 0..HOUSES {
            if let Some(AgentId(a)) = self.slots[k].try_evict(self.t) {
                if a != PLAYER.0 || self.applied {
                    self.since.insert(a, self.t);
                }
                if a == PLAYER.0 {
                    self.toast(
                        "Ваши полгода у моря закончились. Дом вернулся в лотерею, и вы снова в очереди.",
                    );
                }
            }
        }
        self.sync();
        let scale = if self.weighted {
            WAIT_SCALE
        } else {
            UNIFORM_SCALE
        };
        for k in 0..HOUSES {
            if let Some((AgentId(a), _until, wait)) =
                self.slots[k].run_lottery(self.t, TERM, scale, &mut self.rng)
            {
                self.since.remove(&a);
                self.longest_ever = self.longest_ever.max(wait);
                for s in &mut self.slots {
                    s.applicants.retain(|x| x.agent != AgentId(a));
                }
                if a == PLAYER.0 {
                    self.wins += 1;
                    log(
                        2,
                        "win",
                        &[
                            ("month", V::I(self.t as i64)),
                            ("wait", V::I(wait as i64)),
                            ("weighted", V::B(self.weighted)),
                        ],
                    );
                    self.valley.celebrate();
                    self.toast(&format!(
                        "Жребий ваш! Вы живёте у моря шесть месяцев. Вы ждали {wait} мес."
                    ));
                }
            }
        }
        self.longest_ever = self.longest_ever.max(self.longest_now());
        log(
            2,
            "advance",
            &[
                ("month", V::I(self.t as i64)),
                ("weighted", V::B(self.weighted)),
                ("in_queue", V::B(self.since.contains_key(&PLAYER.0))),
                ("holding", V::B(self.holder_of(PLAYER.0).is_some())),
                ("longest", V::I(self.longest_now() as i64)),
                ("auto", V::B(self.auto.on)),
            ],
        );
        for (k, s) in self.slots.iter().enumerate() {
            self.valley.sea[k] = s.holder.map(|(h, _)| h == PLAYER);
        }
    }

    fn toast(&mut self, msg: &str) {
        self.toast = Some(msg.to_string());
    }
}

impl Chapter for Ch2 {
    fn cmd(&mut self, name: &str, _arg: &str) {
        match name {
            "advance" => self.advance(),
            "auto" => self.auto.on = !self.auto.on,
            "apply" => {
                let in_queue =
                    self.since.contains_key(&PLAYER.0) || self.holder_of(PLAYER.0).is_some();
                if !in_queue {
                    self.applied = true;
                    log(2, "apply", &[("month", V::I(self.t as i64))]);
                    self.since.insert(PLAYER.0, self.t);
                    self.toast("Вы в очереди. Каждый месяц ожидания прибавляет вам шансов.");
                }
            }
            "buy" => {
                self.buy_attempts += 1;
                log(
                    2,
                    "buy_attempt",
                    &[
                        ("month", V::I(self.t as i64)),
                        ("holding", V::B(self.holder_of(PLAYER.0).is_some())),
                    ],
                );
                self.toast("Дом не продаётся: это право пожить у моря на срок, а не собственность. Купить, передать или выменять его нельзя — после срока он вернётся в лотерею.");
            }
            "rule" => {
                self.weighted = !self.weighted;
                log(
                    2,
                    "rule",
                    &[
                        ("weighted", V::B(self.weighted)),
                        ("month", V::I(self.t as i64)),
                        ("longest_ever", V::I(self.longest_ever as i64)),
                    ],
                );
                self.longest_ever = self.longest_now();
                self.toast(if self.weighted {
                    "Вес ожидания включён: кто дольше ждёт, у того больше шанс."
                } else {
                    "Обычная лотерея: у всех равный шанс, сколько бы они ни ждали."
                });
            }
            "reset" => {
                log(
                    2,
                    "reset",
                    &[
                        ("month", V::I(self.t as i64)),
                        ("longest_ever", V::I(self.longest_ever as i64)),
                        ("weighted", V::B(self.weighted)),
                    ],
                );
                self.reset();
            }
            _ => {}
        }
    }

    fn tick(&mut self, dt: f32) {
        if self.auto.fire(dt, 0.3) {
            self.advance();
        }
    }

    fn state(&self) -> Value {
        let mut queue: Vec<(u64, Tick)> = self
            .since
            .iter()
            .map(|(&a, &w)| (a, self.t.saturating_sub(w)))
            .collect();
        queue.sort_by_key(|q| std::cmp::Reverse(q.1));
        let total_w: f64 = self.since.keys().map(|&a| self.weight(a)).sum();
        json!({
            "t": self.t,
            "term": TERM,
            "weighted": self.weighted,
            "auto": self.auto.on,
            "applied": self.applied,
            "inQueue": self.since.contains_key(&PLAYER.0),
            "holding": self.holder_of(PLAYER.0).is_some(),
            "houses": self.slots.iter().map(|s| match s.holder {
                Some((h, until)) => json!({"me": h == PLAYER, "left": until.saturating_sub(self.t)}),
                None => Value::Null,
            }).collect::<Vec<_>>(),
            "queue": queue.iter().map(|&(a, wait)| json!({
                "me": a == PLAYER.0, "wait": wait, "p": if total_w > 0.0 { self.weight(a) / total_w } else { 0.0 }
            })).collect::<Vec<_>>(),
            "longestNow": self.longest_now(),
            "longestEver": self.longest_ever,
            "wins": self.wins,
            "buys": self.buy_attempts,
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

    fn run(weighted: bool) -> (Tick, Vec<(u64, Tick)>) {
        let mut c = Ch2::new();
        c.weighted = weighted;
        for _ in 0..240 {
            c.advance();
        }
        let mut w: Vec<(u64, Tick)> = c.since.iter().map(|(&a, &s)| (a, c.t - s)).collect();
        w.sort_by_key(|x| std::cmp::Reverse(x.1));
        w.truncate(5);
        (c.longest_ever, w)
    }

    #[test]
    fn waiting_weight_shortens_longest_wait() {
        let (u, uw) = run(false);
        let (w, ww) = run(true);
        println!("uniform {u} {uw:?}\nweighted {w} {ww:?}");
        assert!(w < u, "weighted {w} should beat uniform {u}");
    }
}
