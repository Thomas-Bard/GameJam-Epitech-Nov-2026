use crate::types::tile::Tile;

pub struct Tilemap<const SIZE: usize> {
    pub tiles: [Tile; SIZE],
}
