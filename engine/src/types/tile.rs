use macroquad::prelude::*;

#[derive(Debug, Clone)]
pub struct Tile {
    pub texture_id: usize,
    pub traversable: bool,
}
