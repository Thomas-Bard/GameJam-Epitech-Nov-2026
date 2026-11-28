use crate::types::coords::TilemapCoord;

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
