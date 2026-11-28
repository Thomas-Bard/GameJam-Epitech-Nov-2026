use std::boxed::Box;
use std::path::Path;
use macroquad::texture::{Image, Texture2D};
use macroquad::prelude::*;

use crate::types::{errors::engine::Engine_errors, scene::Scene};

pub struct Engine {
    scenes: Vec<Scene>,
    enabled_scene: isize,
    pub textures: Vec<Texture2D>,
}

impl Engine {
    pub fn new() -> Self {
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

    pub fn get_scene(&mut self, id: usize) -> Result<&mut Scene, Engine_errors> {
        if id > self.scenes.len() - 1 {
            return Err(Engine_errors::scene_doesnt_exist);
        }
        Ok(self.scenes.get_mut(id).unwrap())
    }

    pub fn pop_scene(&mut self) {
        self.scenes.pop();
    }

    pub fn load_texture(&mut self, path: &Path) -> usize {
        let img: Image = Image::from_file_with_format(path.display().to_string().as_bytes(), 
                Some(macroquad::prelude::ImageFormat::Png)).unwrap();
        self.textures.push(Texture2D::from_image(&img));
        self.textures.len() - 1
    }

    pub async fn engine_loop(&self) -> bool {
        clear_background(WHITE);

        if self.enabled_scene < 0 {
            return true
        };

        match self.scenes.get(self.enabled_scene as usize) {
            Some(scene) => {
                scene.render();
            }
            None => {
            }
        }
        true
    }
}

impl Default for Engine {
    fn default() -> Self {Self::new()}
}
