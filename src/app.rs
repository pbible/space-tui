//! Application state and the 'update' half of the event loop.

use std::sync::Arc;
use std::sync::atomic::AtomicU64;

use crate::assets::sprite::Sprite;
use crate::event::Event;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::widgets::canvas::Shape;

pub struct App {
    pub should_quit: bool,
    pub interval_ms: Arc<AtomicU64>,
    pub sprites: Vec<Box<dyn Shape>>,
}

impl App {
    pub fn new(interval_ms: Arc<AtomicU64>, sprites: Vec<Box<dyn Shape>>) -> Self {
        Self {
            should_quit: false,
            interval_ms,
            sprites,
        }
    }

    pub fn handle_event(&mut self, event: Event) {
        match event {
            Event::Key(key) => self.on_key(key),
        }
    }

    // ---- keys ---------------------------------------------------------

    fn on_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('q') {
            self.should_quit = true;
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}
