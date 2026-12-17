//! Palette, fonts, text helpers and a tiny immediate-mode button.

use macroquad::prelude::*;

pub const PAPER: Color = Color::new(0.965, 0.953, 0.925, 1.0);
pub const CARD: Color = Color::new(1.0, 0.995, 0.98, 1.0);
pub const INK: Color = Color::new(0.114, 0.110, 0.102, 1.0);
pub const MUTED: Color = Color::new(0.42, 0.40, 0.37, 1.0);
pub const LINE: Color = Color::new(0.88, 0.86, 0.82, 1.0);
pub const TEAL: Color = Color::new(0.055, 0.369, 0.357, 1.0);
pub const AMBER: Color = Color::new(0.769, 0.435, 0.157, 1.0);
pub const SKY: Color = Color::new(0.184, 0.365, 0.486, 1.0);

/// Layout unit. macroquad already works in logical pixels, so layout uses 1.0;
/// fonts are rasterised at the physical size for crisp text (see [`text`]).
pub fn dpi() -> f32 {
    1.0
}

fn phys() -> f32 {
    screen_dpi_scale().max(1.0)
}

/// Mix `c` over an opaque background by `a`, giving an opaque colour (no overlap artefacts).
pub fn mix(c: Color, bg: Color, a: f32) -> Color {
    Color::new(
        bg.r + (c.r - bg.r) * a,
        bg.g + (c.g - bg.g) * a,
        bg.b + (c.b - bg.b) * a,
        1.0,
    )
}

pub struct Fonts {
    pub regular: Font,
    pub bold: Font,
}

impl Fonts {
    pub fn load() -> Self {
        let regular =
            load_ttf_font_from_bytes(include_bytes!("../assets/pt-Regular.ttf")).expect("font");
        let bold = load_ttf_font_from_bytes(include_bytes!("../assets/pt-Bold.ttf")).expect("font");
        Self { regular, bold }
    }
}

/// Draw text; `size` is in logical points.
pub fn text(font: &Font, s: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_text_ex(
        s,
        x.round(),
        y.round(),
        TextParams {
            font: Some(font),
            font_size: (size * phys()).round() as u16,
            font_scale: 1.0 / phys(),
            color,
            ..Default::default()
        },
    );
}

pub fn measure(font: &Font, s: &str, size: f32) -> f32 {
    measure_text(s, Some(font), (size * phys()).round() as u16, 1.0 / phys()).width
}

