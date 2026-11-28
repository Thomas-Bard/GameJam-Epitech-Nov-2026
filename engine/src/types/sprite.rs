use macroquad::prelude::*;
use macroquad::texture::Texture2D;

use crate::types::{coords::TilemapCoord, engine::Engine};

pub struct Sprite {
    pub(crate) tex: usize,
    pub(crate) coord: TilemapCoord,
}

impl Sprite {
    pub fn new(texture_id: usize, coords: TilemapCoord) -> Sprite {
        Sprite {
            tex: texture_id,
            coord: coords,
        }
    }
}
