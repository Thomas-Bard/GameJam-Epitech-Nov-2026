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
    pub fn render(&self) {
        let scale = (screen_width() / 1280.0).min(screen_height() / 720.0).max(0.25);
        let tile_size = 24.0 * scale;
        for i in &self.tiles {
            let coord = i.0;
            let tile = i.1;

            draw_texture_ex(
                tile.texture,
                coord.x as f32 * tile_size,
                coord.y as f32 * tile_size,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(tile_size, tile_size)),
                    ..Default::default()
                },
            );
        }
    }
}
