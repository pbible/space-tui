//! Space-TUI: a space game built with Ratatui.

pub mod app;
pub mod assets;
pub mod config;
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
