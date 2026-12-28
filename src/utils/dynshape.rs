use ratatui::widgets::canvas::{Painter, Shape};

pub struct DynShape<'a>(pub &'a dyn Shape);

impl Shape for DynShape<'_> {
    fn draw(&self, painter: &mut Painter) {
        self.0.draw(painter);
    }
}
