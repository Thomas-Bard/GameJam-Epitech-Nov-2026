use crate::types::{coords::TilemapCoord, tile::Tile};
use macroquad::prelude::*;
use std::collections::HashMap;

pub struct Tilemap {
    pub tiles: HashMap<TilemapCoord, Tile>,
    width: u8,
    height: u8,
}

impl Tilemap {
    pub fn new() -> Tilemap {
        Tilemap {
            tiles: HashMap::new(),
            width: 20,
            height: 20,
        }
    }

    pub fn populate_ratio(&mut self, texture_id: usize, mut percent: usize) {
        if percent > 100 {
            percent = 100; // tu joue a quoi pelo? //
        };
        let total = ((self.width as f32 * self.height as f32) * (percent as f32 / 100.0)) as usize;

        let mut added: usize = 0;

        while added < total {
            let x = rand::rand() as u8 % self.width;
            let y = rand::rand() as u8 % self.height;
            if self.tiles.get(&TilemapCoord { x, y }).unwrap().texture_id == texture_id {
                continue; // j'y ai penser avou je suis un geni
            }
            if added >= total {
                return;
            }
            if (rand::rand() % 100) as u8 > 90 {
                added += 1;
                self.tiles
                    .get_mut(&TilemapCoord { x, y })
                    .unwrap()
                    .texture_id = texture_id;
            }
        }
    }

    pub fn set_base_texture(&mut self, texture_id: usize) {
        for x in 0..self.width {
            // TODO: set tilemap_size
            for y in 0..self.height {
                self.tiles.insert(
                    TilemapCoord { x, y },
                    Tile {
                        texture_id,
                        traversable: true,
                    },
                );
            }
        }
    }
}

impl Default for Tilemap {
    fn default() -> Tilemap {
        Tilemap::new()
    }
}
