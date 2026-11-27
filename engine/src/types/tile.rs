use crate::types::coords::TilemapCoord;
use macroquad::prelude::*;

#[derive(Debug, Clone)]
pub struct Tile {
    texture: &'static Texture2D,
    coords: TilemapCoord,
    traversable: bool,
}
