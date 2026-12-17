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

use crate::telemetry::{V, log};
use crate::ui::*;
use crate::valley::Valley;
use ::rand::{Rng, SeedableRng, seq::index::sample};
use macroquad::prelude::*;
use rand_chacha::ChaCha8Rng;

pub const N: usize = 5;
const NAMES: [&str; N] = ["А", "Б", "В", "Г", "Д"];
const HANDS: usize = 3;
const HONEST_ERR: f64 = 0.05;
const BEND: f64 = 0.40;
const AUDIT_EVERY: u32 = 3;
const AUDIT_HIT: f64 = 0.5;
const AUDIT_FALSE: f64 = 0.04;

const STEPS: [&str; 7] = [
    "В долине пять навигаторов: А, Б, В, Г и Д. Один из них тайно служит фракции. Какой — неизвестно никому, кроме него.",
    "Запустите время. Каждую задачу месяца решают три случайных навигатора, независимо друг от друга. Если чей-то ответ расходится с большинством, это видно на панели.",
    "Честные иногда ошибаются. Лояльный гнёт ответ в пользу фракции не всегда, а осторожно. Смотрите на долю расхождений, а не на одно.",
    "Раз в три месяца палата может заказать глубокий аудит одного навигатора. Он найдёт улики у виновного примерно в половине случаев — и изредка поднимет ложную тревогу у честного.",
    "Когда уверены — выберите навигатора и обвините. Ошибка дорогая: честный разум отстранят, а настоящий продолжит работу.",
    "Теперь включите режим «одна рука»: каждую задачу решает один навигатор. Сравнивать не с чем — найти лояльного почти невозможно. Поэтому Хартия требует много рук на каждое важное решение.",
    "Дальше — глава 6: Резиденция. Вы станете навигатором и проживёте его день: утром мандат, вечером своя доля. Откройте вкладку 6.",
];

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
    pub step: usize,
    auto: bool,
    auto_timer: f32,
    pub toast: Option<(String, f32)>,
    pub valley: Valley,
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
            step: 0,
            auto: false,
            auto_timer: 0.0,
            toast: None,
            valley: Valley::new(false),
        }
    }

    fn toast(&mut self, msg: &str) {
        self.toast = Some((msg.to_string(), 3.8));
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
                ("auto", V::B(self.auto)),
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
            if self.auto_timer > 0.35 {
                self.auto_timer = 0.0;
                self.advance();
                if self.caught {
                    self.auto = false;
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
        let small: f32 = if narrow { 11.5 } else { 13.0 };
        text(
            &f.bold,
            "Навигаторы",
            inner.x,
            inner.y + 14.0 * k,
            if narrow { 14.0 } else { 16.0 },
            INK,
        );
        let mode = if self.many_hands {
            "много рук: 3 на задачу"
        } else {
            "одна рука: 1 на задачу"
        };
        let audit = if self.since_audit >= AUDIT_EVERY {
            "аудит доступен".to_string()
        } else {
            format!("аудит через {} мес.", AUDIT_EVERY - self.since_audit)
        };
        let st = format!("{mode} · {audit}");
        let sw = measure(&f.regular, &st, small);
        text(
            &f.regular,
            &st,
            inner.right() - sw,
            inner.y + 14.0 * k,
            small,
            if self.many_hands { TEAL } else { AMBER },
        );

        let top = inner.y + 28.0 * k;
        let bottom = inner.bottom() - 16.0 * k;
        let gap = 8.0 * k;
        let cw = (inner.w - gap * (N as f32 - 1.0)) / N as f32;
        let bar_bottom = bottom - 34.0 * k;
        let bar_top = top + 22.0 * k;
        let max_rate = (0..N).map(|i| self.rate(i)).fold(0.25, f64::max) as f32;
        for i in 0..N {
            let x = inner.x + i as f32 * (cw + gap);
            let sel = i == self.selected;
            let bg = if self.caught && i == self.loyal {
                mix(AMBER, CARD, 0.25)
            } else if sel {
                mix(TEAL, CARD, 0.12)
            } else {
                PAPER
            };
            rrect(x, top, cw, bottom - top, 10.0 * k, bg);
            if sel {
                draw_rectangle_lines(x, top, cw, bottom - top, 2.0 * k, TEAL);
            }
            let name_c = if self.suspended[i] { MUTED } else { INK };
            text(&f.bold, NAMES[i], x + 8.0 * k, top + 17.0 * k, 15.0, name_c);
            let mark = match self.audits[i] {
                Some(true) => ("улики", AMBER),
                Some(false) => ("чисто", TEAL),
                None => ("", MUTED),
            };
            if self.suspended[i] {
                text(
                    &f.regular,
                    "отстр.",
                    x + 24.0 * k,
                    top + 17.0 * k,
                    small - 1.0,
                    MUTED,
                );
            } else if !mark.0.is_empty() {
                text(
                    &f.bold,
                    mark.0,
                    x + 24.0 * k,
                    top + 17.0 * k,
                    small - 1.0,
                    mark.1,
                );
            }
            // divergence bar
            let rate = self.rate(i) as f32;
            let bh = (bar_bottom - bar_top) * (rate / max_rate).min(1.0);
            let bw = cw * 0.42;
            let bx = x + (cw - bw) / 2.0;
            draw_rectangle(bx, bar_top, bw, bar_bottom - bar_top, mix(LINE, PAPER, 0.5));
            if bh > 0.0 {
                let c = if rate > 0.12 { AMBER } else { SKY };
                draw_rectangle(bx, bar_bottom - bh, bw, bh, c);
            }
            let pct = format!("{:.0}%", rate * 100.0);
            let pw = measure(&f.bold, &pct, 14.0);
            text(
                &f.bold,
                &pct,
                x + (cw - pw) / 2.0,
                bar_bottom + 16.0 * k,
                14.0,
                INK,
            );
            let tl = format!("{} зад.", self.tasks[i]);
            let tw = measure(&f.regular, &tl, small - 1.5);
            text(
                &f.regular,
                &tl,
                x + (cw - tw) / 2.0,
                bar_bottom + 29.0 * k,
                small - 1.5,
                MUTED,
            );
        }
        let lines = wrap(&f.regular, &self.last, small, inner.w);
        if let Some(l) = lines.first() {
            text(
                &f.regular,
                l,
                inner.x,
                inner.bottom() + 4.0 * k,
                small,
                MUTED,
            );
        }
    }

    fn side(&mut self, ui: &mut Ui, f: &Fonts, r: Rect, narrow: bool) {
        let k = dpi();
        let body = if narrow { 14.5 } else { 17.0 };
        let btn_h = if narrow { 33.0 * k } else { 44.0 * k };
        let gap = 8.0 * k;
        let buttons_h = 4.0 * btn_h + 3.0 * gap;
        let metrics_h = if narrow { 16.0 * k } else { 56.0 * k };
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
        if narrow {
            let s = format!(
                "сезон {} · месяц {} · поймано {} · ложных обвинений {}",
                self.seasons, self.t, self.caught_total, self.false_accusations
            );
            text(&f.regular, &s, r.x, my + 14.0 * k, ms - 1.0, MUTED);
        } else {
            let items = [
                (
                    format!("сезон {}", self.seasons),
                    format!("месяц {}", self.t),
                ),
                (self.caught_total.to_string(), "поймано".to_string()),
                (
                    self.false_accusations.to_string(),
                    "ошибок палаты".to_string(),
                ),
                (
                    if self.caught {
                        self.bent.to_string()
                    } else {
                        "?".into()
                    },
                    "искажено".to_string(),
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
        let w3 = (r.w - 2.0 * gap) / 3.0;
        let row = |i: usize| by + i as f32 * (btn_h + gap);
        let on = self.step >= 1;
        if self.caught {
            if ui.button(
                f,
                Rect::new(r.x, row(0), w3 * 2.0 + gap, btn_h),
                "Новый сезон",
                Style::Primary,
                true,
            ) {
                self.new_season();
            }
        } else if ui.button(
            f,
            Rect::new(r.x, row(0), w3 * 2.0 + gap, btn_h),
            "Следующий месяц",
            Style::Primary,
            on,
        ) {
            self.advance();
        }
        let auto = if self.auto { "Пауза" } else { "Авто" };
        if ui.button(
            f,
            Rect::new(r.x + 2.0 * (w3 + gap), row(0), w3, btn_h),
            auto,
            Style::Secondary,
            on && !self.caught,
        ) {
            self.auto = !self.auto;
        }
        // navigator picker
        let w5 = (r.w - 4.0 * gap) / N as f32;
        for i in 0..N {
            let st = if i == self.selected {
                Style::Primary
            } else {
                Style::Secondary
            };
            if ui.button(
                f,
                Rect::new(r.x + i as f32 * (w5 + gap), row(1), w5, btn_h),
                NAMES[i],
                st,
                on && !self.suspended[i],
            ) {
                self.selected = i;
            }
        }
        let can_audit = self.step >= 3 && self.since_audit >= AUDIT_EVERY && !self.caught;
        let al = if narrow {
            format!("Аудит {}", NAMES[self.selected])
        } else {
            format!("Глубокий аудит {}", NAMES[self.selected])
        };
        if ui.button(
            f,
            Rect::new(r.x, row(2), (r.w - gap) / 2.0, btn_h),
            &al,
            Style::Secondary,
            can_audit,
        ) {
            let n = self.selected;
            self.audit(n);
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
        let acl = format!("Обвинить {}", NAMES[self.selected]);
        if ui.button(
            f,
            Rect::new(r.x + (r.w + gap) / 2.0, row(2), (r.w - gap) / 2.0, btn_h),
            &acl,
            Style::Warn,
            self.step >= 4 && !self.caught,
        ) {
            let n = self.selected;
            self.accuse(n);
        }
        let ml = if self.many_hands {
            "Режим: много рук"
        } else {
            "Режим: одна рука"
        };
        if ui.button(
            f,
            Rect::new(r.x, row(3), r.w, btn_h),
            ml,
            Style::Ghost,
            self.step >= 5,
        ) {
            self.many_hands = !self.many_hands;
            log(
                5,
                "hands",
                &[
                    ("many", V::B(self.many_hands)),
                    ("month", V::I(self.t as i64)),
                ],
            );
            let msg = if self.many_hands {
                "Много рук: три навигатора на задачу, расхождения снова видны."
            } else {
                "Одна рука: сравнивать не с чем. Расхождений больше не будет."
            };
            self.toast(msg);
        }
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
