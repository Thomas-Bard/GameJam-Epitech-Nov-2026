use macroquad::prelude::*;
use macroquad::texture::FilterMode::Nearest;
use macroquad::texture::{Image, Texture2D};
use std::boxed::Box;
use std::path::Path;
use std::time::UNIX_EPOCH;

use crate::types::{TextureSize::TextureSize, errors::engine::Engine_errors, scene::Scene};

pub struct Engine {
    scenes: Vec<Scene>,
    enabled_scene: isize,
    pub textures: Vec<(Texture2D, TextureSize)>,
}

impl Engine {
    pub fn new() -> Self {
        rand::srand(
            std::time::SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("")
                .as_secs(),
        );

        Self {
            scenes: Vec::new(),
            enabled_scene: -1,
            textures: Vec::new(),
        }
    }

    pub fn new_scene(&mut self) -> usize {
        self.scenes.push(Scene::new());
        self.scenes.len() - 1
    }

    pub fn get_textures(&self) -> Vec<(Texture2D, TextureSize)> {
        self.textures.clone()
    }

    pub fn get_scene(&mut self, id: usize) -> Result<&mut Scene, Engine_errors> {
        if id > self.scenes.len() - 1 {
            return Err(Engine_errors::scene_doesnt_exist);
        }
        Ok(self.scenes.get_mut(id).unwrap())
    }

    pub fn set_scene(&mut self, id: isize) {
        self.enabled_scene = id;
    }

    pub fn pop_scene(&mut self) {
        self.scenes.pop();
    }

    pub fn load_texture(&mut self, path: &Path, texture_size: TextureSize) -> usize {
        let bytes = std::fs::read(path).expect("Failed to read texture file");
        let img = Image::from_file_with_format(&bytes, Some(ImageFormat::Png)).unwrap();
        self.textures
            .push((Texture2D::from_image(&img), texture_size.clone()));
        self.textures[self.textures.len() - 1].0.set_filter(Nearest);
        self.textures.len() - 1
    }

    pub async fn engine_loop(&mut self) -> bool {
        clear_background(WHITE);

        if self.enabled_scene < 0 {
            return true;
        };

        let mut a = self.scenes.get_mut(self.enabled_scene as usize).unwrap();
        a.update();

        if let Some(scene) = self.scenes.get(self.enabled_scene as usize) {
            self.render_scene(scene);
        }
        true
    }

    pub fn get_input_keys(&mut self) -> Vec<KeyCode> {
        let mut keys: Vec<KeyCode> = Vec::new();
        for k in get_keys_pressed() {
            keys.push(k);
        }
        keys
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}
