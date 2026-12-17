//! Palette, fonts and drawing helpers for the valley canvas. Everything else is HTML.

use macroquad::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};

static RUSSIAN: AtomicBool = AtomicBool::new(false);

/// The page's language: English by default, Russian on request ("lang:ru").
pub fn set_russian(on: bool) {
    RUSSIAN.store(on, Ordering::Relaxed);
}

/// Pick the label for the current language.
pub fn tr(en: &'static str, ru: &'static str) -> &'static str {
    if RUSSIAN.load(Ordering::Relaxed) {
        ru
    } else {
        en
    }
}

pub const PAPER: Color = Color::new(0.965, 0.953, 0.925, 1.0);
pub const CARD: Color = Color::new(1.0, 0.995, 0.98, 1.0);
pub const INK: Color = Color::new(0.114, 0.110, 0.102, 1.0);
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
    pub bold: Font,
}

impl Fonts {
    pub fn load() -> Self {
        let bold = load_ttf_font_from_bytes(include_bytes!("../assets/pt-Bold.ttf")).expect("font");
        Self { bold }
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
