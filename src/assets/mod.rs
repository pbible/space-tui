//! The Assets module containing game objects.

pub mod glyph;
pub mod sprite;

#[cfg(test)]
mod tests {
    use ratatui::style::Color;

    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::prelude::*;

    use crate::assets::glyph::Glyph;
    use crate::assets::sprite::Sprite;
    use crate::utils::backdrop::Backdrop;

    #[derive(Debug, Default)]
    struct App<'a> {
        sprites: Vec<Sprite<'a>>,
    }

    fn app(sprites: Vec<Sprite<'_>>) -> App<'_> {
        let app = App { sprites: sprites };
        app
    }

    fn draw(app: &App, width: u16, height: u16) -> String {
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

    fn render(frame: &mut Frame, state: &App) {
        let area = frame.area();
        let backdrop = Backdrop::new(area);
        let canvas = backdrop.canvas(|ctx| {
            for sprite in state.sprites.iter() {
                ctx.draw(sprite);
            }
        });
        frame.render_widget(canvas, area);
    }

    //     #[test]
    //     fn draw_sprites_and_print() {
    //         let glyph = Glyph::new(
    //             4,
    //             4,
    //             &[
    //                 (0, 0, 0, 0),
    //                 (0, 0, 0, 1),
    //                 (0, 0, 0, 2),
    //                 (0, 0, 0, 3),
    //                 (0, 0, 1, 0),
    //                 (0, 0, 1, 1),
    //                 (0, 0, 1, 2),
    //                 (0, 0, 1, 3),
    //             ],
    //         );
    //         let sprites = vec![
    //             Sprite::new(&glyph, 0, 0, Color::LightGreen),
    //             Sprite::new(&glyph, 4, 2, Color::LightGreen),
    //             Sprite::new(&glyph, 8, 4, Color::LightGreen),
    //         ];
    //         let mut app = app(sprites);
    //         let text = draw(&mut app, 40, 10);
    //
    //         println!("{text}");
    //     }
}
