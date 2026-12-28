//! the [`Model`] shape for game objects.
use ratatui::style::Color;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Model<'a> {
    height: u8,
    width: u8,
    glyph: &'a [(u16, u16, u16, u16)],
    color: Color,
}

impl<'a> Model<'a> {
    pub fn new(height: u8, width: u8, glyph: &'a [(u16, u16, u16, u16)], color: Color) -> Model {
        Model {
            height,
            width,
            glyph,
            color,
        }
    }

    pub fn coords(&self, x_offset: f64, y_offset: f64) -> Vec<(f64, f64)> {
        self.glyph
            .iter()
            .map(|(cell_x, cell_y, col, row)| {
                let (x, y) = dot(*cell_x, *cell_y, *col, *row);
                (x + x_offset, y + y_offset)
            })
            .collect()
    }
}

fn dot(cell_x: u16, cell_y: u16, col: u16, row: u16) -> (f64, f64) {
    (
        f64::from(cell_x * 2 + col) + 0.5,
        f64::from(cell_y * 4 + row) + 0.5,
    )
}

#[cfg(test)]
mod tests {
    use ratatui::style::Color;

    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::prelude::*;
    use ratatui::widgets::canvas::Points;

    use super::*;

    use crate::backdrop::Backdrop;

    #[derive(Debug, Default)]
    struct App<'a> {
        model: Model<'a>,
    }

    fn app(model: Model) -> App {
        let app = App { model: model };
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
            ctx.draw(&Points {
                coords: &state.model.coords(0.0, 0.0),
                color: state.model.color,
            });
        });
        frame.render_widget(canvas, area);
    }

    #[test]
    fn draw_model() {
        let model = Model {
            height: 4,
            width: 4,
            glyph: &[
                (0, 0, 0, 0),
                (0, 0, 0, 1),
                (0, 0, 0, 2),
                (0, 0, 0, 3),
                (0, 0, 1, 0),
                (0, 0, 1, 1),
                (0, 0, 1, 2),
                (0, 0, 1, 3),
            ],
            color: Color::LightGreen,
        };
        let mut app = app(model);
        let text = draw(&mut app, 40, 10);

        println!("{text}");
    }
}
