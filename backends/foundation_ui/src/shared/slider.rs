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
        let current = self.snap(value);
        if increase {
            current.saturating_add(self.step.get()).min(self.max)
        } else {
            current.saturating_sub(self.step.get()).max(self.min)
        }
    }
}
