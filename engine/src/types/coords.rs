use std::ops::{Add, Div, Mul, Sub};

#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq)]

pub struct TilemapCoord {
    pub x: u8,
    pub y: u8,
}


impl Add for TilemapCoord {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: rhs.x + self.x,
            y: rhs.y + self.y,
        }
    }
}

impl Mul for TilemapCoord {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
        }
    }
}

impl Mul<u8> for TilemapCoord {
    type Output = Self;
    fn mul(self, rhs: u8) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl Div for TilemapCoord {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x / rhs.x,
            y: self.y / rhs.y,
        }
    }
}

impl Div<u8> for TilemapCoord {
    type Output = Self;
    fn div(self, rhs: u8) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl Sub for TilemapCoord {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}
