//! A glyph describes how an entity is drawn on the screen.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Glyph {
    width: u8,
    height: u8,
    data: Vec<Vec<u8>>,
}

impl<'a> IntoIterator for &'a Glyph {
    type Item = &'a Vec<u8>;
    type IntoIter = std::slice::Iter<'a, Vec<u8>>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.iter()
    }
}

impl Glyph {
    pub fn new(width: u8, height: u8, data: Vec<Vec<u8>>) -> Glyph {
        Glyph {
            width,
            height,
            data,
        }
    }

    pub fn coords(&self, x_offset: u16, y_offset: u16) -> Vec<(f64, f64)> {
        self.data
            .iter()
            .flatten()
            .enumerate()
            .filter(|(_, v)| **v > 0)
            .map(|(i, _)| {
                let (x, y) = dot(
                    (i as u16 / 2) % self.width as u16,
                    i as u16 / (self.width * (self.height * 8)) as u16,
                    i as u16 % 2,
                    (i as u16 / (self.width * 2) as u16) % 8,
                );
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coords_returns_correct_count() {
        let data: Vec<Vec<u8>> = vec![
            vec![1, 0, 0, 1],
            vec![1, 0, 0, 1],
            vec![1, 0, 0, 1],
            vec![1, 0, 0, 1],
            vec![1, 0, 0, 1],
            vec![1, 0, 0, 1],
            vec![1, 0, 0, 1],
            vec![1, 0, 0, 1],
        ];
        dbg!(data.clone());

        let glpyh = Glyph::new(2, 1, data);
        let coords = glpyh.coords(0, 0);

        assert_eq!(16, coords.len());

        dbg!(coords);
    }
}
