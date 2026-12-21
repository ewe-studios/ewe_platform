//! Match a pointer to a flow node and shade ribbons attached to that node.
use super::{project, Bounds, DesktopNode, DrawingCommand, DrawingMark, Pixels, Point, Surface};
use gpui::{div, px, rgba, Div, FontWeight, ParentElement, Styled};
use DrawingCommand::{Close, Cubic, Line, Move};

#[derive(Clone, Copy)]
pub(super) struct Node {
    start: [f32; 2],
    end: [f32; 2],
}

impl Node {
    pub(super) fn read(mark: &DrawingMark) -> Option<Self> {
        let [Move(start), Line(_), Line(end), Line(_), Close] = mark.commands.as_slice() else {
            return None;
        };
        Some(Self {
            start: *start,
            end: *end,
        })
    }
    pub(super) fn contains(self, bounds: Bounds<Pixels>, point: Point<Pixels>) -> bool {
        Bounds::from_corners(project(bounds, self.start), project(bounds, self.end))
            .contains(&point)
    }
    fn touches(self, x: f32, y: f32) -> bool {
        (x - self.start[0]).abs().min((x - self.end[0]).abs()) < f32::EPSILON
            && (self.start[1]..=self.end[1]).contains(&y)
    }
}

pub(super) struct RibbonStyle {
    selected: Option<Node>,
    normal: u8,
    faded: u8,
}

impl RibbonStyle {
    pub(super) fn new(
        node: &DesktopNode,
        surface: &Surface,
        dark: bool,
        selected: Option<&super::guide::Datum>,
    ) -> Option<Self> {
        let alpha = |key| {
            super::super::style::value(node, &surface.utilities, key, dark)?
                .parse::<u8>()
                .ok()
        };
        Some(Self {
            selected: selected.and_then(|datum| datum.node),
            normal: alpha("ribbon-alpha")?,
            faded: alpha("ribbon-faded-alpha")?,
        })
    }

    pub(super) fn tint(&self, mark: &DrawingMark) -> Option<u32> {
        let [Move([x0, y0]), Cubic(_, _, [x1, y1]), Line([_, y2]), Cubic(_, _, [_, y3]), Close] =
            mark.commands.as_slice()
        else {
            return None;
        };
        let connected = self.selected.is_none_or(|node| {
            node.touches(*x0, y0.midpoint(*y3)) || node.touches(*x1, y1.midpoint(*y2))
        });
        let alpha = if connected { self.normal } else { self.faded };
        Some((mark.color & 0xffff_ff00) | u32::from(alpha))
    }
}

pub(super) fn panel(panel: Div, text: &str, ink: u32, location: [f32; 2]) -> Div {
    let panel = panel
        .flex()
        .flex_col()
        .gap_1()
        .shadow_sm()
        .text_size(px(12.));
    let panel = if location[0] < 0.5 {
        panel.right_1()
    } else {
        panel.left_1()
    };
    let panel = if location[1] < 0.5 {
        panel.bottom_1()
    } else {
        panel.top_1()
    };
    let (panel, reading) = if let Some((title, amount)) = text.split_once('\n') {
        (
            panel.child(div().font_weight(FontWeight::BOLD).child(title.to_owned())),
            amount,
        )
    } else {
        (panel, text)
    };
    panel.child(
        div()
            .flex()
            .gap_1()
            .items_center()
            .child(div().size(px(8.)).bg(rgba(ink)).rounded_sm())
            .child(reading.to_owned()),
    )
}
