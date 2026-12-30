//! Define shared `Slider` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one gallery section card in the `Slider` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SectionCard {
    Default,
    Range,
    Reverse,
    Duration,
    ColorTemperature,
    PlaybackSpeed,
    OutputLevel,
}

impl SectionCard {
    pub(super) const ALL: [Self; 7] = [
        Self::Default,
        Self::Range,
        Self::Reverse,
        Self::Duration,
        Self::ColorTemperature,
        Self::PlaybackSpeed,
        Self::OutputLevel,
    ];

    /// Return the frame element identifier for this section card.
    pub(super) const fn frame_id(self) -> &'static str {
        match self {
            Self::Default => "slider-default-frame",
            Self::Range => "slider-range-frame",
            Self::Reverse => "slider-reverse-frame",
            Self::Duration => "slider-duration-sec-frame",
            Self::ColorTemperature => "slider-temp-sec-frame",
            Self::PlaybackSpeed => "slider-speed-sec-frame",
            Self::OutputLevel => "slider-level-sec-frame",
        }
    }

    /// Return the heading element identifier and expected text.
    pub(super) const fn heading(self) -> (&'static str, &'static str) {
        match self {
            Self::Default => ("slider-default-heading", "Default"),
            Self::Range => ("slider-range-heading", "Range"),
            Self::Reverse => ("slider-reverse-heading", "Reverse"),
            Self::Duration => ("slider-duration-sec-heading", "Duration"),
            Self::ColorTemperature => ("slider-temp-sec-heading", "Color temperature"),
            Self::PlaybackSpeed => ("slider-speed-sec-heading", "Playback speed"),
            Self::OutputLevel => ("slider-level-sec-heading", "Output level"),
        }
    }

    /// Return the description element identifier and expected text.
    pub(super) const fn description(self) -> (&'static str, &'static str) {
        match self {
            Self::Default => (
                "slider-default-description",
                "Adjust a single value within a defined range.",
            ),
            Self::Range => (
                "slider-range-description",
                "Choose minimum and maximum values together.",
            ),
            Self::Reverse => (
                "slider-reverse-description",
                "Reverse the fill direction for remaining capacity.",
            ),
            Self::Duration => (
                "slider-duration-sec-description",
                "Compose a slider with a labeled tick scale.",
            ),
            Self::ColorTemperature => (
                "slider-temp-sec-description",
                "Place a color scale beside a regular slider.",
            ),
            Self::PlaybackSpeed => (
                "slider-speed-sec-description",
                "Logarithmic mappings provide finer control near common values.",
            ),
            Self::OutputLevel => (
                "slider-level-sec-description",
                "A dB fader from silence to +6 dB, with finer travel around 0 dB.",
            ),
        }
    }
}

/// Identify one keyboard step action supported by a focused slider input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SliderKey {
    Left,
    Right,
    Up,
    Home,
    End,
}

/// Describe one user action on the live `Slider` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Observe,
    OpenOptions,
    ToggleDisabled,
    Tap(&'static str),
    SetSlider {
        id: &'static str,
        value: u32,
        fraction: f32,
        vertical: bool,
    },
    SetDisabledSlider {
        id: &'static str,
        value: u32,
    },
    KeySlider {
        id: &'static str,
        key: SliderKey,
    },
    ToggleTheme,
}

/// Describe one expected observable state of the live `Slider` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    Title(&'static str),
    ElementVisible(&'static str),
    ElementPresent(&'static str, bool),
    OptionsMenu(&'static [(&'static str, bool)]),
    TextEquals(&'static str, &'static str),
    SliderValue(&'static str, &'static str),
    SliderEnabled(&'static str, bool),
    SliderVertical(&'static str, bool),
    SliderScale(&'static str, &'static str),
    IsDark(bool),
}

/// Drive a mounted `Slider` Explorer panel on one live host.
pub(super) trait LiveSliderPanel {
    fn supports_keyboard_stepping(&self) -> bool {
        true
    }

    fn supports_scale_and_axis_inspection(&self) -> bool {
        true
    }

    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
