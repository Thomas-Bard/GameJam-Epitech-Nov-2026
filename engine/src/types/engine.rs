use macroquad::prelude::*;
use macroquad::texture::FilterMode::Nearest;
use macroquad::texture::{Image, Texture2D};
use std::collections::HashMap;
use std::path::Path;
use std::time::UNIX_EPOCH;
use std::boxed::Box;
use std::collections::VecDeque;
use std::path::Path;
use macroquad::texture::{Image, Texture2D};

use crate::traits::scene_logic::SceneLogic;
use crate::types::errors::engine::EngineErrors::InexistantTexture;
use crate::types::{errors::engine::EngineErrors, scene::Scene, texture_size::TextureSize};

pub struct Engine {
    scenes: HashMap<usize, (Scene, Box<dyn SceneLogic>)>,
    enabled_scene: Option<usize>,
    pub textures: Vec<(Texture2D, TextureSize)>,
    tick_limit: f64,
    last_tick: u64,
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
            scenes: HashMap::new(),
            enabled_scene: None,
            textures: Vec::new(),
            tick_limit: 60.0,
            last_tick: 0,
        }
    }

    pub fn set_tick_limit(&mut self, tick_limit: f64) {
        self.tick_limit = tick_limit;
    }

    pub fn new_scene(&mut self, logic: Box<dyn SceneLogic>, id: usize) -> usize {
        self.scenes.insert(id, (Scene::new(), logic));
        self.scenes.len() - 1
    }

    pub fn get_textures(&self) -> Vec<(Texture2D, TextureSize)> {
        self.textures.clone()
    }

    pub fn get_scene(&mut self, id: usize) -> Result<&mut Scene, EngineErrors> {
        match self.scenes.get_mut(&id) {
            None => Err(EngineErrors::InexistantScene),
            Some(s) => Ok(&mut s.0),
        }
    }

    pub fn set_scene(&mut self, id: usize) {
        self.enabled_scene = Some(id);
    }

    pub fn load_texture(&mut self, path: &Path, texture_size: TextureSize) -> usize {
        let bytes = std::fs::read(path).expect("Failed to read texture file");
        let img = Image::from_file_with_format(&bytes, Some(ImageFormat::Png)).unwrap();
        self.textures
            .push((Texture2D::from_image(&img), texture_size.clone()));
        self.textures[self.textures.len() - 1].0.set_filter(Nearest);
        self.textures.len() - 1
    }

    fn update_scene(&mut self, id: usize, state: bool) -> bool {
        match self.scenes.get_mut(&id) {
            None => return false,
            Some(s) => {
                s.0.update();
                if state {
                    match s.1.update_tick(&mut s.0) {
                        super::scene_update::SceneUpdateReturn::Continue => return true,
                        super::scene_update::SceneUpdateReturn::Quit => return false,
                        super::scene_update::SceneUpdateReturn::Switch(id) => self.set_scene(id),
                    }
                } else {
                    match s.1.update_render(&mut s.0) {
                        super::scene_update::SceneUpdateReturn::Continue => return true,
                        super::scene_update::SceneUpdateReturn::Quit => return false,
                        super::scene_update::SceneUpdateReturn::Switch(id) => self.set_scene(id),
                    }
                }
            }
        };
        true
    }

    pub async fn engine_loop(&mut self) -> bool {
        clear_background(BLACK);

        let tick = (get_time() * self.tick_limit) as u64;
        let do_update = tick != self.last_tick;
        self.last_tick = tick;

        match self.enabled_scene {
            None => false,
            Some(id) => {
                let s = self.scenes.get(&id);
                match s {
                    None => return false,
                    Some(s) => self.render_scene(&s.0),
                }
                if do_update {
                    self.update_scene(id,true)
                } else {
                    self.update_scene(id,false)
                }
            }
        }
    }

    pub fn get_input_keys(&mut self) -> Vec<KeyCode> {
        let mut keys: Vec<KeyCode> = Vec::new();
        for k in get_keys_pressed() {
            keys.push(k);
        }
        keys
    }

    pub fn get_texture_by_id(
        self: &Self,
        tid: usize,
    ) -> Result<&(Texture2D, TextureSize), EngineErrors> {
        let tex = self.textures.get(tid);
        match tex {
            None => Err(InexistantTexture),
            Some(t) => Ok(t),
        }
    }

    pub(crate) fn render_scene(&self, scene: &Scene) {
        let sprites = scene.get_ref_sprite();
        let tilemap = scene.get_ref_tilemap();

        for (coord, tile) in &tilemap.tiles {
            let tex = &self.textures[tile.texture_id];
            draw_texture_ex(
                &tex.0,
                coord.x as f32 * tex.1.width as f32 * 2.0,
                coord.y as f32 * tex.1.height as f32 * 2.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(24.0 * 2.0, 24.0 * 2.0)),
                    ..Default::default()
                },
            );
        }
        for sprite in sprites {
            let tex = &self.textures[sprite.tex];
            draw_texture_ex(
                &tex.0,
                sprite.coord.x as f32 * tex.1.width as f32 * 2.0,
                sprite.coord.y as f32 * tex.1.height as f32 * 2.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(24.0 * 2.0, 24.0 * 2.0)),
                    ..Default::default()
                },
            );
        }

        if scene.render_code {
            scene.code_block.render();
        }
    }

    pub fn new_scene(&mut self) -> void {
        self.scenes.push_back(Box::new(scene::Scene::new()));
        scenes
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

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}
