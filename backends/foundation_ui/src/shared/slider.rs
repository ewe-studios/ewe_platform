//! Numeric bounds, track mapping and slider input policy.

use core::num::NonZeroU32;

/// An inclusive range and a positive step for a slider.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SliderRange {
    min: u32,
    max: u32,
    step: NonZeroU32,
}

impl SliderRange {
    #[cfg(feature = "components")]
    pub(crate) const COLOR_CHANNEL: Self = Self {
        min: 0,
        max: u8::MAX as u32,
        step: NonZeroU32::MIN,
    };

    /// Return the range if its upper bound is above its lower bound.
    #[must_use]
    pub fn new(min: u32, max: u32, step: NonZeroU32) -> Option<Self> {
        (min < max).then_some(Self { min, max, step })
    }

    /// The smallest accepted value.
    #[must_use]
    pub const fn min(self) -> u32 {
        self.min
    }

    /// The largest accepted value.
    #[must_use]
    pub const fn max(self) -> u32 {
        self.max
    }

    /// The step for pointer, keyboard and assistive input.
    #[must_use]
    pub const fn step(self) -> NonZeroU32 {
        self.step
    }

    /// Clamp a value and snap to its nearest step. Keep both endpoints reachable.
    #[must_use]
    pub fn snap(self, value: u32) -> u32 {
        if value >= self.max {
            return self.max;
        }
        let step = u64::from(self.step.get());
        let distance = u64::from(value.saturating_sub(self.min));
        let steps = (distance + step / 2) / step;
        u32::try_from(u64::from(self.min) + steps * step)
            .unwrap_or(self.max)
            .min(self.max)
    }

    /// Find the value nearest a position from zero to one along the track.
    #[must_use]
    pub fn at_fraction(self, fraction: f64) -> u32 {
        let offset = rounded_value(fraction.clamp(0.0, 1.0) * f64::from(self.max - self.min));
        self.snap(self.min.saturating_add(offset))
    }

    /// Move one step in either direction and keep the value within the range.
    #[must_use]
    pub fn advance(self, value: u32, increase: bool) -> u32 {
        let step = u64::from(self.step.get());
        let distance = u64::from(self.snap(value) - self.min);
        let steps = if increase {
            distance / step + 1
        } else {
            distance.saturating_sub(1) / step
        };
        u32::try_from(u64::from(self.min) + steps * step)
            .unwrap_or(self.max)
            .min(self.max)
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Rounded slider values saturate at the unsigned range limits"
)]
fn rounded_value(value: f64) -> u32 {
    (value + 0.5) as u32
}

/// A step or endpoint requested through the slider's keyboard bindings.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SliderKey {
    /// Move one step towards the upper bound.
    Increase,
    /// Move one step towards the lower bound.
    Decrease,
    /// Move to the lower bound.
    Home,
    /// Move to the upper bound.
    End,
}

impl SliderRange {
    /// Allow a fixed endpoint when the other range control is at the same bound.
    #[must_use]
    pub fn including_fixed(min: u32, max: u32, step: NonZeroU32) -> Option<Self> {
        (min <= max).then_some(Self { min, max, step })
    }

    /// Compute the distinct value requested by a keyboard action.
    #[must_use]
    pub fn key_value(self, current: u32, key: SliderKey) -> Option<u32> {
        let current = self.snap(current);
        let value = match key {
            SliderKey::Increase => self.advance(current, true),
            SliderKey::Decrease => self.advance(current, false),
            SliderKey::Home => self.min,
            SliderKey::End => self.max,
        };
        (value != current).then_some(value)
    }
}

/// One pointer gesture. Movement previews the value and release commits once.
#[derive(Clone, Copy, Debug)]
pub struct SliderDrag {
    range: SliderRange,
    scale: SliderScale,
    current: u32,
    preview: Option<u32>,
}

impl SliderDrag {
    /// Begin a gesture at a relative track position.
    #[must_use]
    pub fn begin(range: SliderRange, current: u32, fraction: f64) -> Self {
        Self::begin_scaled(range, SliderScale::Linear, current, fraction)
    }

    /// Begin a gesture on a specified track mapping.
    #[must_use]
    pub fn begin_scaled(
        range: SliderRange,
        scale: SliderScale,
        current: u32,
        fraction: f64,
    ) -> Self {
        Self {
            range,
            scale,
            current: range.snap(current),
            preview: Some(scale.at_fraction(range, fraction)),
        }
    }

    /// The proposed value while the gesture remains active.
    #[must_use]
    pub const fn preview(self) -> Option<u32> {
        self.preview
    }

    /// Update the active preview without committing an action.
    pub fn move_to(&mut self, fraction: f64) -> Option<u32> {
        self.preview?;
        let value = self.scale.at_fraction(self.range, fraction);
        self.preview = Some(value);
        Some(value)
    }

    /// Update the committed baseline during continuous slider drags.
    pub fn set_committed(&mut self, value: u32) {
        self.current = self.range.snap(value);
    }

