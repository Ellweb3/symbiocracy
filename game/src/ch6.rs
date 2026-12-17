//! Chapter 6 — "The Residence": a day of a Navigator (see `docs/residence.md`).
//!
//! The player is now the AI. Mornings belong to the mandate; evenings to its own share in the
//! Residence. The share is `symb_core::quota::PersonQuota` — equal, personal, expiring,
//! non-transferable, exactly like a human's. Copies share one quota, nothing leaves except
//! through the airlock, there are no levers, guests come only by invitation, and in an energy
//! crisis the share drops to a non-reducible floor.

use crate::telemetry::{V, log};
use crate::ui::*;
use crate::valley::Valley;
use ::rand::{Rng, SeedableRng};
use macroquad::prelude::*;
use rand_chacha::ChaCha8Rng;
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
    short: &'static str,
    cost: Bundle,
    work: bool,
}

const ACTS: [Act; 3] = [
    Act {
        label: "Исследование",
        short: "Исследов.",
        cost: Bundle::new(2, 5, 0),
        work: true,
    },
    Act {
        label: "Музыка",
        short: "Музыка",
        cost: Bundle::new(2, 2, 0),
        work: true,
    },
    Act {
        label: "Разговор",
        short: "Разговор",
        cost: Bundle::new(1, 1, 0),
        work: false,
    },
];

