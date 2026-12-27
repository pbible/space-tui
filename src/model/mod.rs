//! the [`Model`] widget is a Braille time-series graph.
use ratatui::layout::Constraint::Ratio;
use ratatui::layout::{Constraint, Layout};
use ratatui::prelude::{Buffer, Color, Line, Modifier, Rect, Style, Widget};
use ratatui::style::Styled;
use ratatui::widgets::{Block, BlockExt};

use std::ops::{Index, IndexMut};

const QUAD_GLYPHS: [char; 16] = [
    ' ', // 0b0000
    '▘', // 0b0001 top-left
    '▝', // 0b0010 top-right
    '▀', // 0b0011 top half
    '▖', // 0b0100 bottom-left
    '▌', // 0b0101 left half
    '▞', // 0b0110 diag
    '▛', // 0b0111 missing bottom-right
    '▗', // 0b1000 bottom-right
    '▚', // 0b1001 diag
    '▐', // 0b1010 right half
    '▜', // 0b1011 missing bottom-left
    '▄', // 0b1100 bottom half
    '▙', // 0b1101 missing top-right
    '▟', // 0b1110 missing top-left
    '█', // 0b1111 full block
];

#[derive(Clone, Debug, PartialEq)]
struct Model<'a, const N: usize> {
    block: Option<Block<'a>>,
    height: u8,
    width: u8,
    glyphs: [[u8; N]; N],
}

impl<'a, const N: usize> Index<(u8, u8)> for Model<'a, N> {
    type Output = u8;

    fn index(&self, (row, col): (u8, u8)) -> &Self::Output {
        &self.glyphs[row as usize][col as usize]
    }
}

impl<'a, const N: usize> IndexMut<(u8, u8)> for Model<'a, N> {
    fn index_mut(&mut self, (row, col): (u8, u8)) -> &mut Self::Output {
        &mut self.glyphs[row as usize][col as usize]
    }
}

impl<'a, const N: usize> Default for Model<'a, N> {
    fn default() -> Self {
        Self {
            block: None,
            height: 0,
            width: 0,
            glyphs: [[0; N]; N],
        }
    }
}

impl<'a, const N: usize> Model<'a, N> {
    fn new(block: Option<Block<'a>>, height: u8, width: u8, glyphs: [[u8; N]; N]) -> Self {
        Self {
            block,
            height,
            width,
            glyphs,
        }
    }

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

impl<const N: usize> Widget for Model<'_, N> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Widget::render(&self, area, buf);
    }
}

impl<const N: usize> Widget for &Model<'_, N> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // buf.set_style(area, self.style);
        // self.block.as_ref().render(area, buf);
        let inner = self.block.inner_if_some(area);
        self.render_model(inner, buf);
    }
}

impl<const N: usize> Model<'_, N> {
    fn render_model(&self, area: Rect, buf: &mut Buffer) {
        for y_off in 0..self.height {
            for x_off in 0..self.width {
                let mut s = [0u8; 4];
                let ch = QUAD_GLYPHS[self.glyphs[y_off as usize][x_off as usize] as usize];
                buf[(area.x + x_off as u16, area.y + y_off as u16)]
                    .set_symbol(ch.encode_utf8(&mut s))
                    .set_style(Style::default());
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
        model: Model<'a, 4>,
    }

    fn app(model: Model<4>) -> App {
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
        let model = Model::new(
            None,
            4,
            4,
            [[0, 1, 2, 0], [0, 2, 1, 0], [1, 12, 12, 2], [0, 0, 0, 0]],
        );
        let mut app = app(model);
        let text = draw(&mut app, 40, 10);

        println!("{text}");
    }
}
