//! Space-TUI: a space game built with Ratatui.

pub mod app;
pub mod assets;
pub mod event;
pub mod ui;
pub mod utils;

use std::sync::atomic::AtomicU64;
use std::sync::{Arc, mpsc};

use color_eyre::Result;
use ratatui::DefaultTerminal;

use crate::app::App;
use crate::assets::sprite::Gamified;

fn main() -> Result<()> {
    color_eyre::install()?;

    // 'init' switch to the alternate screen and installs a panic hook that
    // restores the terminal first, so a crash never leaves it garbled.
    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal) -> Result<()> {
    let (event_tx, event_rx) = mpsc::channel();
    let interval_ms = Arc::new(AtomicU64::new(1_000));
    let input_tx = event_tx.clone();

    event::spawn_input(input_tx);

    use crate::assets::glyph::Glyph;
    use crate::assets::sprite::Sprite;
    use ratatui::prelude::Color;
    let glyph: &'static Glyph = Box::leak(Box::new(Glyph::new(
        8,
        3,
        vec![
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
        ],
    )));
    let sprites: Vec<Box<dyn Gamified + '_>> = vec![
        Box::new(Sprite::new(glyph.clone(), 0, 0, Color::LightGreen)),
        Box::new(Sprite::new(glyph.clone(), 20, 20, Color::LightGreen)),
        Box::new(Sprite::new(glyph.clone(), 40, 40, Color::LightGreen)),
    ];

    let mut app = App::new(interval_ms, sprites);

    while !app.should_quit {
        terminal.draw(|frame| ui::render(frame, &mut app))?;

        // Block for one event, then drain whatever else is queue so a burst
        // or input costs one redraw, not one per event.
        let Ok(first) = event_rx.recv() else {
            break;
        };
        app.handle_event(first);
        while let Ok(next) = event_rx.try_recv() {
            app.handle_event(next);
        }
    }
    Ok(())
}