/// Greedy word wrap to `max_w` physical pixels.
pub fn wrap(font: &Font, s: &str, size: f32, max_w: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in s.split_whitespace() {
        let candidate = if cur.is_empty() {
            word.to_string()
        } else {
            format!("{cur} {word}")
        };
        if measure(font, &candidate, size) > max_w && !cur.is_empty() {
            lines.push(std::mem::take(&mut cur));
            cur = word.to_string();
        } else {
            cur = candidate;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// Opaque rounded rectangle.
pub fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    let r = r.min(w / 2.0).min(h / 2.0);
    draw_rectangle(x + r, y, w - 2.0 * r, h, c);
    draw_rectangle(x, y + r, r, h - 2.0 * r, c);
    draw_rectangle(x + w - r, y + r, r, h - 2.0 * r, c);
    for (cx, cy) in [
        (x + r, y + r),
        (x + w - r, y + r),
        (x + r, y + h - r),
        (x + w - r, y + h - r),
    ] {
        draw_circle(cx, cy, r, c);
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Style {
    Primary,
    Secondary,
    Ghost,
    Warn,
}

#[derive(Default)]
pub struct Ui {
    pressed_at: Option<Vec2>,
    released: Option<Vec2>,
}

impl Ui {
    pub fn begin(&mut self) {
        self.released = None;
        let m: Vec2 = mouse_position().into();
        if is_mouse_button_pressed(MouseButton::Left) {
            self.pressed_at = Some(m);
        }
        if is_mouse_button_released(MouseButton::Left)
            && let Some(p) = self.pressed_at.take()
        {
            self.released = Some(p);
        }
    }

    /// A button: returns true when clicked (press and release inside).
    pub fn button(
        &mut self,
        f: &super::Fonts,
        r: Rect,
        label: &str,
        style: Style,
        enabled: bool,
    ) -> bool {
        let k = dpi();
        let m: Vec2 = mouse_position().into();
        let hover = enabled && r.contains(m);
        let down = hover && is_mouse_button_down(MouseButton::Left);
        let (bg, fg, border) = match style {
            Style::Primary => (TEAL, CARD, TEAL),
            Style::Secondary => (CARD, INK, LINE),
            Style::Ghost => (PAPER, MUTED, LINE),
            Style::Warn => (CARD, AMBER, mix(AMBER, CARD, 0.55)),
        };
        let lift = if down { 1.0 * k } else { 0.0 };
        let a = if enabled { 1.0 } else { 0.38 };
        if enabled && !down {
            rrect(
                r.x,
                r.y + 2.0 * k,
                r.w,
                r.h,
                10.0 * k,
                mix(INK, PAPER, 0.07),
            );
        }
        rrect(r.x, r.y + lift, r.w, r.h, 10.0 * k, mix(border, PAPER, a));
        let mut fill = mix(bg, PAPER, if enabled { 1.0 } else { 0.5 });
        if hover && !down {
            fill = Color::new(fill.r * 0.95, fill.g * 0.95, fill.b * 0.95, 1.0);
        }
        rrect(
            r.x + 1.5 * k,
            r.y + 1.5 * k + lift,
            r.w - 3.0 * k,
            r.h - 3.0 * k,
            8.5 * k,
            fill,
        );
        let size = if r.h < 42.0 * k { 13.5 } else { 15.0 };
        let mut s = size;
        while measure(&f.bold, label, s) > r.w - 14.0 * k && s > 10.0 {
            s -= 0.5;
        }
        let tw = measure(&f.bold, label, s);
        super::text(
            &f.bold,
            label,
            r.x + (r.w - tw) / 2.0,
            r.y + lift + r.h / 2.0 + s * 0.36 * k,
            s,
            mix(fg, fill, a),
        );
        enabled
            && self
                .released
                .is_some_and(|p| r.contains(p) && r.contains(m))
    }
}

/// The narrative card with step counter and back / next navigation.
pub fn story(ui: &mut Ui, f: &Fonts, r: Rect, steps: &[&str], step: &mut usize, body: f32) {
    let k = dpi();
    rrect(r.x, r.y, r.w, r.h, 14.0 * k, CARD);
    let nav_h = 34.0 * k;
    let avail = r.h - 40.0 * k - nav_h - 14.0 * k;
    // Shrink the text until the whole step fits the card.
    let mut body = body;
    let mut lines = wrap(&f.regular, steps[*step], body, r.w - 36.0 * k);
    while body > 11.0 && lines.len() as f32 * body * 1.42 * k > avail {
        body -= 0.5;
        lines = wrap(&f.regular, steps[*step], body, r.w - 36.0 * k);
    }
    let lh = body * 1.42 * k;
    let label = format!("{} / {}", *step + 1, steps.len());
    text(
        &f.bold,
        &label,
        r.x + 18.0 * k,
        r.y + 26.0 * k,
        body * 0.85,
        TEAL,
    );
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
    let ny = r.y + r.h - nav_h - 12.0 * k;
    let nb = 110.0 * k;
    if *step > 0
        && ui.button(
            f,
            Rect::new(r.x + 18.0 * k, ny, nb, nav_h),
            "← Назад",
            Style::Ghost,
            true,
        )
    {
        *step -= 1;
    }
    if *step + 1 < steps.len()
        && ui.button(
            f,
            Rect::new(r.right() - 18.0 * k - nb, ny, nb, nav_h),
            "Дальше →",
            Style::Primary,
            true,
        )
    {
        *step += 1;
    }
}

/// A dark message bubble at the top of `area` that fades out.
pub fn draw_toast(f: &Fonts, area: Rect, toast: &mut Option<(String, f32)>, dt: f32, narrow: bool) {
    let k = dpi();
    let Some((msg, ttl)) = toast else { return };
    *ttl -= dt;
    let a = (*ttl).clamp(0.0, 0.4) / 0.4;
    let size = if narrow { 14.0 } else { 16.0 };
    let lines = wrap(&f.regular, msg, size, area.w * 0.8);
    let lh = size * 1.35 * k;
    let w = lines
        .iter()
        .map(|l| measure(&f.regular, l, size))
        .fold(0.0, f32::max)
        + 32.0 * k;
    let h = lh * lines.len() as f32 + 18.0 * k;
    let x = area.x + (area.w - w) / 2.0;
    let y = area.y + 12.0 * k;
    rrect(x, y, w, h, 10.0 * k, mix(INK, PAPER, a));
    for (i, l) in lines.iter().enumerate() {
        text(
            &f.regular,
            l,
            x + 16.0 * k,
            y + 9.0 * k + lh * (i as f32 + 0.78),
            size,
            mix(PAPER, mix(INK, PAPER, a), a),
        );
    }
    if *ttl <= 0.0 {
        *toast = None;
    }
}
