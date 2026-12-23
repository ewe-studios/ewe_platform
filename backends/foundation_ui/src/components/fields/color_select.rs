//! Keep the current form color separate from the open picker's draft.

use super::RgbColor;
use alloc::{format, string::String};

/// A hue in degrees and three percentages for saturation, lightness and alpha.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ColorChannels {
    /// The hue angle in degrees.
    pub hue: u32,
    /// The saturation percentage.
    pub saturation: u32,
    /// The lightness percentage.
    pub lightness: u32,
    /// The opacity percentage.
    pub alpha: u32,
}

impl ColorChannels {
    fn from_rgb(color: RgbColor) -> Self {
        let [_, r, g, b] = color.0.to_be_bytes().map(i32::from);
        let high = r.max(g).max(b);
        let low = r.min(g).min(b);
        let range = high - low;
        let sum = high + low;
        let round = |value: i32, divisor: i32| {
            u32::try_from((value + divisor / 2) / divisor)
                .expect("A color channel cannot be negative")
        };
        let (hue, saturation) = if range == 0 {
            (0, 0)
        } else {
            let sector = if high == r {
                g - b
            } else if high == g {
                b - r + 2 * range
            } else {
                r - g + 4 * range
            };
            (
                round(60 * sector.rem_euclid(6 * range), range),
                round(100 * range, 255 - (sum - 255).abs()),
            )
        };
        Self {
            hue,
            saturation,
            lightness: round(100 * sum, 510),
            alpha: 100,
        }
    }

    fn rgb(self) -> Option<RgbColor> {
        if self.hue > 360 || self.saturation > 100 || self.lightness > 100 || self.alpha > 100 {
            return None;
        }
        // Calculate each channel in hundredths of a percent, then round to one byte.
        let chroma = (100 - (2 * self.lightness).abs_diff(100)) * self.saturation;
        let base = (200 * self.lightness - chroma) * 30;
        let middle = chroma * (60 - (self.hue % 120).abs_diff(60));
        let full = 60 * chroma;
        let [r, g, b] = match self.hue / 60 {
            1 => [middle, full, 0],
            2 => [0, full, middle],
            3 => [0, middle, full],
            4 => [middle, 0, full],
            5 => [full, 0, middle],
            _ => [full, middle, 0],
        }
        .map(|v| ((base + v) * 255 + 300_000) / 600_000);
        Some(RgbColor((r << 16) | (g << 8) | b))
    }
}

/// A color field can start empty. A preview never changes its saved value.
#[derive(Debug, Clone)]
pub struct ColorSelect {
    saved: Option<RgbColor>,
    alpha: u32,
    preview: Option<RgbColor>,
    draft: String,
    channels: ColorChannels,
}

impl ColorSelect {
    /// Start a picker with a saved color or an empty field.
    #[must_use]
    pub fn new(value: Option<RgbColor>) -> Self {
        let mut field = Self {
            saved: value,
            alpha: 100,
            preview: None,
            draft: String::new(),
            channels: ColorChannels::from_rgb(RgbColor(0)),
        };
        field.dismiss();
        field
    }

    /// Read the saved color, without any preview.
    #[must_use]
    pub const fn committed(&self) -> Option<RgbColor> {
        self.saved
    }

    /// Read the last valid draft color.
    #[must_use]
    pub const fn displayed(&self) -> Option<RgbColor> {
        self.preview
    }

    /// Read the edit text, including incomplete or invalid input.
    #[must_use]
    pub fn draft(&self) -> &str {
        &self.draft
    }

    /// Return the current slider positions.
    #[must_use]
    pub const fn channels(&self) -> ColorChannels {
        self.channels
    }

    /// Read the saved opacity percentage.
    #[must_use]
    pub const fn opacity(&self) -> u32 {
        self.alpha
    }

    /// Restore the committed value when the picker closes.
    pub fn dismiss(&mut self) {
        self.preview = self.saved;
        self.channels = ColorChannels::from_rgb(self.saved.unwrap_or(RgbColor(0)));
        self.channels.alpha = self.alpha;
        self.draft = self
            .saved
            .map_or_else(String::new, |c| format!("#{:06X}", c.0));
    }

    /// Show a swatch until a click or another preview.
    pub fn preview(&mut self, value: RgbColor) {
        self.preview = Some(value);
        self.channels = ColorChannels::from_rgb(value);
        self.draft = format!("#{:06X}", value.0);
    }

    /// Retain incomplete drafts without discarding the last valid preview.
    pub fn edit(&mut self, text: &str) {
        alloc::borrow::ToOwned::clone_into(text, &mut self.draft);
        if let Some(value) = RgbColor::parse(text) {
            self.preview = Some(value);
            self.channels = ColorChannels::from_rgb(value);
        }
    }

    /// Commit a valid draft. Return whether the saved value changed.
    pub fn confirm(&mut self) -> bool {
        let Some(color) = RgbColor::parse(&self.draft) else {
            return false;
        };
        let changed = self.saved != Some(color) || self.alpha != self.channels.alpha;
        self.saved = Some(color);
        self.alpha = self.channels.alpha;
        self.dismiss();
        changed
    }

    /// Apply the sliders immediately. Reject invalid ranges without changing the field.
    pub fn adjust(&mut self, channels: ColorChannels) -> bool {
        let Some(color) = channels.rgb() else {
            return false;
        };
        self.saved = Some(color);
        self.preview = Some(color);
        self.channels = channels;
        self.alpha = channels.alpha;
        self.draft = format!("#{:06X}", color.0);
        true
    }
}
