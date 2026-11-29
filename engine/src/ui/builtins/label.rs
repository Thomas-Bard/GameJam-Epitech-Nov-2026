use macroquad::{
    color::WHITE,
    math::Vec2,
    text::{draw_text, measure_text},
};

use crate::{types::scene::Scene, ui::widgets::traits::Widget};

pub struct WidgetLabel {
    pub text: String,
    pub font_size: f32,
    pub position: Vec2,
    pub container: Vec2,
}

impl WidgetLabel {
    pub fn add_label(
        scene: &mut Scene,
        text: &String,
        fsize: f32,
        position: Vec2,
        container: Vec2,
        label_id: usize,
    ) {
        scene.add_widget(
            position,
            container,
            None,
            label_id,
            Box::from(WidgetLabel {
                text: text.clone(),
                font_size: fsize,
                position,
                container,
            }),
        );
    }
}

impl Widget for WidgetLabel {
    fn on_render(self: &Self) {
        let m = measure_text(&self.text, None, self.font_size as u16, 1.0);
        draw_text(
            &self.text,
            self.position.x - m.width / 2.0,
            self.position.y - m.height / 2.0 + m.offset_y,
            self.font_size,
            WHITE,
        );
    }
}
