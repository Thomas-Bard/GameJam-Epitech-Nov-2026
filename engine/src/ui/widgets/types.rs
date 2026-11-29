use macroquad::{
    color::WHITE,
    prelude::f32::Vec2,
    texture::{DrawTextureParams, draw_texture_ex},
};

use crate::types::engine::Engine;

pub(crate) struct WidgetDescriptor {
    pub(crate) id: usize,
    pub(crate) texture_id: Option<usize>,
    pub(crate) position: Vec2,
    pub(crate) container: Vec2,
    pub(crate) last_hovered: bool,
}

impl WidgetDescriptor {
    pub(crate) fn new(
        tid: Option<usize>,
        position: Vec2,
        container: Vec2,
        id: usize,
    ) -> WidgetDescriptor {
        WidgetDescriptor {
            id,
            texture_id: tid,
            position,
            container,
            last_hovered: false,
        }
    }

    pub(crate) fn render_tex(self: &Self, engine: &Engine) {
        match self.texture_id {
            None => return,
            Some(id) => {
                let tex = engine.get_texture_by_id(id);
                match tex {
                    Err(e) => {
                        eprintln!("Engine :: UI -- Error while rendering widget : {}", e);
                    }
                    Ok(t) => {
                        draw_texture_ex(
                            &t.0,
                            self.position.x - t.1.width as f32 / 2.0,
                            self.position.y - t.1.height as f32 / 2.0,
                            WHITE,
                            DrawTextureParams {
                                dest_size: Some(Vec2 {
                                    x: t.1.width as f32,
                                    y: t.1.height as f32,
                                }),
                                source: None,
                                rotation: 0.0,
                                flip_x: false,
                                flip_y: false,
                                pivot: None,
                            },
                        );
                    }
                }
            }
        }
    }
}
