#[derive(Debug, PartialEq)]
pub(super) struct PressState {
    pub title: String,
    pub label: String,
    pub center: (f32, f32),
    pub size: (f32, f32),
    pub unexpected: Vec<&'static str>,
}

pub(super) trait ButtonPanel {
    async fn focus_press_me(&mut self) -> bool;
    async fn hold(&mut self);
    async fn release(&mut self);
    async fn state(&mut self) -> PressState;
}
