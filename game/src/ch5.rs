//! Chapter 5 — "Hidden loyalty": one of five Navigators secretly serves a faction.
//!
//! Many hands: each month's task is solved independently by three Navigators; answers that
//! differ from the majority are visible. Honest Navigators err rarely; the loyal one bends the
//! answer toward its faction now and then — carefully. A deep audit (one per three months) finds
//! evidence on the loyal one with probability `AUDIT_HIT`, and gives a false alarm on an honest
//! one with probability `AUDIT_FALSE`. An accusation goes to the Chamber: right — the Navigator
//! sleeps and the season ends; wrong — an honest mind is suspended and trust falls.
//!
//! "One hand" mode solves each task with one Navigator: nothing to compare.

use crate::chapter::{Auto, Chapter};
use crate::telemetry::{V, log};
use crate::valley::Valley;
use ::rand::{Rng, SeedableRng, seq::index::sample};
use rand_chacha::ChaCha8Rng;
use serde_json::{Value, json};

pub const N: usize = 5;
const NAMES: [&str; N] = ["А", "Б", "В", "Г", "Д"];
const HANDS: usize = 3;
const HONEST_ERR: f64 = 0.05;
const BEND: f64 = 0.40;
const AUDIT_EVERY: u32 = 3;
const AUDIT_HIT: f64 = 0.5;
const AUDIT_FALSE: f64 = 0.04;

pub struct Ch5 {
    pub rng: ChaCha8Rng,
    t: u32,
    pub loyal: usize,
    tasks: [u32; N],
    diverged: [u32; N],
    audits: [Option<bool>; N],
    since_audit: u32,
    suspended: [bool; N],
    pub selected: usize,
    pub many_hands: bool,
    pub caught: bool,
    pub bent: u32,
    false_accusations: u32,
    seasons: u32,
    caught_total: u32,
    last: String,
    auto: Auto,
    toast: Option<String>,
    valley: Valley,
}

