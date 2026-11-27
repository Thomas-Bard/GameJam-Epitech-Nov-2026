use macroquad::texture::Texture2D;
use std::boxed::Box;
use std::collections::VecDeque;

use crate::types::scene;

pub struct Engine {
    scenes: VecDeque<Box<scene::Scene>>,
    pub textures: Vec<Texture2D>,
}

impl Engine {
    pub fn new() -> Self {
        return Self {
            scenes: VecDeque::new(),
            textures: Vec::new(),
        };
    }
}
