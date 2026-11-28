use macroquad::input::{MouseButton, is_mouse_button_pressed, mouse_position};

use crate::ui::widgets::{traits::Widget, types::WidgetDescriptor};

pub(crate) struct WidgetRegister {
    pub(crate) widgets: Vec<(WidgetDescriptor, Box<dyn Widget>)>,
}

struct Rect {
    pub x: f32,
    pub y: f32,
    pub x1: f32,
    pub y1: f32,
}

fn is_inside(pos: (f32, f32), desc: &WidgetDescriptor) -> bool {
    let rect: Rect = Rect {
        x: desc.position.x - desc.container.x / 2.0,
        y: desc.position.y - desc.container.y / 2.0,
        x1: desc.position.x + desc.container.x / 2.0,
        y1: desc.position.y + desc.container.y / 2.0,
    };
    let (x, y) = pos;
    (x >= rect.x && x <= rect.x1) && (y >= rect.y && y <= rect.y1)
}

fn widget_update(pair: &mut (WidgetDescriptor, Box<dyn Widget>)) {
    let mouse_pos = mouse_position();
    let inside = is_inside(mouse_pos, &mut pair.0);
    pair.1.update(inside);
    if !inside {
        if pair.0.last_hovered {
            pair.0.last_hovered = false;
            pair.1.on_leave();
        }
        return;
    }
    if !pair.0.last_hovered {
        pair.0.last_hovered = true;
        pair.1.on_hover();
    }
    if is_mouse_button_pressed(MouseButton::Left) {
        pair.1.on_click();
    }
}

impl WidgetRegister {
    pub(crate) fn update(self: &mut Self) {
        for i in 0..self.widgets.len() {
            let a = self.widgets.get_mut(i);
            match a {
                None => continue,
                Some(pair) => widget_update(pair),
            }
        }
    }
}

impl Default for WidgetRegister {
    fn default() -> Self {
        WidgetRegister {
            widgets: Vec::default(),
        }
    }
}
