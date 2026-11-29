use std::collections::HashMap;

use macroquad::audio::Sound;
use macroquad::texture::Texture2D;

use crate::types::errors::engine::EngineErrors::{self, InexistantTexture};
use crate::types::texture_size::TextureSize;

#[derive(Default)]
pub struct Assets {
    pub textures: Vec<(Texture2D, TextureSize)>,
    pub sounds: HashMap<usize, Sound>,
}

impl Assets {
    pub fn get_texture_by_id(&self, tid: usize) -> Result<&(Texture2D, TextureSize), EngineErrors> {
        self.textures.get(tid).ok_or(InexistantTexture)
    }
}