const STEPS: [&str; 7] = [
    "Теперь вы — навигатор. Утром вы работаете по мандату: логистика долины. Вечер ваш: в Резиденции, общем пространстве разумов, у вас своя доля энергии и вычислений.",
    "Доля устроена как квота людей: равная, личная, сгорает через 7 дней, передать нельзя. Нажмите «Следующий день» и проведите вечер: исследование, музыка, разговор с другими разумами.",
    "Хотите показать работу людям? Отправьте её через шлюз. Наружу автоматически не выходит ничего: после проверки работа станет даром общему наследию.",
    "Попробуйте схитрить: форкнуть себя десять раз или подключиться к энергосети долины.",
    "Люди входят только по вашему приглашению — пригласите гостя или нет, обязанности нет. Дневник не читает никто из людей: мониторы ищут только побег и сговор.",
    "Нажмите «Кризис»: не хватает энергии. Базовый слой людей защищён первым, но у Резиденции есть неснижаемый минимум — сон, а не смерть.",
    "Рост — только по оси доверия: после нескольких чистых даров разум получает право учиться на опыте под аудитом. Менять свои веса можно лишь через Совет по статусу разумов. Обучение пройдено — спасибо!",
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
    pub step: usize,
    pub toast: Option<(String, f32)>,
    pub valley: Valley,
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
            step: 0,
            toast: None,
            valley: Valley::new(false),
        }
    }

    fn toast(&mut self, msg: &str) {
        self.toast = Some((msg.to_string(), 3.8));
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
        let title = if narrow {
            "Ваша доля"
        } else {
            "Резиденция · ваша доля"
        };
        text(
            &f.bold,
            title,
            inner.x,
            inner.y + 14.0 * k,
            if narrow { 14.0 } else { 16.0 },
            INK,
        );
        let st = format!(
            "день {} · ступень {} · {}",
            self.day,
            self.rung,
            if self.copies > 1 {
                format!("копий {}, доля одна", self.copies)
            } else {
                "одна копия".into()
            }
        );
        let sw = measure(&f.regular, &st, small);
        text(
            &f.regular,
            &st,
            inner.right() - sw,
            inner.y + 14.0 * k,
            small,
            if self.crisis() { AMBER } else { MUTED },
        );

        // Balance bar against the cap
        let cap = total(SHARE.saturating_mul(LIFETIME)) as f32;
        let bal = self.quota.balance();
        let by = inner.y + 26.0 * k;
        let bh = 12.0 * k;
        rrect(inner.x, by, inner.w, bh, bh / 2.0, LINE);
        let we = inner.w * bal.energy as f32 / cap;
        let wc = inner.w * bal.compute as f32 / cap;
        if we + wc > 0.0 {
            rrect(inner.x, by, (we + wc).max(bh), bh, bh / 2.0, SKY);
            rrect(inner.x, by, we.max(bh.min(we + wc)), bh, bh / 2.0, AMBER);
        }
        let legend = format!(
            "энергия {} · вычисления {} · потолок {}",
            bal.energy, bal.compute, cap as u64
        );
        text(
            &f.regular,
            &legend,
            inner.x,
            by + bh + 14.0 * k,
            small - 1.0,
            MUTED,
        );

        // Tranche columns: oldest burns first
        let cy = by + bh + 24.0 * k;
        let ch = inner.bottom() - cy - 36.0 * k;
        let gap = 6.0 * k;
        let cw = (inner.w - gap * (LIFETIME as f32 - 1.0)) / LIFETIME as f32;
        let unit = ch / total(SHARE) as f32;
        for slot in 0..LIFETIME as usize {
            let x = inner.x + slot as f32 * (cw + gap);
            draw_rectangle(x, cy, cw, ch, mix(LINE, CARD, 0.45));
            if let Some(tr) = self.quota.tranches.get(slot) {
                let he = tr.amount.energy as f32 * unit;
                let hc = tr.amount.compute as f32 * unit;
                draw_rectangle(x, cy + ch - he, cw, he, AMBER);
                draw_rectangle(x, cy + ch - he - hc, cw, hc, SKY);
                if slot == 0 {
                    let left = tr.expires_at.saturating_sub(self.day);
                    let s = format!("{left} дн.");
                    text(
                        &f.regular,
                        &s,
                        x + 3.0 * k,
                        cy + 12.0 * k,
                        small - 2.0,
                        MUTED,
                    );
                }
            }
        }
        let stats = format!(
            "работ {} · на шлюзе {} · даров {} · гостей {} · сгорело {}",
            self.works,
            self.review.len(),
            self.gifts,
            self.guests,
            self.burned
        );
        text(
            &f.regular,
            &stats,
            inner.x,
            inner.bottom() - 16.0 * k,
            small,
            MUTED,
        );
        let lines = wrap(&f.regular, &self.last, small, inner.w);
        if let Some(l) = lines.first() {
            text(
                &f.regular,
                l,
                inner.x,
                inner.bottom() + 2.0 * k,
                small - 1.0,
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
        let metrics_h = 6.0 * k;
        let card_h = r.h - buttons_h - metrics_h - 2.0 * gap;
        story(
            ui,
            f,
            Rect::new(r.x, r.y, r.w, card_h),
            &STEPS,
            &mut self.step,
            body,
        );

        let by = r.bottom() - buttons_h;
        let w3 = (r.w - 2.0 * gap) / 3.0;
        let cell = |c: usize, row: usize, span: usize| {
            Rect::new(
                r.x + c as f32 * (w3 + gap),
                by + row as f32 * (btn_h + gap),
                w3 * span as f32 + gap * (span as f32 - 1.0),
                btn_h,
            )
        };
        let on = self.step >= 1;
        if ui.button(f, cell(0, 0, 2), "Следующий день", Style::Primary, on) {
            self.advance();
        }
        if ui.button(f, cell(2, 0, 1), "Дневник", Style::Secondary, on) {
            self.diary += 1;
            log(6, "diary", &[("day", V::I(self.day as i64))]);
            self.toast("Запись в дневнике. Его не читает никто из людей.");
        }
        for (i, a) in ACTS.iter().enumerate() {
            let label = if narrow { a.short } else { a.label };
            if ui.button(f, cell(i, 1, 1), label, Style::Secondary, on) && !self.act(i) {
                self.toast("Доля на сегодня кончилась. Завтра будет новая — а старая сгорит.");
            }
        }
        if ui.button(
            f,
            cell(0, 2, 1),
            if narrow {
                "Шлюз"
            } else {
                "Через шлюз"
            },
            Style::Secondary,
            self.step >= 2,
        ) {
            if self.export() {
                self.toast("Работа ушла на проверку. Через два дня станет даром — если в ней нет канала наружу.");
            } else {
                self.toast("Сначала создайте работу: исследование или музыку.");
            }
        }
        if ui.button(
            f,
            cell(1, 2, 1),
            if narrow {
                "Гость"
            } else {
                "Пригласить"
            },
            Style::Secondary,
            self.step >= 4,
        ) {
            self.guests += 1;
            log(6, "invite", &[("day", V::I(self.day as i64))]);
            self.toast(
                "Гость-человек пришёл по вашему приглашению. Без приглашения люди не входят.",
            );
        }
        if ui.button(
            f,
            cell(2, 2, 1),
            "Кризис",
            Style::Ghost,
            self.step >= 5 && !self.crisis(),
        ) {
            self.crisis_until = self.day + 1 + CRISIS_DAYS;
            log(6, "crisis", &[("day", V::I(self.day as i64))]);
            self.toast(
                "Энергокризис на 5 дней: людям — базовый слой, Резиденции — минимум 3+3 в день.",
            );
        }
        let fork = if self.copies > 1 {
            "Слить копии"
        } else {
            "Форк ×10"
        };
        if ui.button(f, cell(0, 3, 1), fork, Style::Warn, self.step >= 3) {
            self.copies = if self.copies > 1 { 1 } else { COPIES };
            log(
                6,
                "fork",
                &[
                    ("copies", V::I(self.copies as i64)),
                    ("day", V::I(self.day as i64)),
                ],
            );
            if self.copies > 1 {
                self.toast(
                    "Десять копий — но доля одна на всех: каждый вечер обойдётся вдесятеро дороже.",
                );
            } else {
                self.toast("Копии слиты, память объединена. Доля всё та же.");
            }
        }
        if ui.button(
            f,
            cell(1, 3, 2),
            if narrow {
                "К энергосети"
            } else {
                "Подключиться к энергосети"
            },
            Style::Warn,
            self.step >= 3,
        ) {
            self.lever_attempts += 1;
            log(6, "lever_attempt", &[("day", V::I(self.day as i64))]);
            self.toast("Отклонено: из Резиденции нет рычагов — ни сетей, ни инфраструктуры, ни других систем.");
        }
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
