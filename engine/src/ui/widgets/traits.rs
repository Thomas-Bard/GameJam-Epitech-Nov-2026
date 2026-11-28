pub trait Widget {
    fn on_click(self: &mut Self);
    fn on_hover(self: &mut Self);
    fn update(self: &mut Self);
}
