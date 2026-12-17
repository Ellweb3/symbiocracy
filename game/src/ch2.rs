//! Chapter 2 — "The seaside lottery": the third contour, goods that cannot be multiplied.
//!
//! Four seaside houses are use-rights for a fixed term, allocated by the weighted lottery of
//! `symb_core::lottery::ScarceSlot` (weight = 1 + waiting / wait_scale), then returned to the
//! lottery. The game keeps every waiting person in every house's queue with the same
//! `waiting_since`, so the four slots behave as one shared queue.

use crate::telemetry::{V, log};
use crate::ui::*;
use crate::valley::Valley;
use ::rand::SeedableRng;
use macroquad::prelude::*;
use rand_chacha::ChaCha8Rng;
use std::collections::BTreeMap;
use symb_core::lottery::{Applicant, ScarceSlot};
use symb_core::{AgentId, SlotId, Tick};

const HOUSES: usize = 4;
const VILLAGERS: u64 = 30;
const TERM: Tick = 6;
const WAIT_SCALE: f64 = 3.0;
const UNIFORM_SCALE: f64 = 1e12;
const PLAYER: AgentId = AgentId(0);

const STEPS: [&str; 7] = [
    "У моря всего четыре дома, а пожить там хочется всем. Деньгами эту задачу не решить: денег в долине нет. Как поделить то, что нельзя размножить?",
    "Ответ Хартии: дом у моря даётся не навсегда, а на полгода. Потом он возвращается в лотерею. Подайте заявку и запустите время.",
    "Это не обычная лотерея: чем дольше человек ждёт, тем больше его шанс. Кружки внизу — очередь, размер кружка — вес. Ваш кружок бирюзовый, следите, как он растёт.",
    "Попробуйте купить дом или договориться с тем, кто в нём живёт.",
    "Теперь сравните: выключите учёт ожидания, нажмите «Начать заново» и «Авто», дайте пройти лет двадцать. Следите за строкой «дольше всех ждёт» — в обычной лотерее кому-то не везёт десятилетиями, с весом ожидания рекорд примерно вдвое короче.",
    "Почему так. Ротация и вес ожидания дают каждому шанс пожить у моря — не только счастливчикам и не тем, у кого больше денег или связей. Это третий контур экономики: правила для того, что нельзя размножить.",
    "Дальше — глава 3: палата по жребию, где решения принимают обычные люди, выбранные случайно. Скоро.",
];

