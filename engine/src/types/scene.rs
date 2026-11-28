use macroquad::texture::Texture2D;

use crate::types::code_entry::CodeBlock;
use crate::types::coords::TilemapCoord;
use crate::types::engine::Engine;
use crate::types::sprite::Sprite;
use crate::types::tilemap::Tilemap;
use macroquad::prelude::*;

pub struct Scene {
    tilemap:     Tilemap,
    sprites:     Vec<Sprite>,
    code_block:  CodeBlock,
    render_code: bool,
}

impl Scene {
    pub fn new() -> Scene {
        Scene {
            tilemap: Tilemap::new(),
            sprites: Vec::new(),
            code_block: CodeBlock::new(),
            render_code: false,
        }
    }

    pub fn create_codeblock(&mut self, x: usize, y: usize) {
        self.render_code = true;
        self.code_block.x = x;
        self.code_block.y = y;
    }

    pub fn get_codeblock_code(&self) -> String {
        self.code_block.build_one_string()
    }

    pub fn get_tilemap(self: &mut Self) -> &mut Tilemap {
        &mut self.tilemap
    }

    pub(crate) fn get_ref_tilemap(self: &Self) -> &Tilemap {
        &self.tilemap
    }

    pub(crate) fn update(self: &mut Self) {
        self.code_block.update();

    }

    pub(crate) fn get_ref_sprite(self: &Self) -> &Vec<Sprite>{
        &self.sprites

    }

    pub fn new_sprite(self: &mut Self, coords: TilemapCoord, tid: usize) {
        self.sprites.push(Sprite::new( tid, coords));
    }
}

impl Engine {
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
}
