//! Application state and the 'update' half of the event loop.

use std::sync::Arc;
use std::sync::atomic::AtomicU64;

use crate::assets::sprite::Gamified;
use crate::event::Event;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::prelude::Color;

pub struct App {
    pub should_quit: bool,
    pub interval_ms: Arc<AtomicU64>,
    pub sprites: Vec<Box<dyn Gamified>>,
    pub ticks: u64,
}

impl App {
    pub fn new(interval_ms: Arc<AtomicU64>, sprites: Vec<Box<dyn Gamified>>) -> Self {
        Self {
            should_quit: false,
            interval_ms,
            sprites,
            ticks: 0,
        }
    }

    pub fn handle_event(&mut self, event: Event) {
        match event {
            Event::Key(key) => self.on_key(key),
            Event::Tick => self.on_tick(),
        }
    }

    // ---- keys ---------------------------------------------------------

    fn on_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('q') {
            self.should_quit = true;
            return;
        }
    }

    fn on_tick(&mut self) {
        self.ticks += 1;

        for sprite in self.sprites.iter_mut() {
            let color = if self.ticks % 2 == 0 {
                Color::Green
            } else {
                Color::Red
            };
            sprite.set_color(color);

            sprite.increment_frame();

            //let (x, y) = sprite.get_position();
            //sprite.move_relative(x + 1, y + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}