pub struct Ch2 {
    t: Tick,
    slots: Vec<ScarceSlot>,
    since: BTreeMap<u64, Tick>,
    rng: ChaCha8Rng,
    applied: bool,
    weighted: bool,
    pub step: usize,
    auto: bool,
    auto_timer: f32,
    pub toast: Option<(String, f32)>,
    pub valley: Valley,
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
            step: 0,
            auto: false,
            auto_timer: 0.0,
            toast: None,
            valley: Valley::new(true),
            wins: 0,
            buy_attempts: 0,
            longest_ever: 0,
        }
    }

    fn reset(&mut self) {
        let step = self.step;
        let weighted = self.weighted;
        *self = Self::new();
        self.step = step;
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
                ("auto", V::B(self.auto)),
            ],
        );
        for (k, s) in self.slots.iter().enumerate() {
            self.valley.sea[k] = s.holder.map(|(h, _)| h == PLAYER);
        }
    }

    fn toast(&mut self, msg: &str) {
        self.toast = Some((msg.to_string(), 3.4));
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
            if self.auto_timer > 0.32 {
                self.auto_timer = 0.0;
                self.advance();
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
        text(
            &f.bold,
            "Дома у моря",
            inner.x,
            inner.y + 14.0 * k,
            if narrow { 14.0 } else { 16.0 },
            INK,
        );
        let rule = if self.weighted {
            "срок 6 мес. · вес растёт с ожиданием"
        } else {
            "срок 6 мес. · обычная лотерея"
        };
        let rw = measure(&f.regular, rule, small);
        text(
            &f.regular,
            rule,
            inner.right() - rw,
            inner.y + 14.0 * k,
            small,
            MUTED,
        );

        // House cards
        let gap = 8.0 * k;
        let hw = (inner.w - gap * (HOUSES as f32 - 1.0)) / HOUSES as f32;
        let hy = inner.y + 26.0 * k;
        let hh = if narrow { 44.0 * k } else { 52.0 * k };
        for (n, s) in self.slots.iter().enumerate() {
            let x = inner.x + n as f32 * (hw + gap);
            let (bg, who) = match s.holder {
                None => (PAPER, "свободен".to_string()),
                Some((AgentId(0), _)) => (mix(TEAL, CARD, 0.14), "вы".to_string()),
                Some((AgentId(a), _)) => (mix(AMBER, CARD, 0.12), format!("житель {a}")),
            };
            rrect(x, hy, hw, hh, 8.0 * k, bg);
            text(
                &f.bold,
                &format!("Дом {}", n + 1),
                x + 9.0 * k,
                hy + 18.0 * k,
                small,
                INK,
            );
            text(&f.regular, &who, x + 9.0 * k, hy + 34.0 * k, small, MUTED);
            if let Some((h, until)) = s.holder {
                let left = until.saturating_sub(self.t) as f32 / TERM as f32;
                let bw = hw - 18.0 * k;
                draw_rectangle(x + 9.0 * k, hy + hh - 7.0 * k, bw, 3.0 * k, LINE);
                draw_rectangle(
                    x + 9.0 * k,
                    hy + hh - 7.0 * k,
                    bw * left,
                    3.0 * k,
                    if h == PLAYER { TEAL } else { AMBER },
                );
            }
        }

        // Queue: circles sized by weight, longest wait first
        let qy = hy + hh + 14.0 * k;
        let mut q: Vec<(u64, f64)> = self.since.keys().map(|&a| (a, self.weight(a))).collect();
        q.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
        let total: f64 = q.iter().map(|x| x.1).sum();
        text(
            &f.regular,
            &format!("Очередь: {} чел.", q.len()),
            inner.x,
            qy + 10.0 * k,
            small,
            MUTED,
        );
        let row_y = qy + 32.0 * k;
        let mut x = inner.x + 4.0 * k;
        let max_r = if narrow { 9.0 } else { 11.0 } * k;
        for (a, w) in &q {
            let rad = (max_r * (w / 4.0).sqrt() as f32).clamp(2.5 * k, max_r);
            if x + rad > inner.right() {
                break;
            }
            let c = if *a == PLAYER.0 {
                TEAL
            } else {
                mix(INK, CARD, 0.28)
            };
            draw_circle(x + rad, row_y, rad, c);
            if *a == PLAYER.0 {
                draw_circle_lines(x + rad, row_y, rad + 3.0 * k, 1.5 * k, TEAL);
            }
            x += rad * 2.0 + 4.0 * k;
        }
        let ly = row_y + max_r + 16.0 * k;
        let mine = if self.since.contains_key(&PLAYER.0) && total > 0.0 {
            format!(
                "ваш вес {:.1} · шанс на каждый свободный дом около {:.0}%",
                self.weight(PLAYER.0),
                100.0 * self.weight(PLAYER.0) / total
            )
        } else if self.holder_of(PLAYER.0).is_some() {
            "вы живёте у моря".to_string()
        } else {
            "вы не в очереди".to_string()
        };
        text(&f.regular, &mine, inner.x, ly, small, TEAL);
        let longest = format!(
            "дольше всех ждёт: {} мес. · рекорд: {} мес.",
            self.longest_now(),
            self.longest_ever
        );
        if narrow {
            text(&f.regular, &longest, inner.x, ly + 17.0 * k, small, AMBER);
        } else {
            let lw = measure(&f.regular, &longest, small);
            text(&f.regular, &longest, inner.right() - lw, ly, small, AMBER);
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
        let year = self.t / 12 + 1;
        let ms = if narrow { 12.0 } else { 13.0 };
        if narrow {
            let s = format!(
                "год {year} · раз вы жили у моря {} · попыток купить {}",
                self.wins, self.buy_attempts
            );
            text(&f.regular, &s, r.x, my + 14.0 * k, ms, MUTED);
        } else {
            let items = [
                (format!("год {year}"), format!("месяц {}", self.t % 12 + 1)),
                (self.wins.to_string(), "раз вы жили у моря".to_string()),
                (self.buy_attempts.to_string(), "попыток купить".to_string()),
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
            "Следующий месяц",
            Style::Primary,
            self.step >= 1,
        ) {
            self.advance();
        }
        let auto = if self.auto { "Пауза" } else { "Авто" };
        if ui.button(f, cell(2, 0, 1), auto, Style::Secondary, self.step >= 1) {
            self.auto = !self.auto;
        }
        let in_queue = self.since.contains_key(&PLAYER.0) || self.holder_of(PLAYER.0).is_some();
        let apply = if in_queue {
            "Вы в очереди"
        } else {
            "Подать заявку"
        };
        if ui.button(
            f,
            cell(0, 1, 1),
            apply,
            if in_queue {
                Style::Ghost
            } else {
                Style::Secondary
            },
            self.step >= 1 && !in_queue,
        ) {
            self.applied = true;
            log(2, "apply", &[("month", V::I(self.t as i64))]);
            self.since.insert(PLAYER.0, self.t);
            self.toast("Вы в очереди. Каждый месяц ожидания прибавляет вам шансов.");
        }
        if ui.button(f, cell(1, 1, 1), "Купить дом", Style::Warn, self.step >= 3) {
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
        let rule = if self.weighted {
            "Учёт ожидания: вкл"
        } else {
            "Учёт ожидания: выкл"
        };
        if ui.button(f, cell(2, 1, 1), rule, Style::Secondary, self.step >= 4) {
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
        if ui.button(f, cell(0, 2, 3), "Начать заново", Style::Ghost, self.t > 0) {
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
