use crate::types::{coords::TilemapCoord, tile::Tile};
use std::collections::HashMap;

pub struct Tilemap {
    pub tiles: HashMap<TilemapCoord, Tile>,
}
