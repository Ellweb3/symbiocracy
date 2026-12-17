//! Chapter 3 — "The Sortition Chamber": can a faction capture a chamber drawn by lot?
//!
//! Draws and probabilities come from `symb_core::sortition` (uniform draw without replacement,
//! exact hypergeometric capture probability).

use crate::chapter::Chapter;
use crate::telemetry::{V, log};
use crate::ui::{AMBER, TEAL};
use crate::valley::Valley;
use ::rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde_json::{Value, json};
use symb_core::sortition::{capture_probability, draw, majority, two_thirds};

const CITIZENS: usize = 300;
const SEATS: usize = 15;

pub struct Ch3 {
    rng: ChaCha8Rng,
    share: usize, // percent
    two_thirds: bool,
    chamber: Vec<bool>, // true = faction member
    hist: [u32; SEATS + 1],
    draws: u32,
    captures: u32,
    bribes: u32,
    toast: Option<String>,
    valley: Valley,
}

impl Ch3 {
    pub fn new() -> Self {
        Self {
            rng: ChaCha8Rng::seed_from_u64(1973),
            share: 20,
            two_thirds: false,
            chamber: Vec::new(),
            hist: [0; SEATS + 1],
            draws: 0,
            captures: 0,
            bribes: 0,
            toast: None,
            valley: Valley::new(false),
        }
    }

    fn faction(&self) -> usize {
        CITIZENS * self.share / 100
    }

    fn threshold(&self) -> usize {
        if self.two_thirds {
            two_thirds(SEATS)
        } else {
            majority(SEATS)
        }
    }

    fn theory(&self) -> f64 {
        capture_probability(CITIZENS, self.faction(), SEATS, self.threshold())
    }

    fn reset_stats(&mut self) {
        self.hist = [0; SEATS + 1];
        self.draws = 0;
        self.captures = 0;
    }

    /// One draw; citizens `0..faction` are the faction.
    fn draw_once(&mut self) -> usize {
        let f = self.faction();
        let members = draw(CITIZENS, SEATS, &mut self.rng);
        let seats = members.iter().filter(|&&i| i < f).count();
        self.hist[seats] += 1;
        self.draws += 1;
        if seats >= self.threshold() {
            self.captures += 1;
        }
        let mut ch: Vec<bool> = members.iter().map(|&i| i < f).collect();
        ch.sort_by_key(|&b| !b);
        self.chamber = ch;
        seats
    }

    fn show_in_valley(&mut self) {
        let n = self.valley.people_count();
        let mut rings = vec![None; n];
        let mut idx: Vec<usize> = (0..n).collect();
        // Shuffle which visible villagers wear the rings.
        for i in (1..n).rev() {
            let j = ::rand::Rng::gen_range(&mut self.rng, 0..=i);
            idx.swap(i, j);
        }
        for (slot, &is_f) in idx.iter().zip(self.chamber.iter()) {
            rings[*slot] = Some(if is_f { AMBER } else { TEAL });
        }
        self.valley.rings = rings;
    }

    fn toast(&mut self, msg: &str) {
        self.toast = Some(msg.to_string());
    }
}

impl Chapter for Ch3 {
    fn cmd(&mut self, name: &str, _arg: &str) {
        match name {
            "draw" => {
                let seats = self.draw_once();
                log(
                    3,
                    "draw",
                    &[
                        ("share", V::I(self.share as i64)),
                        ("two_thirds", V::B(self.two_thirds)),
                        ("seats", V::I(seats as i64)),
                    ],
                );
                self.show_in_valley();
                if seats >= self.threshold() {
                    self.toast(&format!("Редкий случай: фракция получила {seats} мест из 15. Через год палата сменится."));
                }
            }
            "draw1000" => {
                for _ in 0..1000 {
                    self.draw_once();
                }
                log(
                    3,
                    "draw_1000",
                    &[
                        ("share", V::I(self.share as i64)),
                        ("two_thirds", V::B(self.two_thirds)),
                        ("draws", V::I(self.draws as i64)),
                        ("captures", V::I(self.captures as i64)),
                    ],
                );
                self.show_in_valley();
            }
            "less" | "more" => {
                let next = if name == "less" {
                    self.share.saturating_sub(5)
                } else {
                    self.share + 5
                };
                if (5..=50).contains(&next) {
                    self.share = next;
                    log(3, "share", &[("share", V::I(self.share as i64))]);
                    self.reset_stats();
                }
            }
            "threshold" => {
                self.two_thirds = !self.two_thirds;
                log(
                    3,
                    "threshold",
                    &[
                        ("two_thirds", V::B(self.two_thirds)),
                        ("share", V::I(self.share as i64)),
                    ],
                );
                self.reset_stats();
            }
            "bribe" => {
                self.bribes += 1;
                log(
                    3,
                    "bribe_attempt",
                    &[
                        ("share", V::I(self.share as i64)),
                        ("draws", V::I(self.draws as i64)),
                    ],
                );
                self.toast("Нечем и некого. Денег нет, квоты не передаются, а состав палаты до жеребьёвки не знает никто. Голосование тайное, и через год палата сменится целиком.");
            }
            _ => {}
        }
    }

    fn state(&self) -> Value {
        json!({
            "citizens": CITIZENS,
            "seats": SEATS,
            "share": self.share,
            "twoThirds": self.two_thirds,
            "threshold": self.threshold(),
            "chamber": self.chamber,
            "hist": self.hist.to_vec(),
            "draws": self.draws,
            "captures": self.captures,
            "theory": self.theory(),
            "bribes": self.bribes,
        })
    }

    fn valley(&mut self) -> &mut Valley {
        &mut self.valley
    }

    fn take_toast(&mut self) -> Option<String> {
        self.toast.take()
    }
}
