//! A glyph stores that layout information.

use ratatui::style::Color;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Glyph<'a> {
    height: u8,
    width: u8,
    data: &'a [(u16, u16, u16, u16)],
    pub color: Color,
}

impl<'a> Glyph<'a> {
    pub fn new(height: u8, width: u8, data: &'a [(u16, u16, u16, u16)], color: Color) -> Glyph {
        Glyph {
            height,
            width,
            data,
            color,
        }
    }

    pub fn coords(&self, x_offset: u16, y_offset: u16) -> Vec<(f64, f64)> {
        self.data
            .iter()
            .map(|(cell_x, cell_y, col, row)| {
                let (x, y) = dot(*cell_x, *cell_y, *col, *row);
                (x + x_offset as f64, y + y_offset as f64)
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
