use macroquad::prelude::*;

#[derive(Debug, Clone)]
pub struct Tile {
    texture: &'static Texture2D,
    traversable: bool,
}
