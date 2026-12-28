//! Game Backdrop
use ratatui::{
    layout::Rect,
    symbols::Marker,
    widgets::canvas::{Canvas, Context},
};

#[derive(Clone, Debug, PartialEq)]
pub struct Backdrop {
    pub area: Rect,
}

impl Backdrop {
    pub fn new(area: Rect) -> Backdrop {
        Backdrop { area }
    }

    pub fn canvas<'a, F>(&self, f: F) -> Canvas<'a, F>
    where
        F: Fn(&mut Context<'_>),
    {
        let sub_w = f64::from(self.area.width) * 2.0;
        let sub_h = f64::from(self.area.height) * 4.0;

        Canvas::default()
            .x_bounds([0.0, sub_w])
            .y_bounds([0.0, sub_h])
            .marker(Marker::Braille)
            .paint(f)
    }
}
