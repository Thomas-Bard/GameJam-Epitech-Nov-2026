use macroquad::prelude::f32::Vec2;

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
}
