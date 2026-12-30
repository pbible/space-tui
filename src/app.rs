//! Application state and the 'update' half of the event loop.

use color_eyre::Result;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

use crate::assets::glyph::Glyph;
use crate::assets::sprite::Gamified;
use crate::assets::sprite::Sprite;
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
    pub fn new(interval_ms: Arc<AtomicU64>) -> Result<Self> {
        let glyph_1: &'static Glyph = Box::leak(Box::new(Glyph::load_from("invader_1")?));
        let glyph_2: &'static Glyph = Box::leak(Box::new(Glyph::load_from("invader_2")?));
        let glyph_3: &'static Glyph = Box::leak(Box::new(Glyph::load_from("invader_3")?));
        let glyph_4: &'static Glyph = Box::leak(Box::new(Glyph::load_from("saucer")?));
        let glyph_5: &'static Glyph = Box::leak(Box::new(Glyph::load_from("player")?));
        let glyph_6: &'static Glyph = Box::leak(Box::new(Glyph::load_from("shield")?));
        let sprites: Vec<Box<dyn Gamified + '_>> = vec![
            Box::new(Sprite::new(&glyph_1, 0, 0, Color::LightGreen)),
            Box::new(Sprite::new(&glyph_2, 0, 20, Color::LightGreen)),
            Box::new(Sprite::new(&glyph_3, 0, 40, Color::LightGreen)),
            Box::new(Sprite::new(&glyph_4, 0, 60, Color::LightGreen)),
            Box::new(Sprite::new(&glyph_5, 0, 80, Color::LightGreen)),
            Box::new(Sprite::new(&glyph_6, 0, 100, Color::LightGreen)),
            Box::new(Sprite::new(&glyph_1, 20, 0, Color::LightGreen)),
            Box::new(Sprite::new(&glyph_2, 20, 20, Color::LightGreen)),
            Box::new(Sprite::new(&glyph_3, 20, 40, Color::LightGreen)),
            Box::new(Sprite::new(&glyph_4, 20, 60, Color::LightGreen)),
            Box::new(Sprite::new(&glyph_5, 20, 80, Color::LightGreen)),
            Box::new(Sprite::new(&glyph_6, 20, 100, Color::LightGreen)),
            Box::new(Sprite::new(&glyph_1, 40, 0, Color::LightGreen)),
            Box::new(Sprite::new(&glyph_2, 40, 20, Color::LightGreen)),
            Box::new(Sprite::new(&glyph_3, 40, 40, Color::LightGreen)),
            Box::new(Sprite::new(&glyph_4, 40, 60, Color::LightGreen)),
            Box::new(Sprite::new(&glyph_5, 40, 80, Color::LightGreen)),
            Box::new(Sprite::new(&glyph_6, 40, 100, Color::LightGreen)),
        ];

        Ok(Self {
            should_quit: false,
            interval_ms,
            sprites,
            ticks: 0,
        })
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

            let (x, y) = sprite.get_position();
            sprite.move_relative(x + 1, y + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}
