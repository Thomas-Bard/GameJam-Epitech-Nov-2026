use crate::types::{coords::TilemapCoord, tile::Tile};
use macroquad::prelude::*;
use std::collections::HashMap;

pub struct Tilemap {
    pub tiles: HashMap<TilemapCoord, Tile>,
    width: usize,
    height: usize,
}

// args:
//  usize: x
//  usize: y
// return type:
//  usize: new texture_id
//  bool: should change texture?
pub type PopulateFn = fn(usize, usize, &HashMap<TilemapCoord, Tile>) -> (usize, bool);

impl Tilemap {
    pub fn new() -> Tilemap {
        Tilemap {
            tiles: HashMap::new(),
            width: 20,
            height: 20,
        }
    }

    pub fn custom_populate(&mut self, func: PopulateFn) {
        for x in 0..self.width {
            for y in 0..self.height {
                let res = func(x, y, &self.tiles);
                if res.1 {
                    self.tiles
                        .get_mut(&TilemapCoord { x, y })
                        .unwrap()
                        .texture_id = res.0;
                }
            }
        }
    }

    // default populizer percent of tile who will get their texture_id changed 
    pub fn populate_ratio(&mut self, texture_id: usize, mut percent: usize) {
        if percent > 100 {
            percent = 100; // tu joue a quoi pelo? //
        };
        let total = ((self.width as f32 * self.height as f32) * (percent as f32 / 100.0)) as usize;

        let mut added: usize = 0;

        while added < total {
            let x = rand::rand() as usize % self.width;
            let y = rand::rand() as usize % self.height;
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
