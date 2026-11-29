use std::collections::HashMap;

use engine::types::engine::Engine;
use macroquad::prelude::*;

pub struct Game {
    pub(crate) engine: Engine,
    pub(crate) scenes: HashMap<String, usize>,
    pub(crate) textures: HashMap<String, usize>,
}

impl Game {
    pub fn new() -> Game {
        Self {
            engine: Engine::new(),
            scenes: HashMap::new(),
            textures: HashMap::new(),
        }
    }

    pub fn init(&mut self) {
        self.engine.set_tick_limit(4.0);
        self.load_textures();
        self.create_scenes();
    }

    pub async fn gloop(&mut self) {
        while self.engine.engine_loop().await {
            next_frame().await;
        }
    }
}
