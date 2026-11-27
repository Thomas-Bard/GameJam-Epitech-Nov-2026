use macroquad::texture::Texture2D;

use crate::types::{coords::TilemapCoord, engine::Engine};

pub struct Sprite {
    tex: Texture2D,
    coord: TilemapCoord,
}

impl Sprite {
    pub fn new(engine: &Engine, texture_id: u32, coords: TilemapCoord) -> Sprite {
        Sprite {
            tex: engine.textures[texture_id as usize].weak_clone(),
            coord: coords,
        }
    }
}
