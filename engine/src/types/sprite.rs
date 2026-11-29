use crate::types::coords::TilemapCoord;

#[derive(PartialEq)]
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

    pub fn collide_with(&self, other: &Sprite) -> bool {
        self.tex != other.tex && self.coord == other.coord
    }

    pub fn collide_with_sprite(&self, other: &Sprite, texture_id: usize) -> bool {
        other.tex == texture_id && self.collide_with(other)
    }

    pub fn collide_with_sprite_custom(
        &self,
        other: &Sprite,
        texture_id: usize,
        margin: usize,
    ) -> bool {
        other.tex == texture_id
            && self.coord.x.abs_diff(other.coord.x) <= margin
            && self.coord.y.abs_diff(other.coord.y) <= margin
    }

    pub fn coord(&self) -> TilemapCoord {
        self.coord
    }

    pub fn texture_id(&self) -> usize {
        self.tex
    }
}
