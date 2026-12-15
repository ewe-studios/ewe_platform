#[derive(Clone, Copy, Debug)]
pub(super) enum Track {
    Volume,
    LowerPrice,
    UpperPrice,
    Capacity,
    Duration,
    Temperature,
    Hue,
    Saturation,
    Lightness,
    Alpha,
    Speed,
    Level,
    PreviewSpeed,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Readout {
    Volume,
    Price,
    Capacity,
    Duration,
    Temperature,
    Hue,
    Lightness,
    Alpha,
    Hex,
    Speed,
    Level,
    PreviewSpeed,
    Month(u8),
}

#[derive(Clone, Copy)]
pub(super) enum Key {
    Left,
    Right,
    Up,
    Home,
    End,
}

#[derive(Clone, Copy)]
pub(super) enum Input {
    Key(Key),
    Pointer { across: f32, down: f32 },
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Command {
    OpenDetail,
    Back,
    Options,
    Disable,
    Reset,
    CopyColor,
}

pub(super) struct Movement {
    pub surface_error: Option<String>,
    pub value: Option<String>,
}

pub(super) struct ViewportSize {
    pub width: u16,
    pub height: u16,
}

pub(super) struct TrackLayout {
    pub vertical: bool,
    pub within_panel: bool,
}

pub(super) trait SliderPanel {
    async fn title(&mut self) -> Option<String>;
    async fn activate(&mut self, command: Command) -> bool;
    async fn show_speed_preview(&mut self);
    async fn surface_error(&mut self) -> Option<String>;
    async fn read(&mut self, readout: Readout) -> Option<String>;
    async fn move_thumb(&mut self, track: Track, input: Input, readout: Readout) -> Movement;
    async fn try_focus(&mut self, track: Track) -> bool;
    async fn options_are_open(&mut self) -> Option<bool>;
    async fn clipboard(&mut self) -> Option<String>;
    async fn copy_confirmation(&mut self) -> Option<String>;
    async fn slider_card_has_focus(&mut self) -> bool;
    async fn resize(&mut self, viewport: ViewportSize);
    async fn track_layout(&mut self, track: Track) -> Option<TrackLayout>;
}
