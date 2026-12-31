//! Space-TUI: a space game built with Ratatui.

pub mod assets;
pub mod config;
pub mod event;
pub mod game;
pub mod ui;
pub mod utils;

use std::sync::mpsc;

use color_eyre::Result;
use ratatui::DefaultTerminal;

use crate::game::Game;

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
    let input_tx = event_tx.clone();

    event::spawn_input(input_tx);

    let mut game = Game::new()?;

    while !game.should_quit {
        terminal.draw(|frame| ui::render(frame, &mut game))?;

        // Block for one event, then drain whatever else is queue so a burst
        // or input costs one redraw, not one per event.
        let Ok(first) = event_rx.recv() else {
            break;
        };
        game.handle_event(first);
        while let Ok(next) = event_rx.try_recv() {
            game.handle_event(next);
        }
    }
    Ok(())
}
