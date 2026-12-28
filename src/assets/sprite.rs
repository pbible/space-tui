//! A sprite stores game object information.

use crate::assets::glyph::Glyph;
use ratatui::widgets::canvas::{Painter, Shape};

#[derive(Clone, Debug, PartialEq)]
pub struct Sprite<'a> {
    glyph: &'a Glyph<'a>,
    pos_x: u16,
    pos_y: u16,
}

impl<'a> Sprite<'a> {
    pub fn new(glyph: &'a Glyph<'a>, pos_x: u16, pos_y: u16) -> Sprite<'a> {
        Sprite {
            glyph,
            pos_x,
            pos_y,
        }
    }

    pub fn coords(&self) -> Vec<(f64, f64)> {
        self.glyph.coords(self.pos_y, self.pos_x)
    }
}

impl Shape for Sprite<'_> {
    fn draw(&self, painter: &mut Painter) {
        for (x, y) in self.coords() {
            if let Some((x, y)) = painter.get_point(x, y) {
                painter.paint(x, y, self.glyph.color);
            }
        }
    }
}
