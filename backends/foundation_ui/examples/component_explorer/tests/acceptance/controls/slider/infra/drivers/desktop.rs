use super::super::super::protocol::{
    Command, Input, Key, Movement, Readout, SliderPanel, Track, TrackLayout, ViewportSize,
};
use crate::simulated_slider::{activate, catalog, choose};
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use std::future::{ready, Future};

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
    fn title(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.named_text("panel-title"))
    }

    fn activate(&mut self, command: Command) -> impl Future<Output = bool> {
        ready(activate(&mut self.0, command_name(command)))
    }

    async fn show_speed_preview(&mut self) {
        crate::type_into(&mut self.0, "component-search", "slider");
    }

    fn surface_error(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.surface_error())
    }

    fn read(&mut self, readout: Readout) -> impl Future<Output = Option<String>> {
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
            Readout::Month(month) => {
                return ready(self.0.named_text(&format!("slider-month-{month}")))
            }
        };
        ready(self.0.named_text(name))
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

    fn try_focus(&mut self, track: Track) -> impl Future<Output = bool> {
        ready(self.0.focus_named(track_name(track)))
    }

    fn options_are_open(&mut self) -> impl Future<Output = Option<bool>> {
        ready(self.0.selected_flag(command_name(Command::Options)))
    }

    fn clipboard(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.clipboard_text())
    }

    fn copy_confirmation(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.named_text("slider-copied"))
    }

    fn slider_card_has_focus(&mut self) -> impl Future<Output = bool> {
        ready(self.0.focused_name().as_deref() == Some("Slider"))
    }

    async fn resize(&mut self, viewport: ViewportSize) {
        self.0.resize(size(
            px(f32::from(viewport.width)),
            px(f32::from(viewport.height)),
        ));
        self.0.redraw();
    }

    fn track_layout(&mut self, track: Track) -> impl Future<Output = Option<TrackLayout>> {
        let Some(panel) = self.0.named_bounds("panel-content") else {
            return ready(None);
        };
        let Some(track) = self.0.named_bounds(track_name(track)) else {
            return ready(None);
        };
        ready(Some(TrackLayout {
            vertical: track.size.height > track.size.width,
            within_panel: track.left() >= panel.left() && track.right() <= panel.right(),
        }))
    }
}
