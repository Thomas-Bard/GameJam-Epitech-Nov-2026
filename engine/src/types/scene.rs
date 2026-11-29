use crate::types::code_entry::CodeBlock;
use crate::types::coords::TilemapCoord;
use crate::types::sprite::Sprite;
use crate::types::tilemap::Tilemap;
use macroquad::prelude::*;

pub struct Scene {
    pub tilemap: Tilemap,
    pub sprites: Vec<Sprite>,
    pub code_block: CodeBlock,
    pub render_code: bool,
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

    pub(crate) fn get_ref_sprite(self: &Self) -> &Vec<Sprite> {
        &self.sprites
    }

    pub fn get_sprite(self: &mut Self) -> &mut Vec<Sprite> {
        &mut self.sprites
    }

    pub fn new_sprite(self: &mut Self, coords: TilemapCoord, tid: usize) {
        self.sprites.push(Sprite::new(tid, coords));
    }
}
