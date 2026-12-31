//! Game state and the 'update' half of the event loop.

use color_eyre::{Report, Result};

use serde::Deserialize;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::str::FromStr;

use crate::assets::glyph::Glyph;
use crate::assets::sprite::Gamified;
use crate::assets::sprite::Sprite;
use crate::event::Event;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::prelude::Color;

pub struct Game {
    pub should_quit: bool,
    pub glyphs: HashMap<&'static str, &'static Glyph>,
    pub sprites: Vec<Box<dyn Gamified>>,
    pub ticks: u64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct GameDTO {
    glyphs: Vec<String>,
    sprites: Vec<Vec<(String, u16, u16)>>,
}

impl Game {
    pub fn new() -> Result<Game> {
        let filename = "/home/pbible/Projects/space-tui/target/debug/build/.config/game.toml";
        // println!("model_name: {:?}", model_name);
        // let path = model_path(format!("{}.toml", model_name).as_str())?;
        // println!("path: {:?}", path);
        // assert!(fs::exists(path.clone())?);

        let path = PathBuf::from_str(filename)?;
        //println!("path: {:?}", path);

        let contents = fs::read_to_string(&path)?;
        let dto: GameDTO = toml::from_str(&contents)?;

        let glyphs = load_glyphs(dto.glyphs)?;
        let sprites = load_sprites(&glyphs, dto.sprites)?;

        Ok(Self {
            should_quit: false,
            glyphs,
            sprites,
            ticks: 0,
        })
    }

    pub fn handle_event(&mut self, event: Event) {
        match event {
            Event::Key(key) => self.on_key(key),
            Event::Tick => self.on_tick(),
        }
    }

    // ---- keys ---------------------------------------------------------

    fn on_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('q') {
            self.should_quit = true;
            return;
        }
    }

    fn on_tick(&mut self) {
        self.ticks += 1;

        for sprite in self.sprites.iter_mut() {
            let color = if self.ticks % 2 == 0 {
                Color::Green
            } else {
                Color::Red
            };
            sprite.set_color(color);

            sprite.increment_frame();

            let (x, y) = sprite.get_position();
            sprite.move_relative(x + 1, y);
        }
    }
}

fn load_sprites<'a>(
    hashmap: &HashMap<&'static str, &'static Glyph>,
    data: Vec<Vec<(String, u16, u16)>>,
) -> Result<Vec<Box<dyn Gamified>>> {
    let sprites: Result<Vec<Box<dyn Gamified + '_>>, _> = data
        .iter()
        .flatten()
        .map(|(g, x, y)| load_sprite(&hashmap, g, *x, *y, Color::Gray))
        .collect();
    let sprites = sprites?;
    Ok(sprites)
}

fn load_sprite<'a>(
    hashmap: &HashMap<&'static str, &'static Glyph>,
    model_name: &str,
    pos_x: u16,
    pos_y: u16,
    color: Color,
) -> Result<Box<dyn Gamified>> {
    Ok(Box::new(Sprite::new(
        hashmap.get(model_name).unwrap(),
        pos_x,
        pos_y,
        color,
    )))
}

fn load_glyphs<'a>(data: Vec<String>) -> Result<HashMap<&'a str, &'a Glyph>> {
    let mut hashmap: HashMap<&'static str, &'static Glyph> = HashMap::new();
    hashmap.insert("invader_1", load_glyph("invader_1")?);
    hashmap.insert("invader_2", load_glyph("invader_2")?);
    hashmap.insert("invader_3", load_glyph("invader_3")?);
    hashmap.insert("saucer", load_glyph("saucer")?);
    hashmap.insert("shield", load_glyph("shield")?);
    hashmap.insert("player", load_glyph("player")?);
    Ok(hashmap)

    // let hashmap = data
    //     .iter()
    //     .map(|g| {
    //         let glyph = load_glyph(g);
    //         (g.as_str(), glyph.unwrap())
    //     })
    //     .collect();
    // Ok(hashmap)
}

fn load_glyph(model_name: &str) -> Result<&'static Glyph> {
    let glyph: &'static Glyph = Box::leak(Box::new(Glyph::load_from(model_name)?));
    Ok(glyph)
}

#[cfg(test)]
mod tests {
    use super::*;
}
