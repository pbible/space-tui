//! the [`Model`] widget is a Braille time-series graph.
use ratatui::layout::Constraint::Ratio;
use ratatui::layout::{Constraint, Layout};
use ratatui::prelude::{Buffer, Color, Line, Modifier, Rect, Style, Widget};
use ratatui::style::Styled;
use ratatui::widgets::{Block, BlockExt};

const COL_MASKS_UP: [[u32; 4]; 2] = [
    [0x40, 0x04, 0x02, 0x01], // left: bottom -> top
    [0x40, 0x04, 0x02, 0x01], // right: bottom -> top
];

const COL_MASKS_DOWN: [[u32; 4]; 2] = [
    [0x01, 0x02, 0x04, 0x40], // left: top -> bottom (inverted)
    [0x08, 0x10, 0x20, 0x80], // right: top -> bottom (inverted)
];

#[derive(Clone, Debug, Default, PartialEq)]
struct Model<'a> {
    block: Option<Block<'a>>,
    height: usize,
    width: usize,
    masks: Vec<Vec<u32>>,
}

impl<'a> Model<'a> {
    fn new() -> Self {
        Self {
            block: None,
            height: 4,
            width: 4,
            masks: vec![
                vec![0x40, 0x04, 0x02, 0x01],
                vec![0x40, 0x04, 0x02, 0x01],
                vec![0x01, 0x02, 0x04, 0x40],
                vec![0x08, 0x10, 0x20, 0x80],
            ],
        }
    }
}

impl<'a> Model<'a> {
    /// Surrounds the `Graph` with a [`Block`].
    ///
    /// The graph is rendered in the inner portion of the block once space for borders and padding
    /// is reserved. Styles set on the block do **not** affect the bar itself.
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }
}

impl Widget for Model<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Widget::render(&self, area, buf);
    }
}

impl Widget for &Model<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // buf.set_style(area, self.style);
        // self.block.as_ref().render(area, buf);
        let inner = self.block.inner_if_some(area);
        self.render_model(inner, buf);
    }
}

impl Model<'_> {
    fn render_model(&self, area: Rect, buf: &mut Buffer) {
        for (y_off, row_masks) in self.masks.iter().enumerate() {
            for (x_off, &mask) in row_masks.iter().enumerate() {
                if mask != 0
                    && let Some(ch) = char::from_u32(0x2800 | mask)
                {
                    let mut s = [0u8; 4];
                    buf[(area.x + x_off as u16, area.y + y_off as u16)]
                        .set_symbol(ch.encode_utf8(&mut s))
                        .set_style(Style::default());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use ratatui::style::Color;

    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::prelude::Frame;

    use super::*;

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
        frame.render_widget(&state.model, area);
    }

    #[test]
    fn draw_model() {
        let model = Model::new();
        let mut app = app(model);
        let text = draw(&mut app, 10, 10);

        println!("{text}");
    }
}
