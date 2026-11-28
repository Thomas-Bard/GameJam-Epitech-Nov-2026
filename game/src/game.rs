use std::collections::HashMap;

use engine::types::engine::Engine;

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
        self.load_textures();
        self.create_scenes();
    }
}
