//! Center each column and reserve space for labels over intermediate stages.
use super::{coordinate, drawing_index, Flow, Stage};
use alloc::{vec, vec::Vec};

#[derive(Clone, Debug)]
pub(super) struct Layout {
    pub height: f64,
    pub lines: u8,
}

impl Layout {
    pub(super) fn arrange(&self, mut levels: Vec<usize>, flows: &[Flow]) -> Option<Vec<Stage>> {
        let mut input = vec![0.; levels.len()];
        let mut output = vec![0.; levels.len()];
        for edge in flows {
            input[edge.to] += edge.weight;
            output[edge.from] += edge.weight;
        }
        // A secondary source belongs immediately before its first consumer.
        for i in 0..levels.len() {
            if input[i] == 0. {
                levels[i] = flows
                    .iter()
                    .filter(|edge| edge.from == i)
                    .map(|edge| levels[edge.to])
                    .min()?
                    .checked_sub(1)?;
            }
        }
        let last = *levels.iter().max()?;
        let mut counts = vec![0; last + 1];
        let mut totals = vec![0.; last + 1];
        let weights = input
            .iter()
            .zip(&output)
            .map(|(&a, &b)| f64::max(a, b))
            .collect::<Vec<_>>();
        for (&column, &weight) in levels.iter().zip(&weights) {
            counts[column] += 1;
            totals[column] += weight;
        }
        let gap = 40.;
        let top = 14. + 12. * f64::from(self.lines);
        let height = self.height - top - 14.;
        let gaps = counts
            .into_iter()
            .map(|n| f64::from(n - 1) * gap)
            .collect::<Vec<_>>();
        let scale = totals
            .iter()
            .zip(&gaps)
            .map(|(total, gap)| (height - gap) / total)
            .fold(f64::INFINITY, f64::min);
        if !scale.is_finite() || scale <= 0. {
            return None;
        }
        let mut cursor = gaps;
        for (&level, &weight) in levels.iter().zip(&weights) {
            cursor[level] += (weight * scale).max(1.);
        }
        for used in &mut cursor {
            *used = top + (height - *used) / 2.;
        }
        Some(
            levels
                .into_iter()
                .enumerate()
                .map(|(i, column)| {
                    let left = 0.2 + 0.56 * drawing_index(column) / drawing_index(last);
                    let start = cursor[column];
                    let end = start + (weights[i] * scale).max(1.);
                    cursor[column] = end + gap;
                    let top = coordinate(start / self.height);
                    let bottom = coordinate(end / self.height);
                    let span = f64::from(bottom - top);
                    Stage {
                        left,
                        right: left + 0.04,
                        top,
                        bottom,
                        next_in: top,
                        next_out: top,
                        incoming: span / input[i].max(f64::MIN_POSITIVE),
                        outgoing: span / output[i].max(f64::MIN_POSITIVE),
                    }
                })
                .collect(),
        )
    }
}
