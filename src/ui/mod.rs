//! Rendering. Draws the current `App` state; it never talks to `sysinfo`.
//! (It takes `&mut App` only because ratatui's `TableState` is mutated while
//! rendering a table.)

use ratatui::prelude::*;
use ratatui::widgets::Paragraph;
//
use crate::app::App;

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

    frame.render_widget(
        Paragraph::new("Space-TUI (CTRL+Q to quit)").alignment(Alignment::Center),
        area,
    );
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::AtomicU64;

    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;

    fn app() -> App {
        let mut app = App::new(Arc::new(AtomicU64::new(1_000)));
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
    fn overview_shows_header_and_panels() {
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
