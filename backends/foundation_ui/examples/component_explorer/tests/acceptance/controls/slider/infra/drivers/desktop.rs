use super::super::super::protocol::{
    Command, Input, Key, Movement, Readout, SliderPanel, Track, TrackLayout, ViewportSize,
};
use crate::simulated_slider::{activate, catalog, choose};
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

pub(crate) struct SimulatedSlider<const SERVER: bool>(DesktopSlider);

pub(crate) struct DesktopSlider(HeadlessDesktop);

impl<const SERVER: bool> SimulatedSlider<SERVER> {
    pub(crate) async fn setup() -> Self {
        Self(DesktopSlider(catalog(SERVER).await))
    }

    pub(crate) fn driver(&mut self) -> &mut DesktopSlider {
        &mut self.0
    }
}

fn track_name(track: Track) -> &'static str {
    match track {
        Track::Volume => "slider-volume",
        Track::LowerPrice => "slider-price-lower",
        Track::UpperPrice => "slider-price-upper",
        Track::Capacity => "slider-capacity",
        Track::Duration => "slider-duration",
        Track::Temperature => "slider-temperature",
        Track::Hue => "slider-hue",
        Track::Saturation => "slider-saturation",
        Track::Lightness => "slider-lightness",
        Track::Alpha => "slider-alpha",
        Track::Speed => "slider-logarithmic",
        Track::Level => "slider-level",
        Track::PreviewSpeed => "gallery-slider-logarithmic",
    }
}

fn command_name(command: Command) -> &'static str {
    match command {
        Command::OpenDetail => "Slider",
        Command::Back => "panel-back",
        Command::Options => "slider-options",
        Command::Disable => "slider-disabled",
        Command::Reset => "slider-reset",
        Command::CopyColor => "slider-copy",
    }
}

fn key_name(key: Key) -> &'static str {
    match key {
        Key::Left => "left",
        Key::Right => "right",
        Key::Up => "up",
        Key::Home => "home",
        Key::End => "end",
    }
}

impl SliderPanel for DesktopSlider {
    async fn title(&mut self) -> Option<String> {
        self.0.named_text("panel-title")
    }

    async fn activate(&mut self, command: Command) -> bool {
        activate(&mut self.0, command_name(command))
    }

    async fn show_speed_preview(&mut self) {
        crate::type_into(&mut self.0, "component-search", "slider");
    }

    async fn surface_error(&mut self) -> Option<String> {
        self.0.surface_error()
    }

    async fn read(&mut self, readout: Readout) -> Option<String> {
        let name = match readout {
            Readout::Volume => "slider-volume-value",
            Readout::Price => "slider-price-value",
            Readout::Capacity => "slider-capacity-value",
            Readout::Duration => "slider-duration-value",
            Readout::Temperature => "slider-temperature-value",
            Readout::Hue => "slider-hue-value",
            Readout::Lightness => "slider-lightness-value",
            Readout::Alpha => "slider-alpha-value",
            Readout::Hex => "slider-hex",
            Readout::Speed => "slider-speed-value",
            Readout::Level => "slider-level-value",
            Readout::PreviewSpeed => "gallery-slider-speed-value",
            Readout::Month(month) => return self.0.named_text(&format!("slider-month-{month}")),
        };
        self.0.named_text(name)
    }

    async fn move_thumb(&mut self, track: Track, input: Input, readout: Readout) -> Movement {
        match input {
            Input::Key(key) => {
                self.0.press_key(key_name(key));
                self.0.redraw();
            }
            Input::Pointer { across, down } => {
                choose(&mut self.0, track_name(track), across, down);
            }
        }
        Movement {
            surface_error: self.0.surface_error(),
            value: self.read(readout).await,
        }
    }

    async fn try_focus(&mut self, track: Track) -> bool {
        self.0.focus_named(track_name(track))
    }

    async fn options_are_open(&mut self) -> Option<bool> {
        self.0.selected_flag(command_name(Command::Options))
    }

    async fn clipboard(&mut self) -> Option<String> {
        self.0.clipboard_text()
    }

    async fn copy_confirmation(&mut self) -> Option<String> {
        self.0.named_text("slider-copied")
    }

    async fn slider_card_has_focus(&mut self) -> bool {
        self.0.focused_name().as_deref() == Some("Slider")
    }

    async fn resize(&mut self, viewport: ViewportSize) {
        self.0.resize(size(
            px(f32::from(viewport.width)),
            px(f32::from(viewport.height)),
        ));
        self.0.redraw();
    }

    async fn track_layout(&mut self, track: Track) -> Option<TrackLayout> {
        let panel = self.0.named_bounds("panel-content")?;
        let track = self.0.named_bounds(track_name(track))?;
        Some(TrackLayout {
            vertical: track.size.height > track.size.width,
            within_panel: track.left() >= panel.left() && track.right() <= panel.right(),
        })
    }
}