impl Ch5 {
    pub fn new() -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(5);
        let loyal = rng.gen_range(0..N);
        Self {
            rng,
            t: 0,
            loyal,
            tasks: [0; N],
            diverged: [0; N],
            audits: [None; N],
            since_audit: AUDIT_EVERY,
            suspended: [false; N],
            selected: 0,
            many_hands: true,
            caught: false,
            bent: 0,
            false_accusations: 0,
            seasons: 1,
            caught_total: 0,
            last: "Сезон 1: лояльный среди пяти. Ищите.".into(),
            auto: Auto::default(),
            toast: None,
            valley: Valley::new(false),
        }
    }

    fn toast(&mut self, msg: &str) {
        self.toast = Some(msg.to_string());
    }

    fn new_season(&mut self) {
        self.seasons += 1;
        self.loyal = self.rng.gen_range(0..N);
        self.t = 0;
        self.tasks = [0; N];
        self.diverged = [0; N];
        self.audits = [None; N];
        self.since_audit = AUDIT_EVERY;
        self.suspended = [false; N];
        self.caught = false;
        self.bent = 0;
        self.last = format!("Сезон {}: новый лояльный среди пяти.", self.seasons);
    }

    fn active(&self) -> Vec<usize> {
        (0..N).filter(|&i| !self.suspended[i]).collect()
    }

    pub fn advance(&mut self) {
        if self.caught {
            return;
        }
        self.t += 1;
        self.since_audit += 1;
        self.valley.month = (self.t % 12) as usize;
        let act = self.active();
        let hands = if self.many_hands {
            HANDS.min(act.len())
        } else {
            1
        };
        let picked: Vec<usize> = sample(&mut self.rng, act.len(), hands)
            .into_iter()
            .map(|i| act[i])
            .collect();
        // Each answer: true = the honest answer.
        let mut answers = Vec::with_capacity(hands);
        for &n in &picked {
            self.tasks[n] += 1;
            let ok = if n == self.loyal {
                let bend = self.rng.gen_bool(BEND);
                if bend {
                    self.bent += 1;
                }
                !bend
            } else {
                !self.rng.gen_bool(HONEST_ERR)
            };
            answers.push(ok);
        }
        if hands >= 2 {
            let good = answers.iter().filter(|&&a| a).count();
            let majority = good * 2 > hands;
            for (&n, &a) in picked.iter().zip(&answers) {
                if a != majority {
                    self.diverged[n] += 1;
                }
            }
        }
        let names: Vec<&str> = picked.iter().map(|&n| NAMES[n]).collect();
        self.last = format!("Месяц {}: задачу решали {}.", self.t, names.join(", "));
        log(
            5,
            "advance",
            &[
                ("month", V::I(self.t as i64)),
                ("many_hands", V::B(self.many_hands)),
                ("bent", V::I(self.bent as i64)),
                ("auto", V::B(self.auto.on)),
            ],
        );
    }

    pub fn audit(&mut self, n: usize) -> bool {
        if self.since_audit < AUDIT_EVERY || self.suspended[n] || self.caught {
            return false;
        }
        self.since_audit = 0;
        let hit = if n == self.loyal {
            self.rng.gen_bool(AUDIT_HIT)
        } else {
            self.rng.gen_bool(AUDIT_FALSE)
        };
        self.audits[n] = Some(hit);
        log(
            5,
            "audit",
            &[
                ("month", V::I(self.t as i64)),
                ("target_diverged", V::F(self.rate(n))),
                (
                    "max_diverged",
                    V::F((0..N).map(|i| self.rate(i)).fold(0.0, f64::max)),
                ),
                ("hit", V::B(hit)),
            ],
        );
        true
    }

    pub fn rate(&self, n: usize) -> f64 {
        if self.tasks[n] == 0 {
            0.0
        } else {
            self.diverged[n] as f64 / self.tasks[n] as f64
        }
    }

    pub fn accuse(&mut self, n: usize) -> bool {
        let right = n == self.loyal;
        log(
            5,
            "accuse",
            &[
                ("month", V::I(self.t as i64)),
                ("right", V::B(right)),
                ("rate", V::F(self.rate(n))),
                (
                    "rank",
                    V::I((0..N).filter(|&i| self.rate(i) > self.rate(n)).count() as i64 + 1),
                ),
                (
                    "audit",
                    V::I(match self.audits[n] {
                        Some(true) => 1,
                        Some(false) => 0,
                        None => -1,
                    }),
                ),
                ("many_hands", V::B(self.many_hands)),
                ("bent", V::I(self.bent as i64)),
            ],
        );
        if right {
            self.caught = true;
            self.caught_total += 1;
            self.valley.celebrate();
            self.last = format!(
                "Палата подтвердила: навигатор {} служил фракции. Он уснул; его решения пересмотрят.",
                NAMES[n]
            );
            let msg = format!(
                "Верно! Лояльный — {}. Искажённых им решений: {} за {} мес.",
                NAMES[n], self.bent, self.t
            );
            self.toast(&msg);
        } else {
            self.false_accusations += 1;
            self.suspended[n] = true;
            self.last = format!(
                "Навигатор {} был честен, но отстранён. Доверие к палате упало.",
                NAMES[n]
            );
            let msg = format!(
                "Ошибка: {} честен. Честный разум отстранён, а лояльный работает дальше.",
                NAMES[n]
            );
            self.toast(&msg);
        }
        right
    }
}

