use crate::types::code_entry::CodeBlock;
use crate::types::coords::TilemapCoord;
use crate::types::errors::engine::EngineErrors;
use crate::types::sprite::Sprite;
use crate::types::tilemap::Tilemap;
use crate::ui::widget_register::types::WidgetRegister;
use crate::ui::widgets::traits::Widget;
use crate::ui::widgets::types::WidgetDescriptor;
use macroquad::prelude::*;

pub struct Scene {
    pub tilemap: Tilemap,
    pub sprites: Vec<Sprite>,
    pub code_block: CodeBlock,
    pub render_code: bool,
    pub(crate) widgets: WidgetRegister,
}

impl Scene {
    pub fn new() -> Scene {
        Scene {
            tilemap: Tilemap::new(),
            sprites: Vec::new(),
            code_block: CodeBlock::new(),
            render_code: false,
            widgets: WidgetRegister::default(),
        }
    }

    pub fn add_widget(
        self: &mut Self,
        position: Vec2,
        container: Vec2,
        texture_id: Option<usize>,
        wid_id: usize,
        widget: Box<dyn Widget>,
    ) {
        self.widgets.widgets.insert(
            wid_id,
            (
                WidgetDescriptor {
                    id: wid_id,
                    position,
                    container,
                    texture_id,
                    last_hovered: false,
                },
                widget,
            ),
        );
    }

    pub fn create_codeblock(&mut self, x: usize, y: usize) {
        self.render_code = true;
        self.code_block.x = x;
        self.code_block.y = y;
    }

    pub fn get_codeblock_code(&self) -> String {
        self.code_block.build_one_string()
    }

    pub fn get_tilemap(&mut self) -> &mut Tilemap {
        &mut self.tilemap
    }

    pub(crate) fn get_ref_tilemap(&self) -> &Tilemap {
        &self.tilemap
    }

    pub(crate) fn update(&mut self) {
        self.widgets.update();
        self.code_block.update();
    }

    pub fn get_ref_sprite(self: &Self) -> &Vec<Sprite> {
        &self.sprites
    }

    pub fn get_sprite(self: &mut Self) -> &mut Vec<Sprite> {
        &mut self.sprites
    }

    pub fn get_sprite_coord(self: &Self, coords: TilemapCoord) -> Option<&Sprite> {
        self.sprites.iter().find(|s| (*s).coord() == coords)
    }

    pub fn del_sprite(self: &mut Self, coord: TilemapCoord) -> bool {
        let mut idx: usize;
        for sr_idx in 0..self.sprites.len() {
            idx = self.sprites.len() - sr_idx;
            if let Some(s) = self.sprites.get(idx) && s.coord() == coord {
                self.sprites.remove(idx);
                return true;
            }
        }
        false
    }

    pub fn new_sprite(self: &mut Self, coords: TilemapCoord, tid: usize) {
        self.sprites.push(Sprite::new(tid, coords));
    }

    pub fn get_widget_mut(
        self: &mut Self,
        id: usize,
    ) -> Result<&mut Box<dyn Widget>, EngineErrors> {
        match self.widgets.get_widget_by_id_mut(id) {
            Err(e) => Err(e),
            Ok(p) => Ok(&mut p.1),
        }
    }
}
