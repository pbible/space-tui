//! Application state and the 'update' half of the event loop.

use std::collections::HashMap;

use color_eyre::Result;

use crate::assets::glyph::Glyph;
use crate::assets::sprite::Gamified;
use crate::assets::sprite::Sprite;
use crate::event::Event;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::prelude::Color;

pub struct App {
    pub should_quit: bool,
    pub sprites: Vec<Box<dyn Gamified>>,
    pub ticks: u64,
}

impl App {
    pub fn new() -> Result<Self> {
        Ok(Self {
            should_quit: false,
            sprites: generate_sprites()?,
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
            sprite.move_relative(x + 1, y + 1);
        }
    }
}

fn generate_sprites() -> Result<Vec<Box<dyn Gamified>>> {
    let hashmap = load_glyphs()?;
    let sprites: Vec<Box<dyn Gamified + '_>> = vec![
        generate_sprite(&hashmap, "invader_1", 0, 0, Color::Cyan)?,
        generate_sprite(&hashmap, "invader_2", 0, 20, Color::Cyan)?,
        generate_sprite(&hashmap, "invader_3", 0, 40, Color::Cyan)?,
        generate_sprite(&hashmap, "saucer", 0, 60, Color::Cyan)?,
        generate_sprite(&hashmap, "shield", 0, 80, Color::Cyan)?,
        generate_sprite(&hashmap, "player", 0, 100, Color::Cyan)?,
    ];
    Ok(sprites)
}

fn generate_sprite<'a>(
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

fn load_glyphs() -> Result<HashMap<&'static str, &'static Glyph>> {
    let mut hashmap: HashMap<&'static str, &'static Glyph> = HashMap::new();
    hashmap.insert("invader_1", load_glyph("invader_1")?);
    hashmap.insert("invader_2", load_glyph("invader_2")?);
    hashmap.insert("invader_3", load_glyph("invader_3")?);
    hashmap.insert("saucer", load_glyph("saucer")?);
    hashmap.insert("shield", load_glyph("shield")?);
    hashmap.insert("player", load_glyph("player")?);
    Ok(hashmap)
}

fn load_glyph(model_name: &str) -> Result<&'static Glyph> {
    let glyph: &'static Glyph = Box::leak(Box::new(Glyph::load_from(model_name)?));
    Ok(glyph)
}

#[cfg(test)]
mod tests {
    use super::*;
}
