//! A sprite stores game object information.

use crate::assets::glyph::Glyph;
use ratatui::prelude::Color;
use ratatui::widgets::canvas::{Painter, Shape};

pub trait Gamified: Shape {
    fn set_color(&mut self, color: Color);
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sprite<'a> {
    glyph: &'a Glyph<'a>,
    pos_x: u16,
    pos_y: u16,
    color: Option<Color>,
}

impl<'a> Sprite<'a> {
    pub fn new(glyph: &'a Glyph<'a>, pos_x: u16, pos_y: u16) -> Sprite<'a> {
        Sprite {
            glyph,
            pos_x,
            pos_y,
            color: None,
        }
    }

    pub fn coords(&self) -> Vec<(f64, f64)> {
        self.glyph.coords(self.pos_y, self.pos_x)
    }
}

impl<'a> Gamified for Sprite<'a> {
    fn set_color(&mut self, color: Color) {
        self.color = Some(color);
    }
}

impl Shape for Sprite<'_> {
    fn draw(&self, painter: &mut Painter) {
        for (x, y) in self.coords() {
            if let Some((x, y)) = painter.get_point(x, y) {
                let color = self.color.unwrap_or(self.glyph.color);
                painter.paint(x, y, color);
            }
        }
    }
}
