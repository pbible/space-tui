//! Application state and the 'update' half of the event loop.

use std::sync::Arc;
use std::sync::atomic::AtomicU64;

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::event::Event;

pub struct App {
    pub should_quit: bool,
    pub interval_ms: Arc<AtomicU64>,
}

impl App {
    pub fn new(interval_ms: Arc<AtomicU64>) -> Self {
        Self {
            should_quit: false,
            interval_ms,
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
