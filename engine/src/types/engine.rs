use std::boxed::Box;
use std::collections::VecDeque;
use std::path::Path;
use macroquad::texture::{Image, Texture2D};

use crate::types::scene::Scene;

pub struct Engine {
    scenes: VecDeque<Box<Scene>>,
    pub textures: Vec<Texture2D>,
}

impl Engine {
    pub fn new() -> Self {
        Self {
            scenes: VecDeque::new(),
            textures: Vec::new(),
        }
    }

    pub fn new_scene(&mut self) -> usize {
        self.scenes.push_back(Box::new(Scene::new()));
        self.scenes.len() - 1
    }

    pub fn get_scene(&mut self, id: usize) -> Result<&mut Box<Scene>, _> {
        if id > self.scenes.len() - 1 {
            return Err(());
        }
        Ok(self.scenes.get_mut(id).unwrap())
    }

    pub fn pop_scene(&mut self) -> void {
        self.scenes.pop_back();
    }

    pub fn load_texture(&mut self, path: &Path) -> usize {
        let img: Image = Image::from_file_with_format(path.display().to_string().as_bytes(), 
                Some(macroquad::prelude::ImageFormat::Png)).unwrap();
        self.textures.push(Texture2D::from_image(&img));
        self.textures.len() - 1
    }
}

impl Default for Engine {
    fn default() -> Self {Self::new()}
}
