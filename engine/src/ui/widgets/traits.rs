pub trait Widget {
    fn on_click(self: &mut Self) {}
    fn on_hover(self: &mut Self) {}
    fn on_render(self: &Self) {}
    fn on_leave(self: &mut Self) {}
    fn update(self: &mut Self, focused: bool) {
        _ = focused
    }
}
