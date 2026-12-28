//! Reserve the figures first. Fit an account name to the space between nearby readings.
use super::{shape, Caption, Side};
use gpui::{point, px, size, Bounds, Pixels, Window};

pub(super) struct Block<'a> {
    pub caption: &'a Caption,
    pub top: Pixels,
    pub available: Pixels,
    pub name_width: Pixels,
    anchor: Pixels,
    name: Bounds<Pixels>,
    figures: Vec<Bounds<Pixels>>,
}

impl Block<'_> {
    pub fn left(&self, width: Pixels) -> Pixels {
        match self.caption.node.side() {
            Side::Left => self.anchor - width,
            Side::Right => self.anchor,
            Side::Above => self.anchor - width / 2.,
        }
    }

    // A separate source can share the same row as the previous column.
    // Move its complete block above the conflicting figures, keeping the line pitch.
    fn separate(&mut self, placed: &[Block<'_>], ceiling: Pixels) {
        if !matches!(self.caption.node.side(), Side::Above) {
            return;
        }
        while let Some(top) = placed
            .iter()
            .flat_map(|p| &p.figures)
            .filter(|rect| self.figures.iter().any(|line| line.intersects(rect)))
            .map(Bounds::top)
            .min()
        {
            let shift = self.name.bottom() + px(2.) - top;
            if self.top - shift < ceiling {
                break;
            }
            self.top -= shift;
            self.name.origin.y -= shift;
            for line in &mut self.figures {
                line.origin.y -= shift;
            }
        }
    }

    fn space_beside(&self, other: &Block<'_>) -> Pixels {
        let mut width = self.available;
        for rect in &other.figures {
            if self.name.intersects(rect) {
                let half = (self.anchor - rect.right()).max(rect.left() - self.anchor);
                width = width.min(half * 2. - px(1.));
            }
        }
        if self.name.intersects(&other.name) {
            let distance = (self.anchor - other.name.center().x).abs();
            let reserved = other.name.size.width.min(distance);
            width = width.min(distance * 2. - reserved - px(1.));
        }
        width
    }
}

pub(super) fn arrange<'a>(
    captions: &'a [Caption],
    bounds: Bounds<Pixels>,
    window: &mut Window,
) -> Vec<Block<'a>> {
    let mut blocks = Vec::new();
    for caption in captions {
        let Some(rect) = caption.node.painted.get() else {
            continue;
        };
        let center = rect.center();
        let height = caption.lines.iter().fold(px(0.), |sum, _| sum + px(12.));
        let side_top = (center.y - height / 2.)
            .min(bounds.bottom() - height)
            .max(bounds.top());
        let (anchor, top, available) = match caption.node.side() {
            Side::Left => (
                rect.left() - px(6.),
                side_top,
                rect.left() - bounds.left() - px(6.),
            ),
            Side::Right => (
                rect.right() + px(6.),
                side_top,
                bounds.right() - rect.right() - px(6.),
            ),
            Side::Above => (
                center.x,
                rect.top() - height - px(2.),
                (center.x - bounds.left()).min(bounds.right() - center.x) * 2.,
            ),
        };
        let mut block = Block {
            caption,
            anchor,
            top,
            available,
            name_width: available,
            name: Bounds::default(),
            figures: Vec::new(),
        };
        let mut y = top;
        for (kind, text, ink) in &caption.lines {
            let width = shape(text, *ink, window).width().min(available);
            let line = Bounds::new(point(block.left(width), y), size(width, px(10.)));
            if *kind == "name" {
                block.name = line;
            } else {
                block.figures.push(line);
            }
            y += px(12.);
        }
        block.separate(&blocks, bounds.top());
        blocks.push(block);
    }
    for i in 0..blocks.len() {
        let block = &blocks[i];
        if matches!(block.caption.node.side(), Side::Above) {
            let width = blocks
                .iter()
                .enumerate()
                .filter(|(j, _)| i != *j)
                .fold(block.available, |limit, (_, other)| {
                    limit.min(block.space_beside(other))
                });
            blocks[i].name_width = width;
        }
    }
    blocks
}
