#[derive(Clone, Copy)]
pub(super) enum Control {
    Locked,
    Save,
    Finish,
}

pub(super) struct SaveState {
    pub count_text: Option<String>,
    pub status: Option<String>,
}

pub(super) trait ButtonPanel {
    async fn press_enter(&mut self, control: Control) -> bool;
    async fn click(&mut self, control: Control);
    async fn save_state(&mut self) -> SaveState;
}
