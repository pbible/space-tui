//! Rendering. Draws the current `App` state; it never talks to `sysinfo`.
//! (It takes `&mut App` only because ratatui's `TableState` is mutated while
//! rendering a table.)

use ratatui::prelude::*;
use ratatui::widgets::{Block, Paragraph};
//
use crate::app::App;
use crate::utils::backdrop::Backdrop;
use crate::utils::dynshape::DynShape;

/// Smallest terminal layout permitted.
pub const MIN_WIDTH: u16 = 80;
pub const MIN_HEIGHT: u16 = 24;

pub fn render(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        let message = format!(
            "Terminal too small ({}x{}).\nProbe needs at least {MIN_WIDTH}x{MIN_HEIGHT}.",
            area.width, area.height
        );
        frame.render_widget(Paragraph::new(message).alignment(Alignment::Center), area);
        return;
    }

    render_canvas(frame, app);
}

fn render_canvas(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    let block = Block::bordered().title(format!("Space-TUI (CTRL+Q to quit)[{}]", app.ticks));
    let backdrop = Backdrop::new(area);
    let canvas = backdrop
        .canvas(|ctx| {
            for sprite in app.sprites.iter() {
                ctx.draw(&DynShape(sprite.as_ref()));
            }
        })
        .block(block);
    frame.render_widget(canvas, area);
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::AtomicU64;

    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::widgets::canvas::Shape;

    use super::*;
    use crate::assets::glyph::Glyph;
    use crate::assets::sprite::{Gamified, Sprite};

    fn app() -> App {
        let interval_ms = Arc::new(AtomicU64::new(1_000));
        let glyph: &'static Glyph = Box::leak(Box::new(Glyph::new(
            4,
            8,
            vec![
                vec![1, 0, 0, 1],
                vec![0, 1, 1, 0],
                vec![0, 1, 1, 0],
                vec![1, 0, 0, 1],
                vec![1, 0, 0, 1],
                vec![0, 1, 1, 0],
                vec![0, 1, 1, 0],
                vec![1, 0, 0, 1],
            ],
        )));
        let sprites: Vec<Box<dyn Gamified + '_>> = vec![
            Box::new(Sprite::new(glyph.clone(), 0, 0, Color::LightGreen)),
            Box::new(Sprite::new(glyph.clone(), 4, 2, Color::LightGreen)),
            Box::new(Sprite::new(glyph.clone(), 8, 4, Color::LightGreen)),
        ];
        let app = App::new(interval_ms, sprites);
        //app.handle_event(Event::Key('q'));
        app
    }

    // Render 'app' on a 'width' x 'height' terminal and return all text.
    fn draw(app: &mut App, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|f| render(f, app)).unwrap();
        let buffer = terminal.backend().buffer();
        buffer
            .content()
            .chunks(usize::from(width))
            .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn overview_shows_header() {
        let mut app = app();
        let text = draw(&mut app, 100, 30);
        for expected in ["Space-TUI"] {
            assert!(text.contains(expected), "missing {expected:?} in:\n{text}");
        }
    }

    #[test]
    fn small_terminal_shows_message_instead_of_panicking() {
        let mut app = app();
        let text = draw(&mut app, 40, 10);
        assert!(text.contains("Terminal too small"), "{text}");
    }
}