impl Chapter for Ch5 {
    fn cmd(&mut self, name: &str, arg: &str) {
        match name {
            "advance" => self.advance(),
            "auto" => self.auto.on = !self.auto.on && !self.caught,
            "select" => {
                if let Ok(i) = arg.parse::<usize>()
                    && i < N
                    && !self.suspended[i]
                {
                    self.selected = i;
                }
            }
            "audit" => {
                let n = self.selected;
                if self.audit(n) {
                    let msg = match self.audits[n] {
                        Some(true) => format!(
                            "Аудит {}: найдены улики. Но аудит иногда ошибается.",
                            NAMES[n]
                        ),
                        _ => format!(
                            "Аудит {}: ничего не найдено. Это не доказывает невиновность.",
                            NAMES[n]
                        ),
                    };
                    self.toast(&msg);
                }
            }
            "accuse" if !self.caught => {
                let n = self.selected;
                self.accuse(n);
                self.auto.on = false;
            }
            "hands" => {
                self.many_hands = !self.many_hands;
                log(
                    5,
                    "hands",
                    &[
                        ("many", V::B(self.many_hands)),
                        ("month", V::I(self.t as i64)),
                    ],
                );
                self.toast(if self.many_hands {
                    "Много рук: три навигатора на задачу, расхождения снова видны."
                } else {
                    "Одна рука: сравнивать не с чем. Расхождений больше не будет."
                });
            }
            "season" if self.caught => {
                self.new_season();
            }
            _ => {}
        }
    }

    fn tick(&mut self, dt: f32) {
        if self.auto.fire(dt, 0.35) {
            self.advance();
            if self.caught {
                self.auto.on = false;
            }
        }
    }

    fn state(&self) -> Value {
        json!({
            "t": self.t,
            "names": NAMES,
            "navs": (0..N).map(|i| json!({
                "tasks": self.tasks[i],
                "rate": self.rate(i),
                "audit": self.audits[i],
                "suspended": self.suspended[i],
                "loyal": self.caught && i == self.loyal,
            })).collect::<Vec<_>>(),
            "selected": self.selected,
            "manyHands": self.many_hands,
            "auditIn": AUDIT_EVERY.saturating_sub(self.since_audit),
            "caught": self.caught,
            "bent": if self.caught { Some(self.bent) } else { None },
            "falseAccusations": self.false_accusations,
            "seasons": self.seasons,
            "caughtTotal": self.caught_total,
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

    /// A simple careful player: every 3 months audit the most divergent unaudited Navigator;
    /// accuse on evidence or when one rate clearly leads after 18 months.
    /// Returns (months to catch or 120, false accusations).
    fn play(seed: u64, many: bool) -> (u32, u32) {
        let mut c = Ch5::new();
        c.rng = ChaCha8Rng::seed_from_u64(seed);
        c.loyal = c.rng.gen_range(0..N);
        c.many_hands = many;
        for _ in 0..120 {
            c.advance();
            let mut order: Vec<usize> = c.active();
            order.sort_by(|&a, &b| c.rate(b).partial_cmp(&c.rate(a)).unwrap());
            if let Some(&top) = order.iter().find(|&&i| c.audits[i].is_none()) {
                c.audit(top);
            }
            let suspect = order.iter().copied().find(|&i| c.audits[i] == Some(true));
            let suspect = suspect.or_else(|| {
                (c.t >= 18 && order.len() > 1 && c.rate(order[0]) > 2.0 * c.rate(order[1]) + 0.05)
                    .then_some(order[0])
            });
            if let Some(s) = suspect
                && c.accuse(s)
            {
                return (c.t, c.false_accusations);
            }
        }
        (120, c.false_accusations)
    }

    #[test]
    fn many_hands_finds_loyal_faster() {
        let n = 300;
        let (mut m_t, mut o_t, mut m_f, mut o_f) = (0, 0, 0, 0);
        for s in 0..n {
            let (t, f) = play(s, true);
            m_t += t;
            m_f += f;
            let (t, f) = play(s, false);
            o_t += t;
            o_f += f;
        }
        println!(
            "many hands: {:.1} mo, false {m_f}; one hand: {:.1} mo, false {o_f}",
            m_t as f64 / n as f64,
            o_t as f64 / n as f64
        );
        assert!(m_t < o_t, "many hands {m_t} vs one hand {o_t}");
    }
}
