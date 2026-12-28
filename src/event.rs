//! Events flowing into the main loop and the thread that produces input events.

use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event as TermEvent, KeyEvent, KeyEventKind};

/// How often the input thread wakes up when nothing happens.
pub const TICK: Duration = Duration::from_millis(1000);

/// Everything the main loop can receive.
pub enum Event {
    Key(KeyEvent),
    Tick,
}

/// Forward terminal input to the main loop until the channel closes.
pub fn spawn_input(tx: Sender<Event>) {
    thread::spawn(move || {
        loop {
            let event = match event::poll(TICK) {
                Ok(true) => match event::read() {
                    Ok(TermEvent::Key(key)) if key.kind != KeyEventKind::Release => Event::Key(key),
                    Ok(_) => continue,
                    Err(_) => break,
                },
                Ok(false) => Event::Tick,
                Err(_) => break,
            };
            if tx.send(event).is_err() {
                break;
            }
        }
    });
}
