use macroquad::{
    color::WHITE,
    math::Vec2,
    shapes::draw_rectangle_lines,
    text::{draw_text, measure_text},
};

use crate::{types::scene::Scene, ui::widgets::traits::Widget};

pub type ButtonClickCallback = fn(&mut WidgetButton);

pub struct WidgetButton {
    pub text: String,
    pub font_size: f32,
    pub click_callback: ButtonClickCallback,
    position: Vec2,
    container: Vec2,
}

impl WidgetButton {
    pub fn add_button(
        scene: &mut Scene,
        text: &String,
        fsize: f32,
        callback: ButtonClickCallback,
        position: Vec2,
        container: Vec2,
        button_id: usize,
    ) {
        scene.add_widget(
            position,
            container,
            None,
            button_id,
            Box::from(WidgetButton {
                text: text.clone(),
                font_size: fsize,
                click_callback: callback,
                position,
                container,
            }),
        );
    }
}

impl Widget for WidgetButton {
    fn on_click(self: &mut Self) {
        (self.click_callback)(self)
    }
    fn on_render(self: &Self) {
        draw_rectangle_lines(
            self.position.x - self.container.x / 2.0,
            self.position.y - self.container.y / 2.0,
            self.container.x,
            self.container.y,
            3.0,
            WHITE,
        );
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
