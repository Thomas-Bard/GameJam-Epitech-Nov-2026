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

    pub fn add_x(&mut self, value: usize) {
        if self.coord.x.checked_add(value).is_none() {
            return;
        }
        self.coord.x += value;
    }

    pub fn sub_x(&mut self, value: usize) {
        if value > self.coord.x {
            return;
        }
        self.coord.x -= value;
    }

    pub fn add_y(&mut self, value: usize) {
        if self.coord.y.checked_add(value).is_none() {
            return;
        }
        self.coord.y += value;
    }

    pub fn sub_y(&mut self, value: usize) {
        if value > self.coord.y {
            return;
        }
        self.coord.y -= value;
    }
}
