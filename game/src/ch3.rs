//! Chapter 3 — "The Sortition Chamber": can a faction capture a chamber drawn by lot?
//!
//! Draws and probabilities come from `symb_core::sortition` (uniform draw without replacement,
//! exact hypergeometric capture probability).

use crate::telemetry::{V, log};
use crate::ui::*;
use crate::valley::Valley;
use ::rand::SeedableRng;
use macroquad::prelude::*;
use rand_chacha::ChaCha8Rng;
use symb_core::sortition::{capture_probability, draw, majority, two_thirds};

const CITIZENS: usize = 300;
const SEATS: usize = 15;

const STEPS: [&str; 7] = [
    "Самые важные решения — например, продлевать ли мандат ИИ-навигатору — принимает палата из 15 жителей, вытянутых по жребию. Как суд присяжных, только для политики.",
    "Нажмите «Тянуть жребий». Обведённые жители — новая палата. Бирюзовые — обычные жители, оранжевые — сторонники фракции, которая хочет взять власть.",
    "Фракция — 20% долины. Чтобы захватить палату, ей нужно 8 мест из 15. Запустите тысячу жеребьёвок: столбики покажут, сколько мест фракция обычно получает.",
    "Увеличьте фракцию до 35%. Простое большинство она возьмёт примерно в каждой десятой палате. Поэтому критические решения требуют двух третей мест — переключите порог: шанс падает до одного процента.",
    "А если просто договориться с палатой? Попробуйте подкупить.",
    "Почему так. На выборах организованное меньшинство может победить за счёт явки и кампании. Жребий копирует долину целиком: фракция получает места по своей доле, а угадать заранее, кого вытянут, нельзя. Палата меняется каждый год, договориться впрок не с кем.",
    "Дальше — глава 4: продление мандата навигатора. Без решения палаты мандат ИИ гаснет сам. Откройте вкладку «Мандат».",
];