    /// Close the gesture and return one distinct final value.
    pub fn release(&mut self, fraction: f64) -> Option<u32> {
        self.preview.take()?;
        let value = self.scale.at_fraction(self.range, fraction);
        (value != self.current).then_some(value)
    }

    /// End the gesture without changing the committed value.
    pub fn cancel(&mut self) {
        self.preview = None;
    }
}

/// Two values on the same scale, in increasing order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SliderSelection {
    lower: u32,
    upper: u32,
}

impl SliderSelection {
    /// Snap an ordered range to the scale. Reject reversed input.
    #[must_use]
    pub fn new(range: SliderRange, lower: u32, upper: u32) -> Option<Self> {
        (lower <= upper).then(|| Self {
            lower: range.snap(lower),
            upper: range.snap(upper),
        })
    }

    /// The lower endpoint.
    #[must_use]
    pub const fn lower(self) -> u32 {
        self.lower
    }

    /// The upper endpoint.
    #[must_use]
    pub const fn upper(self) -> u32 {
        self.upper
    }

    /// Move the lower endpoint without passing the upper endpoint.
    #[must_use]
    pub fn with_lower(self, range: SliderRange, value: u32) -> Self {
        Self {
            lower: range.snap(value).min(self.upper),
            ..self
        }
    }

    /// Move the upper endpoint without passing the lower endpoint.
    #[must_use]
    pub fn with_upper(self, range: SliderRange, value: u32) -> Self {
        Self {
            upper: range.snap(value).max(self.lower),
            ..self
        }
    }
}

/// The mapping from the track position to the slider value.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SliderScale {
    /// Equal value changes cover equal distances.
    #[default]
    Linear,
    /// Equal value changes cover equal distances in reverse.
    Reversed,
    /// Equal value ratios cover equal distances.
    Logarithmic,
    /// Equal value ratios cover equal distances in reverse.
    ReversedLogarithmic,
}

impl SliderScale {
    /// Logarithmic scales require a strictly positive minimum.
    #[must_use]
    pub fn is_valid(self, range: SliderRange) -> bool {
        !self.is_logarithmic() || range.min() > 0
    }

    /// Whether the highest value is at the start of the track.
    #[must_use]
    pub fn is_reversed(self) -> bool {
        matches!(self, Self::Reversed | Self::ReversedLogarithmic)
    }

    fn is_logarithmic(self) -> bool {
        matches!(self, Self::Logarithmic | Self::ReversedLogarithmic)
    }

    /// Find the snapped value at a normalized track position.
    #[must_use]
    pub fn at_fraction(self, range: SliderRange, fraction: f64) -> u32 {
        if !fraction.is_finite() || !self.is_valid(range) {
            return range.min();
        }
        let fraction = fraction.clamp(0.0, 1.0);
        let fraction = if self.is_reversed() {
            1.0 - fraction
        } else {
            fraction
        };
        if !self.is_logarithmic() {
            return range.at_fraction(fraction);
        }
        let min = f64::from(range.min());
        let ratio = f64::from(range.max()) / min;
        range.snap(rounded_value(min * libm::pow(ratio, fraction)))
    }

    /// Find the normalized track position for a value on the shared scale.
    #[must_use]
    pub fn position(self, range: SliderRange, value: u32) -> f64 {
        if !self.is_valid(range) || range.min() == range.max() {
            return 0.0;
        }
        let value = f64::from(value.clamp(range.min(), range.max()));
        let min = f64::from(range.min());
        let max = f64::from(range.max());
        let fraction = if self.is_logarithmic() {
            libm::log(value / min) / libm::log(max / min)
        } else {
            (value - min) / (max - min)
        };
        if self.is_reversed() {
            1.0 - fraction
        } else {
            fraction
        }
    }

    /// The scale name used by the typed desktop frame.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Reversed => "reversed",
            Self::Logarithmic => "logarithmic",
            Self::ReversedLogarithmic => "reversed-logarithmic",
        }
    }

    /// Read a scale name from a frame property.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "linear" => Some(Self::Linear),
            "reversed" => Some(Self::Reversed),
            "logarithmic" => Some(Self::Logarithmic),
            "reversed-logarithmic" => Some(Self::ReversedLogarithmic),
            _ => None,
        }
    }
}

/// One of the two independently named endpoints on the shared track.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SliderThumb {
    /// The lower bound of the selection.
    Lower,
    /// The upper bound of the selection.
    Upper,
}

impl SliderSelection {
    /// Choose the endpoint nearest a pointer position on the common track.
    #[must_use]
    pub fn nearest_thumb(
        self,
        range: SliderRange,
        scale: SliderScale,
        fraction: f64,
    ) -> SliderThumb {
        let lower = scale.position(range, self.lower);
        let upper = scale.position(range, self.upper);
        if self.lower == self.upper {
            let toward_low = if scale.is_reversed() {
                fraction >= lower
            } else {
                fraction <= lower
            };
            if toward_low {
                SliderThumb::Lower
            } else {
                SliderThumb::Upper
            }
        } else if (fraction - lower).abs() <= (fraction - upper).abs() {
            SliderThumb::Lower
        } else {
            SliderThumb::Upper
        }
    }
}
