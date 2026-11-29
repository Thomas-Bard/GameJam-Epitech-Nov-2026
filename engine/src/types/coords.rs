use std::ops::{Add, Div, Mul, Sub};

#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq)]

pub struct TilemapCoord {
    pub x: usize,
    pub y: usize,
}

impl TilemapCoord {
    pub fn from_tuple<T: Into<usize>>(slide: (T, T)) -> TilemapCoord {
        Self {
            x: slide.0.into(),
            y: slide.1.into(),
        }
    }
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

impl Mul<usize> for TilemapCoord {
    type Output = Self;
    fn mul(self, rhs: usize) -> Self::Output {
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

impl Div<usize> for TilemapCoord {
    type Output = Self;
    fn div(self, rhs: usize) -> Self::Output {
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