pub struct Ch3 {
    rng: ChaCha8Rng,
    share: usize, // percent
    two_thirds: bool,
    chamber: Vec<bool>, // true = faction member
    hist: [u32; SEATS + 1],
    draws: u32,
    captures: u32,
    bribes: u32,
    pub step: usize,
    pub toast: Option<(String, f32)>,
    pub valley: Valley,
    pop: f32,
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
            step: 0,
            toast: None,
            valley: Valley::new(false),
            pop: 0.0,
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
        self.pop = 1.0;
    }

    fn toast(&mut self, msg: &str) {
        self.toast = Some((msg.to_string(), 3.6));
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
        self.pop = (self.pop - dt * 1.5).max(0.0);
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
        text(
            &f.bold,
            "Палата: 15 мест",
            inner.x,
            inner.y + 14.0 * k,
            if narrow { 14.0 } else { 16.0 },
            INK,
        );
        let rule = if narrow {
            format!("фракция {}% · захват {}+", self.share, self.threshold())
        } else {
            format!(
                "фракция {}% · захват = {}+ мест ({})",
                self.share,
                self.threshold(),
                if self.two_thirds {
                    "две трети"
                } else {
                    "большинство"
                }
            )
        };
        let rw = measure(&f.regular, &rule, small);
        text(
            &f.regular,
            &rule,
            inner.right() - rw,
            inner.y + 14.0 * k,
            small,
            MUTED,
        );

        // Seats of the last chamber
        let sy = inner.y + 40.0 * k;
        let rad = ((inner.w - 14.0 * 6.0 * k) / (SEATS as f32 * 2.0)).min(13.0 * k);
        let step = (inner.w - 2.0 * rad) / (SEATS as f32 - 1.0);
        for i in 0..SEATS {
            let x = inner.x + rad + i as f32 * step.min(rad * 2.0 + 10.0 * k);
            let c = match self.chamber.get(i) {
                Some(true) => AMBER,
                Some(false) => TEAL,
                None => LINE,
            };
            let grow = if i < self.chamber.len() {
                1.0 + 0.25 * self.pop
            } else {
                1.0
            };
            draw_circle(x, sy, rad * grow, c);
            if i + 1 == self.threshold() {
                let lx = x + rad + 4.0 * k;
                draw_line(lx, sy - rad - 4.0 * k, lx, sy + rad + 4.0 * k, 1.5 * k, INK);
            }
        }

        // Histogram of faction seats over all draws
        let top = sy + rad + if narrow { 26.0 } else { 16.0 } * k;
        let bottom = inner.bottom() - 18.0 * k;
        let h = (bottom - top).max(10.0 * k);
        let bw = inner.w / (SEATS as f32 + 1.0);
        let maxc = self.hist.iter().copied().max().unwrap_or(0).max(1) as f32;
        let th = self.threshold();
        for (x_seats, &c) in self.hist.iter().enumerate() {
            let x = inner.x + x_seats as f32 * bw;
            let bh = h * c as f32 / maxc;
            let col = if x_seats >= th {
                AMBER
            } else {
                mix(INK, CARD, 0.3)
            };
            if x_seats >= th {
                draw_rectangle(x, top, bw, h, mix(AMBER, CARD, 0.08));
            }
            draw_rectangle(x + 2.0 * k, bottom - bh, bw - 4.0 * k, bh, col);
            if !narrow || x_seats % 3 == 0 {
                let s = x_seats.to_string();
                let tw = measure(&f.regular, &s, small - 1.0);
                text(
                    &f.regular,
                    &s,
                    x + (bw - tw) / 2.0,
                    bottom + 13.0 * k,
                    small - 1.0,
                    MUTED,
                );
            }
        }
        let p = self.theory() * 100.0;
        let summary = if self.draws > 0 && narrow {
            format!(
                "захват {} из {} ({:.2}%) · теория {:.2}%",
                self.captures,
                self.draws,
                100.0 * self.captures as f64 / self.draws as f64,
                p
            )
        } else if self.draws > 0 {
            format!(
                "мест у фракции в {} жеребьёвках · захват: {} ({:.2}%) · теория: {:.2}%",
                self.draws,
                self.captures,
                100.0 * self.captures as f64 / self.draws as f64,
                p
            )
        } else {
            format!("теоретический шанс захвата: {p:.2}%")
        };
        let sw = measure(&f.regular, &summary, small);
        let s = if narrow {
            (small - 1.5).max(10.0)
        } else {
            small
        };
        text(
            &f.regular,
            &summary,
            if narrow { inner.x } else { inner.right() - sw },
            if narrow { top - 8.0 * k } else { top + 2.0 * k },
            s,
            AMBER,
        );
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
        let ms = if narrow { 12.0 } else { 13.0 };
        let seats_now = self.chamber.iter().filter(|&&b| b).count();
        if narrow {
            let s = format!(
                "жеребьёвок {} · у фракции {} мест · захватов {}",
                self.draws, seats_now, self.captures
            );
            text(&f.regular, &s, r.x, my + 14.0 * k, ms, MUTED);
        } else {
            let items = [
                (self.draws.to_string(), "жеребьёвок".to_string()),
                (format!("{seats_now} из 15"), "мест у фракции".to_string()),
                (self.captures.to_string(), "захватов".to_string()),
                (
                    format!("0 из {}", self.bribes),
                    "удачных подкупов".to_string(),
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
        if ui.button(
            f,
            cell(0, 0, 2),
            "Тянуть жребий",
            Style::Primary,
            self.step >= 1,
        ) {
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
                self.toast(&format!(
                    "Редкий случай: фракция получила {seats} мест из 15. Через год палата сменится."
                ));
            }
        }
        if ui.button(f, cell(2, 0, 1), "×1000", Style::Secondary, self.step >= 2) {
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
        if ui.button(
            f,
            cell(0, 1, 1),
            "Фракция −",
            Style::Secondary,
            self.step >= 3 && self.share > 5,
        ) {
            self.share -= 5;
            log(3, "share", &[("share", V::I(self.share as i64))]);
            self.reset_stats();
        }
        if ui.button(
            f,
            cell(1, 1, 1),
            "Фракция +",
            Style::Secondary,
            self.step >= 3 && self.share < 50,
        ) {
            self.share += 5;
            log(3, "share", &[("share", V::I(self.share as i64))]);
            self.reset_stats();
        }
        let th = if self.two_thirds {
            "Порог: 2/3"
        } else {
            "Порог: большинство"
        };
        if ui.button(f, cell(2, 1, 1), th, Style::Secondary, self.step >= 3) {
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
        if ui.button(
            f,
            cell(0, 2, 3),
            "Подкупить палату",
            Style::Warn,
            self.step >= 4,
        ) {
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
    }
}
