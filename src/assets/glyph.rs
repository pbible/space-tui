//! A glyph describes how an entity is drawn on the screen.
use serde::Deserialize;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Glyph {
    width: u8,
    height: u8,
    animation_frames: Vec<Vec<(f64, f64)>>,
    current_frame: u8,
}

#[derive(Clone, Debug, Deserialize)]
struct GlyphTOML {
    width: u8,
    height: u8,
    data: Vec<Vec<Vec<u8>>>,
}

const EMBEDDED_MODEL: &str = include_str!("./models/invader_1.toml");

impl Glyph {
    pub fn new(width: u8, height: u8) -> Glyph {
        assert!(width > 0, "width must be > 0");
        assert!(height > 0, "height must be > 0");

        Glyph {
            width,
            height,
            animation_frames: vec![],
            current_frame: 0,
        }
    }

    pub fn load_from() -> Glyph {
        let dto = load_embedded_config().unwrap();

        let mut animation_frames: Vec<Vec<(f64, f64)>> = vec![];
        for frame_data in dto.data.iter() {
            let frame = frame_data
                .iter()
                .rev()
                .flatten()
                .enumerate()
                .filter(|(_, v)| **v > 0)
                .map(|(i, _)| {
                    let (x, y) = dot(
                        (i as u16 / 2) % dto.width as u16,
                        i as u16 / (dto.width * 8) as u16,
                        i as u16 % 2,
                        (i as u16 / (dto.width * 2) as u16) % 4,
                    );
                    (x, y)
                })
                .collect();
            animation_frames.push(frame);
        }

        Glyph {
            width: dto.width,
            height: dto.height,
            animation_frames: animation_frames,
            current_frame: 0,
        }
    }

    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn frame(mut self, data: Vec<Vec<u8>>) -> Self {
        assert!(!data.is_empty(), "data cannot be empty");
        let outer = data.iter().len();
        let h = outer as u8 / 4;
        assert_eq!(h, self.height, "height of data does not match glpyh");
        let total = data.iter().flatten().map(|v| v).count(); // 384
        let w = (total / outer / 2) as u8;
        assert_eq!(w, self.width, "width of data does not match glpyh");

        let frame = data
            .iter()
            .rev()
            .flatten()
            .enumerate()
            .filter(|(_, v)| **v > 0)
            .map(|(i, _)| {
                let (x, y) = dot(
                    (i as u16 / 2) % self.width as u16,
                    i as u16 / (self.width * 8) as u16,
                    i as u16 % 2,
                    (i as u16 / (self.width * 2) as u16) % 4,
                );
                (x, y)
            })
            .collect();

        self.animation_frames.push(frame);
        self
    }

    pub fn increment_frame(&mut self) {
        assert!(
            !self.animation_frames.is_empty(),
            "frames cannot be empty here"
        );
        let max_frames = self.animation_frames.iter().count() - 1;
        if self.current_frame == max_frames as u8 {
            self.current_frame = 0;
        } else {
            self.current_frame += 1;
        }
    }

    pub fn coords(&self, x_offset: u16, y_offset: u16) -> Vec<(f64, f64)> {
        assert!(
            !self.animation_frames.is_empty(),
            "frames cannot be empty here"
        );
        let Some(frame) = self.animation_frames.get(self.current_frame as usize) else {
            panic!("could not retrieve frame for glyph");
        };
        frame
            .iter()
            .map(|(x, y)| (x + x_offset as f64, y + y_offset as f64))
            .collect()
    }
}

fn load_embedded_config() -> Result<GlyphTOML, toml::de::Error> {
    toml::from_str(EMBEDDED_MODEL)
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
    fn load_from_returns_valid() {
        let glyph = Glyph::load_from();

        assert_eq!(2, glyph.width);
        assert_eq!(2, glyph.height);
        assert_eq!(2, glyph.animation_frames.iter().len());
    }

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

        let glpyh = Glyph::new(2, 2).frame(data);
        let coords = glpyh.coords(0, 0);

        assert_eq!(16, coords.len());
    }

    #[test]
    fn increment_frame_wraps_around() {
        let data_1: Vec<Vec<u8>> = vec![
            vec![1, 1, 0, 0],
            vec![0, 0, 0, 0],
            vec![0, 0, 0, 0],
            vec![0, 0, 0, 0],
        ];
        let data_2: Vec<Vec<u8>> = vec![
            vec![1, 1, 1, 1],
            vec![0, 0, 0, 0],
            vec![0, 0, 0, 0],
            vec![0, 0, 0, 0],
        ];
        let data_3: Vec<Vec<u8>> = vec![
            vec![1, 1, 1, 1],
            vec![1, 1, 0, 0],
            vec![0, 0, 0, 0],
            vec![0, 0, 0, 0],
        ];

        let mut glpyh = Glyph::new(2, 1).frame(data_1).frame(data_2).frame(data_3);

        assert_eq!(2, glpyh.coords(0, 0).len(), "data_1,1 failed");
        glpyh.increment_frame();
        assert_eq!(4, glpyh.coords(0, 0).len(), "data_2 failed");
        glpyh.increment_frame();
        assert_eq!(6, glpyh.coords(0, 0).len(), "data_3 failed");
        glpyh.increment_frame();
        assert_eq!(2, glpyh.coords(0, 0).len(), "data_1,2 failed");
        glpyh.increment_frame();
    }
}
