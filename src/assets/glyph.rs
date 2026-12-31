//! A glyph describes how an entity is drawn on the screen.
use color_eyre::Result;
use serde::Deserialize;
use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::str::FromStr;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Glyph {
    width: u8,
    height: u8,
    frames: Vec<Vec<(f64, f64)>>,
}

#[derive(Clone, Debug, Deserialize)]
struct GlyphDTO {
    width: u8,
    height: u8,
    data: Vec<Vec<Vec<u8>>>,
}

impl Glyph {
    pub fn new(width: u8, height: u8, data: &Vec<Vec<Vec<u8>>>) -> Result<Glyph> {
        assert!(width > 0, "width must be > 0");
        assert!(height > 0, "height must be > 0");

        let mut animation_frames: Vec<Vec<(f64, f64)>> = vec![];
        for frame_data in data.iter() {
            let frame = frame_data
                .iter()
                .rev()
                .flatten()
                .enumerate()
                .filter(|(_, v)| **v > 0)
                .map(|(i, _)| {
                    let (x, y) = dot(
                        (i as u16 / 2) % width as u16,
                        i as u16 / (width * 8) as u16,
                        i as u16 % 2,
                        (i as u16 / (width * 2) as u16) % 4,
                    );
                    (x, y)
                })
                .collect();
            animation_frames.push(frame);
        }

        Ok(Glyph {
            width,
            height,
            frames: animation_frames,
        })
    }

    ///home/pbible/Projects/space-tui/target/debug/build/.config/
    pub fn load_from(model_name: &str) -> Result<Glyph> {
        let filename = format!(
            "/home/pbible/Projects/space-tui/target/debug/build/.config/{}.toml",
            model_name
        );
        // println!("model_name: {:?}", model_name);
        // let path = model_path(format!("{}.toml", model_name).as_str())?;
        // println!("path: {:?}", path);
        // assert!(fs::exists(path.clone())?);

        let path = PathBuf::from_str(filename.as_str())?;
        //println!("path: {:?}", path);

        let contents = fs::read_to_string(&path)?;
        let dto: GlyphDTO = toml::from_str(&contents)?;

        Glyph::new(dto.width, dto.height, &dto.data)
    }

    pub fn get_frames(&self) -> u8 {
        if self.frames.is_empty() {
            return 0;
        }
        self.frames.iter().count() as u8
    }

    pub fn coords(&self, frame: u8, x_offset: u16, y_offset: u16) -> Vec<(f64, f64)> {
        assert!(!self.frames.is_empty(), "frames cannot be empty here");
        let Some(frame) = self.frames.get(frame as usize) else {
            panic!("could not retrieve frame for glyph");
        };
        frame
            .iter()
            .map(|(x, y)| (x + x_offset as f64, y + y_offset as f64))
            .collect()
    }
}

/// Resolves `<exe_dir>/models/<filename>`.
fn model_path(filename: &str) -> io::Result<PathBuf> {
    let exe = env::current_exe()?;
    let exe_dir = exe
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "executable has no parent dir"))?;
    let path = exe_dir.join("models").join(filename);
    Ok(path)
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
    fn load_from_returns_valid() -> Result<()> {
        let filename = "invader_1.toml";
        println!("filename: {:?}", filename);
        let path = model_path(filename)?;
        println!("path: {:?}", path);

        let _ = Glyph::load_from("invader_1");
        Ok(())
    }

    #[test]
    fn coords_returns_correct_count() -> Result<()> {
        let data: Vec<Vec<Vec<u8>>> = vec![vec![
            vec![1, 0, 0, 1],
            vec![1, 0, 0, 1],
            vec![1, 0, 0, 1],
            vec![1, 0, 0, 1],
            vec![1, 0, 0, 1],
            vec![1, 0, 0, 1],
            vec![1, 0, 0, 1],
            vec![1, 0, 0, 1],
        ]];
        dbg!(data.clone());

        let glpyh = Glyph::new(2, 2, &data)?;
        let coords = glpyh.coords(0, 0, 0);

        assert_eq!(16, coords.len());

        Ok(())
    }

    #[test]
    fn set_frame_sets_the_frame() -> Result<()> {
        let data: Vec<Vec<Vec<u8>>> = vec![
            vec![
                vec![1, 1, 0, 0],
                vec![0, 0, 0, 0],
                vec![0, 0, 0, 0],
                vec![0, 0, 0, 0],
            ],
            vec![
                vec![1, 1, 1, 1],
                vec![0, 0, 0, 0],
                vec![0, 0, 0, 0],
                vec![0, 0, 0, 0],
            ],
            vec![
                vec![1, 1, 1, 1],
                vec![1, 1, 0, 0],
                vec![0, 0, 0, 0],
                vec![0, 0, 0, 0],
            ],
        ];

        let glpyh = Glyph::new(2, 1, &data)?;

        assert_eq!(2, glpyh.coords(0, 0, 0).len(), "data,1 failed");
        assert_eq!(4, glpyh.coords(1, 0, 0).len(), "data,2 failed");
        assert_eq!(6, glpyh.coords(2, 0, 0).len(), "data,3 failed");

        Ok(())
    }
}
