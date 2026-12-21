#[derive(Debug, PartialEq)]
pub(super) struct Receipts {
    pub last_action: bool,
    pub activation_count: bool,
    pub status: bool,
}

#[derive(Debug, PartialEq)]
pub(super) struct PressState {
    pub title: String,
    pub label: String,
    pub center: (f32, f32),
    pub size: (f32, f32),
    pub in_view: bool,
    pub receipts: Receipts,
    pub save: bool,
    pub reset: bool,
}

pub(super) trait ButtonPanel {
    fn focus_press_me(&mut self) -> bool;
    fn hold(&mut self);
    fn release(&mut self);
    fn surface_error(&self) -> Option<String>;
    fn state(&mut self) -> PressState;
}
