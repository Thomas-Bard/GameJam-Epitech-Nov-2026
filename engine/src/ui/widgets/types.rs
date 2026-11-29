use macroquad::{
    color::WHITE,
    prelude::f32::Vec2,
    texture::{DrawTextureParams, draw_texture_ex},
};

use crate::types::assets::Assets;

pub(crate) struct WidgetDescriptor {
    pub(crate) id: usize,
    pub(crate) texture_id: Option<usize>,
    pub(crate) position: Vec2,
    pub(crate) container: Vec2,
    pub(crate) last_hovered: bool,
}

impl WidgetDescriptor {
    pub(crate) fn render_tex(self: &Self, assets: &Assets) {
        match self.texture_id {
            None => return,
            Some(id) => {
                let tex = assets.get_texture_by_id(id);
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
                                ..Default::default()
                            },
                        );
                    }
                }
            }
        }
    }
}
