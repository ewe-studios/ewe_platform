//! Map supplied source ranges to visible rows and change destinations.
use super::{Document, Pair, Position, Range, Vec};

impl Document {
    /// Expand a supplied interval. Bound both ends to the current hunk.
    pub fn expand(&mut self, file: usize, hunk: usize, rows: Range<usize>) {
        if let Some(part) = self.files.get(file).and_then(|file| file.hunks.get(hunk)) {
            let rows = rows.start..rows.end.min(part.rows.len());
            if !rows.is_empty() {
                self.revealed.push((file, hunk, rows));
            }
        }
    }

    /// Return to the configured context without changing file disclosure.
    pub fn collapse(&mut self) {
        self.expanded = false;
        self.revealed.clear();
    }

    /// Return nonoverlapping visible pair ranges within this supplied hunk.
    #[must_use]
    pub fn visible(&self, file: usize, hunk: usize) -> Vec<Range<usize>> {
        let Some(part) = self
            .files
            .get(file)
            .filter(|f| self.open(f))
            .and_then(|f| f.hunks.get(hunk))
        else {
            return Vec::new();
        };
        let size = part.rows.len();
        let mut ranges = Vec::new();
        if let Some(count) = self.context.filter(|_| !self.expanded) {
            for (i, pair) in part.rows.iter().enumerate() {
                if !matches!(pair, Pair::Same(_)) {
                    ranges.push(i.saturating_sub(count)..(i + 1).saturating_add(count).min(size));
                }
            }
        }
        if ranges.is_empty() {
            return core::iter::once(0..size).collect();
        }
        for (f, h, rows) in &self.revealed {
            if (*f, *h) == (file, hunk) {
                ranges.push(rows.clone());
            }
        }
        ranges.sort_unstable_by_key(|range| range.start);
        let mut merged: Vec<Range<usize>> = Vec::new();
        for range in ranges {
            if let Some(last) = merged.last_mut().filter(|last| last.end >= range.start) {
                last.end = last.end.max(range.end);
            } else {
                merged.push(range);
            }
        }
        merged
    }

    /// Visit the nearest changed group before or after the visible position.
    /// At either edge, wrap across open files.
    #[must_use]
    pub fn next(&self, anchor: Option<Position>, forward: bool) -> Option<Position> {
        let mut destinations = Vec::new();
        for (file, entry) in self.files.iter().enumerate().filter(|(_, f)| self.open(f)) {
            for hunk in &entry.hunks {
                let mut changing = false;
                for (old, new, pair) in hunk.numbered() {
                    let changed = !matches!(pair, Pair::Same(_));
                    if changed && !changing {
                        destinations.push(Position {
                            file,
                            line: new.or(old)?,
                        });
                    }
                    changing = changed;
                }
            }
        }
        if !forward {
            destinations.reverse();
        }
        destinations
            .iter()
            .find(|&&at| anchor.is_some_and(|a| if forward { at > a } else { at < a }))
            .or_else(|| destinations.first())
            .copied()
    }
}
