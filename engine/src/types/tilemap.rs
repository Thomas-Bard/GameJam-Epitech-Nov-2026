use crate::types::{coords::TilemapCoord, tile::Tile};
use macroquad::prelude::*;
use std::collections::HashMap;

pub struct Tilemap {
    pub tiles: HashMap<TilemapCoord, Tile>,
}

impl Tilemap {
    pub fn new() -> Tilemap {
        Tilemap {
            tiles: HashMap::new(),
        }
    }
    pub fn render(self: &Self) {
        for i in &self.tiles {
            let coord = i.0;
            let tile = i.1;
            draw_texture(tile.texture, coord.x, coord.y, color);
        }
    }
}
