use macroquad::texture::Texture2D;

use crate::types::coords::TilemapCoord;
use crate::types::engine::Engine;
use crate::types::sprite::Sprite;
use crate::types::tilemap::Tilemap;

pub struct Scene {
    tilemap: Tilemap,
    sprites: Vec<Sprite>,
}

impl Scene {
    pub fn new() -> Scene {
        Scene {
            tilemap: Tilemap::new(),
            sprites: Vec::new(),
        }
    }

    pub fn get_tilemap(self: &mut Self) -> &mut Tilemap {
        &mut self.tilemap
    }

    pub fn new_sprite(self: &mut Self, engine: &Engine, coords: TilemapCoord, tid: u32) {
        self.sprites.push(Sprite::new(engine, tid, coords));
    }

    pub fn render(self: &Self) {}
}
