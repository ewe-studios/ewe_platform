//! Values and steps for a linear slider.

use core::num::NonZeroU32;

/// An inclusive range and a positive step for a slider.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SliderRange {
    min: u32,
    max: u32,
    step: NonZeroU32,
}

impl SliderRange {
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
        (u64::from(self.min) + steps * step).min(u64::from(self.max)) as u32
    }

    /// Find the value nearest a position from zero to one along the track.
    #[must_use]
    pub fn at_fraction(self, fraction: f64) -> u32 {
        let offset = (fraction.clamp(0.0, 1.0) * f64::from(self.max - self.min) + 0.5) as u32;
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
        (u64::from(self.min) + steps * step).min(u64::from(self.max)) as u32
    }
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
    current: u32,
    preview: Option<u32>,
}

impl SliderDrag {
    /// Begin a gesture at a relative track position.
    #[must_use]
    pub fn begin(range: SliderRange, current: u32, fraction: f64) -> Self {
        Self {
            range,
            current: range.snap(current),
            preview: Some(range.at_fraction(fraction)),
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
        let value = self.range.at_fraction(fraction);
        self.preview = Some(value);
        Some(value)
    }

    /// Close the gesture and return one distinct final value.
    pub fn release(&mut self, fraction: f64) -> Option<u32> {
        self.preview.take()?;
        let value = self.range.at_fraction(fraction);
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
