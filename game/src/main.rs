//! The Valley — Chapter 1: "Quotas that burn".
//!
//! An explorable explanation of the second contour of the Charter. The quota rules are not
//! reimplemented here: every issue / expire / consume goes through `symb_core::quota`, the same
//! code the simulator uses. The game only draws what the referee decides.

mod ui;
mod valley;

use macroquad::prelude::*;
use symb_core::quota::PersonQuota;
use symb_core::{Bundle, Tick};
use ui::*;

const LIFETIME: Tick = 14;
const ISSUE: Bundle = Bundle::new(30, 20, 10);

struct Spend {
    label: &'static str,
    cost: Bundle,
}

const SPENDS: [Spend; 3] = [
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

const STEPS: [&str; 7] = [
    "Это ваша долина. Здесь живут люди, а логистикой занимаются ИИ-навигаторы. Человек — драйвер, ИИ — навигатор. Ваш дом — с бирюзовой крышей.",
    "Каждый месяц каждый житель получает одинаковую долю общего наследия: энергию, вычисления и землю. Нажмите «Следующий месяц» и посмотрите, как появляется новая доля.",
    "Доля живёт 14 месяцев, потом неиспользованное сгорает — это крайний левый столбик. Тратьте на то, что вам важно: квота всегда списывается с той доли, которая сгорит раньше.",
    "Попробуйте накопить: включите «Авто» и ничего не тратьте. Баланс упрётся в потолок — больше четырнадцати долей не бывает ни у кого.",
    "А если отдать долю соседу? Или продать её? Попробуйте.",
    "Почему так. Деньги можно копить и передавать, поэтому они превращаются во власть. Квоты — нет: они равные, личные и сгорают. Достаток есть у всех, а купить чужой голос нечем.",
    "Это не только правило, но и теорема: в формальной модели на Lean доказано, что баланс никогда не превысит потолок (quota_bounded). Дальше — глава 2: лотерея на дом у моря. Скоро.",
];

const MONTHS: [&str; 12] = [
    "январь",
    "февраль",
    "март",
    "апрель",
    "май",
    "июнь",
    "июль",
    "август",
    "сентябрь",
    "октябрь",
    "ноябрь",
    "декабрь",
];

/// Where each live tranche is drawn; keyed by its expiry tick so it can slide smoothly.
struct ColumnView {
    expires_at: Tick,
    x: f32,
    appear: f32,
    flash: f32,
}

struct Particle {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    color: Color,
    size: f32,
}

struct Game {
    t: Tick,
    quota: PersonQuota,
    columns: Vec<ColumnView>,
    particles: Vec<Particle>,
    step: usize,
    auto: bool,
    auto_timer: f32,
    consumed: u64,
    burned: u64,
    rejected: u32,
    toast: Option<(String, f32)>,
    valley: valley::Valley,
    shown_balance: f32,
}

fn total(b: Bundle) -> u64 {
    b.energy + b.compute + b.land
}

fn cap() -> Bundle {
    ISSUE.saturating_mul(LIFETIME)
}

impl Game {
    fn new() -> Self {
        let mut quota = PersonQuota::default();
        quota.issue(ISSUE, LIFETIME);
        Self {
            t: 0,
            quota,
            columns: Vec::new(),
            particles: Vec::new(),
            step: 0,
            auto: false,
            auto_timer: 0.0,
            consumed: 0,
            burned: 0,
            rejected: 0,
            toast: None,
            valley: valley::Valley::new(),
            shown_balance: 0.0,
        }
    }

    /// One month passes: the referee expires old tranches and issues a new one.
    fn advance(&mut self, panel: Rect) {
        self.t += 1;
        let expired = self.quota.expire_at(self.t);
        for tr in expired {
            let left = total(tr.amount);
            self.burned += left;
            if let Some(col) = self.columns.iter().find(|c| c.expires_at == tr.expires_at) {
                self.burst(col.x, panel, tr.amount);
            }
        }
        self.quota.issue(ISSUE, self.t + LIFETIME);
        self.valley.month = (self.t % 12) as usize;
    }

    fn burst(&mut self, x: f32, panel: Rect, amount: Bundle) {
        let k = dpi();
        let n = 10 + (total(amount) / 4).min(40) as usize;
        let base_y = panel.y + panel.h * 0.78;
        for i in 0..n {
            let color = if (i as u64) < n as u64 * amount.energy / total(amount).max(1) {
                AMBER
            } else {
                Color::new(0.55, 0.53, 0.5, 1.0)
            };
            self.particles.push(Particle {
                pos: vec2(
                    x + rand::gen_range(0.0, 14.0 * k),
                    base_y - rand::gen_range(0.0, 60.0 * k),
                ),
                vel: vec2(
                    rand::gen_range(-18.0, 18.0) * k,
                    rand::gen_range(-70.0, -25.0) * k,
                ),
                life: rand::gen_range(0.7, 1.5),
                color,
                size: rand::gen_range(1.5, 3.5) * k,
            });
        }
    }

    fn spend(&mut self, s: &Spend) {
        let before: Vec<(Tick, u64)> = self
            .quota
            .tranches
            .iter()
            .map(|t| (t.expires_at, total(t.amount)))
            .collect();
        match self.quota.consume(s.cost) {
            Ok(()) => {
                self.consumed += total(s.cost);
                for tr in &self.quota.tranches {
                    let was = before
                        .iter()
                        .find(|(e, _)| *e == tr.expires_at)
                        .map(|p| p.1);
                    if was.is_some_and(|w| w != total(tr.amount))
                        && let Some(c) = self
                            .columns
                            .iter_mut()
                            .find(|c| c.expires_at == tr.expires_at)
                    {
                        c.flash = 1.0;
                    }
                }
                // Tranches drained to zero disappear from the list: flash them too.
                for (e, _) in &before {
                    if !self.quota.tranches.iter().any(|t| t.expires_at == *e)
                        && let Some(c) = self.columns.iter_mut().find(|c| c.expires_at == *e)
                    {
                        c.flash = 1.0;
                    }
                }
                self.valley.celebrate();
                self.toast(format!("{}: списано с самых старых долей", s.label));
            }
            Err(_) => self.toast("Не хватает квоты. Подождите месяц-другой.".into()),
        }
    }

    fn toast(&mut self, msg: String) {
        self.toast = Some((msg, 3.2));
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Долина · Симбиократия".into(),
        window_width: 1280,
        window_height: 800,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let fonts = Fonts::load();
    let mut g = Game::new();
    let mut ui = Ui::default();

    loop {
        let dt = get_frame_time().min(0.05);
        let k = dpi();
        let (sw, sh) = (screen_width(), screen_height());
        let narrow = sw / k < 860.0;
        clear_background(PAPER);
        ui.begin();

        // ---------- layout ----------
        let pad = 18.0 * k;
        let header_h = if narrow { 58.0 * k } else { 74.0 * k };
        let (valley_r, panel_r, side_r) = if narrow {
            let vh = (sh * 0.27).max(170.0 * k);
            let ph = 176.0 * k;
            let v = Rect::new(pad, header_h, sw - 2.0 * pad, vh);
            let p = Rect::new(pad, v.bottom() + 8.0 * k, sw - 2.0 * pad, ph);
            let s = Rect::new(
                pad,
                p.bottom() + 10.0 * k,
                sw - 2.0 * pad,
                sh - p.bottom() - 10.0 * k - pad,
            );
            (v, p, s)
        } else {
            let side_w = (sw * 0.32).clamp(330.0 * k, 430.0 * k);
            let main_w = sw - side_w - 3.0 * pad;
            let ph = (sh * 0.34).clamp(200.0 * k, 270.0 * k);
            let v = Rect::new(pad, header_h, main_w, sh - header_h - ph - 2.0 * pad);
            let p = Rect::new(pad, v.bottom() + pad * 0.6, main_w, ph);
            let s = Rect::new(v.right() + pad, header_h, side_w, sh - header_h - pad);
            (v, p, s)
        };

        // ---------- header ----------
        let title_size = if narrow { 19.0 } else { 26.0 };
        text(&fonts.bold, "Долина", pad, header_h * 0.48, title_size, INK);
        let tw = measure(&fonts.bold, "Долина", title_size);
        text(
            &fonts.regular,
            "· Глава 1: Квоты, которые сгорают",
            pad + tw + 8.0 * k,
            header_h * 0.48,
            if narrow { 14.0 } else { 19.0 },
            MUTED,
        );
        text(
            &fonts.regular,
            "Человек — драйвер, ИИ — навигатор",
            pad,
            header_h * 0.82,
            if narrow { 12.0 } else { 14.0 },
            TEAL,
        );

        // ---------- valley ----------
        g.valley.update(dt);
        g.valley.draw(valley_r, &fonts);

        // ---------- auto ----------
        if g.auto {
            g.auto_timer += dt;
            if g.auto_timer > 0.9 {
                g.auto_timer = 0.0;
                g.advance(panel_r);
            }
        }

        // ---------- quota panel ----------
        draw_panel(&mut g, panel_r, &fonts, dt, narrow);

        // ---------- side: narrative + controls ----------
        draw_side(&mut g, &mut ui, side_r, panel_r, &fonts, narrow);

        // ---------- particles ----------
        g.particles.retain_mut(|p| {
            p.life -= dt;
            p.pos += p.vel * dt;
            p.vel.y += 30.0 * k * dt;
            let a = (p.life / 1.2).clamp(0.0, 1.0);
            draw_circle(p.pos.x, p.pos.y, p.size, Color { a, ..p.color });
            p.life > 0.0
        });

        // ---------- toast ----------
        if let Some((msg, ttl)) = &mut g.toast {
            *ttl -= dt;
            let a = (*ttl).clamp(0.0, 0.4) / 0.4;
            let size = if narrow { 14.0 } else { 16.0 };
            let lines = wrap(&fonts.regular, msg, size, valley_r.w * 0.8);
            let lh = size * 1.35 * k;
            let w = lines
                .iter()
                .map(|l| measure(&fonts.regular, l, size))
                .fold(0.0, f32::max)
                + 32.0 * k;
            let h = lh * lines.len() as f32 + 18.0 * k;
            let x = valley_r.x + (valley_r.w - w) / 2.0;
            let y = valley_r.y + 12.0 * k;
            rrect(x, y, w, h, 10.0 * k, mix(INK, PAPER, a));
            for (i, l) in lines.iter().enumerate() {
                text(
                    &fonts.regular,
                    l,
                    x + 16.0 * k,
                    y + 9.0 * k + lh * (i as f32 + 0.78),
                    size,
                    mix(PAPER, mix(INK, PAPER, a), a),
                );
            }
            if *ttl <= 0.0 {
                g.toast = None;
            }
        }

        next_frame().await;
    }
}

fn draw_panel(g: &mut Game, r: Rect, f: &Fonts, dt: f32, narrow: bool) {
    let k = dpi();
    rrect(r.x, r.y, r.w, r.h, 14.0 * k, CARD);
    let inner = Rect::new(
        r.x + 16.0 * k,
        r.y + 12.0 * k,
        r.w - 32.0 * k,
        r.h - 24.0 * k,
    );
    let small = if narrow { 12.0 } else { 13.0 };

    // Title + legend
    text(
        &f.bold,
        "Ваша квота",
        inner.x,
        inner.y + 14.0 * k,
        if narrow { 14.0 } else { 16.0 },
        INK,
    );
    let mut lx = inner.right();
    for (name, c) in [("Земля", TEAL), ("Вычисления", SKY), ("Энергия", AMBER)]
    {
        let w = measure(&f.regular, name, small);
        lx -= w;
        text(&f.regular, name, lx, inner.y + 14.0 * k, small, MUTED);
        lx -= 14.0 * k;
        draw_rectangle(lx, inner.y + 4.0 * k, 9.0 * k, 9.0 * k, c);
        lx -= 12.0 * k;
    }

    // Balance meter
    let bal = g.quota.balance();
    let ratio = total(bal) as f32 / total(cap()) as f32;
    g.shown_balance += (ratio - g.shown_balance) * (1.0 - (-8.0 * dt).exp());
    let my = inner.y + 26.0 * k;
    let mh = 10.0 * k;
    let mw = inner.w;
    rrect(inner.x, my, mw, mh, mh / 2.0, LINE);
    if g.shown_balance > 0.005 {
        rrect(
            inner.x,
            my,
            (mw * g.shown_balance).max(mh),
            mh,
            mh / 2.0,
            TEAL,
        );
    }
    // dashed cap marker at 100%
    let cx = inner.x + mw - 1.0 * k;
    let mut yy = my - 6.0 * k;
    while yy < my + mh + 6.0 * k {
        draw_line(cx, yy, cx, yy + 3.0 * k, 1.5 * k, INK);
        yy += 5.0 * k;
    }
    let label = format!("баланс {:.0}% от потолка «14 долей»", ratio * 100.0);
    text(
        &f.regular,
        &label,
        inner.x,
        my + mh + 16.0 * k,
        small,
        MUTED,
    );

    // Columns
    let top = my + mh + 26.0 * k;
    let bottom = inner.bottom() - 16.0 * k;
    let col_area_h = bottom - top;
    let gap = 5.0 * k;
    let cw = (inner.w - gap * (LIFETIME as f32 - 1.0)) / LIFETIME as f32;
    let full = total(ISSUE) as f32;

    // sync views with live tranches
    g.columns.retain(|c| {
        g.quota
            .tranches
            .iter()
            .any(|t| t.expires_at == c.expires_at)
    });
    for tr in &g.quota.tranches {
        if !g.columns.iter().any(|c| c.expires_at == tr.expires_at) {
            g.columns.push(ColumnView {
                expires_at: tr.expires_at,
                x: inner.right(),
                appear: 0.0,
                flash: 0.0,
            });
        }
    }
    // ghost slots
    for i in 0..LIFETIME {
        let x = inner.x + i as f32 * (cw + gap);
        draw_rectangle_lines(x, top, cw, col_area_h, 1.0 * k, LINE);
    }
    for col in g.columns.iter_mut() {
        let slot = col.expires_at.saturating_sub(g.t + 1) as f32;
        let target = inner.x + slot * (cw + gap);
        col.x += (target - col.x) * (1.0 - (-10.0 * dt).exp());
        col.appear = (col.appear + dt * 2.5).min(1.0);
        col.flash = (col.flash - dt * 1.4).max(0.0);
        let Some(tr) = g
            .quota
            .tranches
            .iter()
            .find(|t| t.expires_at == col.expires_at)
        else {
            continue;
        };
        let ease = 1.0 - (1.0 - col.appear).powi(3);
        let mut y = bottom;
        for (v, c) in [
            (tr.amount.energy, AMBER),
            (tr.amount.compute, SKY),
            (tr.amount.land, TEAL),
        ] {
            let h = col_area_h * (v as f32 / full) * ease;
            if h > 0.0 {
                draw_rectangle(col.x, y - h, cw, h, c);
                y -= h;
            }
        }
        if col.flash > 0.0 {
            draw_rectangle_lines(
                col.x - 2.0 * k,
                top - 2.0 * k,
                cw + 4.0 * k,
                col_area_h + 4.0 * k,
                2.5 * k,
                Color {
                    a: col.flash,
                    ..INK
                },
            );
        }
        if slot < 0.5 && total(tr.amount) > 0 {
            // about to burn: warm glow
            let pulse = 0.25 + 0.2 * (get_time() as f32 * 4.0).sin();
            draw_rectangle(
                col.x,
                top,
                cw,
                col_area_h,
                Color {
                    a: pulse * 0.35,
                    ..AMBER
                },
            );
        }
    }
    text(
        &f.regular,
        "сгорит первой",
        inner.x,
        bottom + 13.0 * k,
        small - 1.0,
        AMBER,
    );
    let nw = measure(&f.regular, "новая доля", small - 1.0);
    text(
        &f.regular,
        "новая доля",
        inner.right() - nw,
        bottom + 13.0 * k,
        small - 1.0,
        MUTED,
    );
}

fn draw_side(g: &mut Game, ui: &mut Ui, r: Rect, panel: Rect, f: &Fonts, narrow: bool) {
    let k = dpi();
    let body = if narrow { 14.5 } else { 17.0 };
    let btn_h = if narrow { 40.0 * k } else { 46.0 * k };
    let gap = 8.0 * k;

    // Buttons block at the bottom of the side area
    let cols = 3;
    let bw = (r.w - gap * (cols as f32 - 1.0)) / cols as f32;
    let rows = 3.0;
    let buttons_h = rows * btn_h + (rows - 1.0) * gap;
    let metrics_h = if narrow { 22.0 * k } else { 56.0 * k };
    let card_h = r.h - buttons_h - metrics_h - 2.0 * gap;

    // Narrative card
    rrect(r.x, r.y, r.w, card_h, 14.0 * k, CARD);
    let inner_w = r.w - 36.0 * k;
    let lines = wrap(&f.regular, STEPS[g.step], body, inner_w);
    let lh = body * 1.42 * k;
    let nav_h = 34.0 * k;
    let step_label = format!("{} / {}", g.step + 1, STEPS.len());
    text(
        &f.bold,
        &step_label,
        r.x + 18.0 * k,
        r.y + 26.0 * k,
        body * 0.85,
        TEAL,
    );
    let avail = card_h - 40.0 * k - nav_h - 14.0 * k;
    let shown = ((avail / lh).floor() as usize).max(1);
    for (i, l) in lines.iter().take(shown).enumerate() {
        text(
            &f.regular,
            l,
            r.x + 18.0 * k,
            r.y + 34.0 * k + lh * (i as f32 + 0.85),
            body,
            INK,
        );
    }
    let ny = r.y + card_h - nav_h - 12.0 * k;
    let nb = 110.0 * k;
    if g.step > 0
        && ui.button(
            f,
            Rect::new(r.x + 18.0 * k, ny, nb, nav_h),
            "← Назад",
            Style::Ghost,
            true,
        )
    {
        g.step -= 1;
    }
    if g.step + 1 < STEPS.len()
        && ui.button(
            f,
            Rect::new(r.right() - 18.0 * k - nb, ny, nb, nav_h),
            "Дальше →",
            Style::Primary,
            true,
        )
    {
        g.step += 1;
    }

    // Metrics
    let my = r.y + card_h + gap;
    let month = MONTHS[(g.t % 12) as usize];
    let year = g.t / 12 + 1;
    let ms = if narrow { 12.0 } else { 13.0 };
    if narrow {
        let s = format!(
            "{month}, год {year} · потрачено {} · сгорело {} · передач отклонено {}",
            g.consumed, g.burned, g.rejected
        );
        text(&f.regular, &s, r.x, my + 14.0 * k, ms, MUTED);
    } else {
        let items = [
            (month.to_string(), format!("год {year}")),
            (g.consumed.to_string(), "потрачено".to_string()),
            (g.burned.to_string(), "сгорело".to_string()),
            (g.rejected.to_string(), "передач отклонено".to_string()),
        ];
        let iw = r.w / items.len() as f32;
        for (i, (big, small)) in items.iter().enumerate() {
            let x = r.x + i as f32 * iw;
            text(&f.bold, big, x, my + 22.0 * k, 18.0, INK);
            text(&f.regular, small, x, my + 42.0 * k, ms, MUTED);
        }
    }

    // Buttons
    let by = r.bottom() - buttons_h;
    let cell = |c: usize, row: usize| {
        Rect::new(
            r.x + c as f32 * (bw + gap),
            by + row as f32 * (btn_h + gap),
            bw,
            btn_h,
        )
    };
    let wide = |row: usize, from: usize, span: usize| {
        Rect::new(
            r.x + from as f32 * (bw + gap),
            by + row as f32 * (btn_h + gap),
            bw * span as f32 + gap * (span as f32 - 1.0),
            btn_h,
        )
    };
    if ui.button(
        f,
        wide(0, 0, 2),
        "Следующий месяц",
        Style::Primary,
        g.step >= 1,
    ) {
        g.advance(panel);
    }
    let auto_label = if g.auto {
        "Пауза ❚❚"
    } else {
        "Авто ▶"
    };
    if ui.button(f, cell(2, 0), auto_label, Style::Secondary, g.step >= 3) {
        g.auto = !g.auto;
    }
    for (i, s) in SPENDS.iter().enumerate() {
        let can = s.cost.le(g.quota.balance());
        let style = if can { Style::Secondary } else { Style::Ghost };
        if ui.button(f, cell(i, 1), s.label, style, g.step >= 2) {
            g.spend(s);
        }
    }
    if ui.button(
        f,
        wide(2, 0, 3),
        "Передать долю соседу",
        Style::Warn,
        g.step >= 4,
    ) {
        g.rejected += 1;
        g.toast(
            "Такой операции не существует. Квоты нельзя передать, продать или подарить — поэтому их нельзя превратить в богатство или власть."
                .into(),
        );
    }
}
