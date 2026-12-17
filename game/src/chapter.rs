//! One chapter of the game: rules (through `symb_core`), state for the page, a valley to draw.

use crate::valley::Valley;
use serde_json::Value;

pub trait Chapter {
    /// A command from the page: `name` with an optional argument.
    fn cmd(&mut self, name: &str, arg: &str);
    /// Real time passes (auto mode).
    fn tick(&mut self, _dt: f32) {}
    /// Everything the page needs to draw panels and buttons.
    fn state(&self) -> Value;
    fn valley(&mut self) -> &mut Valley;
    /// A message to show over the valley, if the last command produced one.
    fn take_toast(&mut self) -> Option<String>;
}

/// Auto mode helper: fires `every` seconds while on.
#[derive(Default)]
pub struct Auto {
    pub on: bool,
    timer: f32,
}

impl Auto {
    pub fn fire(&mut self, dt: f32, every: f32) -> bool {
        if !self.on {
            return false;
        }
        self.timer += dt;
        if self.timer >= every {
            self.timer = 0.0;
            true
        } else {
            false
        }
    }
}
