//! A sprite stores and maintains all attributes of an entity.

use crate::assets::glyph::Glyph;
use ratatui::prelude::Color;
use ratatui::widgets::canvas::{Painter, Shape};

pub trait Gamified: Shape {
    fn set_color(&mut self, color: Color);
    fn get_position(&mut self) -> (u16, u16);
    fn move_relative(&mut self, x: u16, y: u16);
    fn increment_frame(&mut self);
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sprite<'a> {
    glyph: &'a Glyph,
    pos_x: u16,
    pos_y: u16,
    color: Color,
    frame: u8,
}

impl<'a> Sprite<'a> {
    pub fn new(glyph: &'a Glyph, pos_x: u16, pos_y: u16, color: Color) -> Sprite<'a> {
        Sprite {
            glyph,
            pos_x,
            pos_y,
            color: color,
            frame: 0,
        }
    }

    pub fn coords(&self) -> Vec<(f64, f64)> {
        self.glyph.coords(self.frame, self.pos_y, self.pos_x)
    }
}

impl<'a> Gamified for Sprite<'a> {
    fn set_color(&mut self, color: Color) {
        self.color = color;
    }

    fn get_position(&mut self) -> (u16, u16) {
        (self.pos_x, self.pos_y)
    }

    fn move_relative(&mut self, x: u16, y: u16) {
        self.pos_x = x;
        self.pos_y = y;
    }

    fn increment_frame(&mut self) {
        let glyph_frames = self.glyph.get_frames();
        if glyph_frames == 1 {
            return;
        }
        let max_frame = glyph_frames - 1;
        if self.frame == max_frame {
            self.frame = 0;
        } else {
            self.frame += 1;
        }
    }
}

impl<'a> Shape for Sprite<'a> {
    fn draw(&self, painter: &mut Painter) {
        for (x, y) in self.coords() {
            if let Some((x, y)) = painter.get_point(x, y) {
                painter.paint(x, y, self.color);
            }
        }
    }
}
