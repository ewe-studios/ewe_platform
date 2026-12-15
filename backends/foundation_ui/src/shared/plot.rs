//! Shared transforms for plot coordinates.

/// Map a finite, ordered domain into the interval from zero to one.
#[derive(Clone, Copy, Debug)]
pub struct LinearScale {
    start: f64,
    end: f64,
}

impl LinearScale {
    /// Set the endpoints in drawing order. Equal or non-finite endpoints have no scale.
    #[must_use]
    pub fn new(start: f64, end: f64) -> Option<Self> {
        let order = start.partial_cmp(&end)?;
        (start.is_finite() && end.is_finite() && !order.is_eq()).then_some(Self { start, end })
    }

    /// Map a sample to the plot and limit it to the domain endpoints.
    #[must_use]
    pub fn fraction(self, value: f64) -> Option<f64> {
        if !value.is_finite() {
            return None;
        }
        let value = value.clamp(self.start.min(self.end), self.start.max(self.end));
        let span = self.end - self.start;
        if span.is_finite() {
            Some((value - self.start) / span)
        } else {
            let half_start = self.start * 0.5;
            Some((value * 0.5 - half_start) / (self.end * 0.5 - half_start))
        }
    }
}
