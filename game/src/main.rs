//! The Valley — an explorable explanation of the Symbiocracy Charter.
//!
//! The page (`web/`) draws the story, buttons and panels in HTML. This program keeps the rules —
//! every one goes through `symb_core`, the simulator's own code — and draws the living valley on
//! the canvas. Each frame it takes the page's commands and hands back a JSON snapshot.

mod bridge;
mod ch1;
mod ch2;
mod ch3;
mod ch4;
mod ch5;
mod ch6;
mod chapter;
mod telemetry;
mod ui;
mod valley;

use chapter::Chapter;
use macroquad::prelude::*;
use serde_json::json;
use ui::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "The Valley · Symbiocracy".into(),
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
    let mut chapters: Vec<Box<dyn Chapter>> = vec![
        Box::new(ch1::Ch1::new()),
        Box::new(ch2::Ch2::new()),
        Box::new(ch3::Ch3::new()),
        Box::new(ch4::Ch4::new()),
        Box::new(ch5::Ch5::new()),
        Box::new(ch6::Ch6::new()),
    ];
    let mut current = 0usize;
    let mut toast_id = 0u32;
    let mut toast: Option<String> = None;
    let mut last_sent = String::new();

    loop {
        let dt = get_frame_time().min(0.05);

        // Commands from the page: "chapter:N" or "name[:arg]" for the current chapter.
        while let Some(c) = bridge::poll() {
            let (name, arg) = c.split_once(':').unwrap_or((c.as_str(), ""));
            if name == "lang" {
                set_russian(arg == "ru");
            } else if name == "chapter" {
                if let Ok(n) = arg.parse::<usize>()
                    && n < chapters.len()
                {
                    current = n;
                }
            } else {
                chapters[current].cmd(name, arg);
            }
            if let Some(t) = chapters[current].take_toast() {
                toast_id += 1;
                toast = Some(t);
            }
        }
        for (i, ch) in chapters.iter_mut().enumerate() {
            if i == current {
                ch.tick(dt);
            }
        }
        if let Some(t) = chapters[current].take_toast() {
            toast_id += 1;
            toast = Some(t);
        }

        let snapshot = json!({
            "chapter": current,
            "toast": toast.as_ref().map(|t| json!({"id": toast_id, "text": t})),
            "s": chapters[current].state(),
        })
        .to_string();
        if snapshot != last_sent {
            bridge::publish(&snapshot);
            last_sent = snapshot;
        }

        clear_background(PAPER);
        let (w, h) = (screen_width(), screen_height());
        let v = chapters[current].valley();
        v.update(dt);
        v.draw(Rect::new(8.0, 8.0, w - 16.0, h - 16.0), &fonts);

        next_frame().await;
    }
}
