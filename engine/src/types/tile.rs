use macroquad::prelude::*;

#[derive(Debug, Clone)]
pub struct Tile {
    pub texture: &'static Texture2D,
    pub traversable: bool,
}
