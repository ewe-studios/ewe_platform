//! Match a pointer to a flow node and shade ribbons attached to that node.
use super::{Bounds, DesktopNode, DrawingCommand, DrawingMark, Pixels, Point, Surface, project};
use DrawingCommand::{Close, Cubic, Line, Move};
use gpui::{Div, FontWeight, ParentElement, Styled, div, px, rgba};

use super::captions::Side;
use std::{cell::Cell, collections::BTreeMap, rc::Rc};

#[derive(Clone)]
pub(super) struct Reading {
    pub(super) title: String,
    pub(super) amount: String,
    pub(super) change: Option<String>,
}

#[derive(Clone)]
pub(super) struct Node {
    pub(super) start: [f32; 2],
    pub(super) reading: Option<Reading>,
    pub(super) painted: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub(super) end: [f32; 2],
}

impl Node {
    pub(super) fn read(mark: &DrawingMark, labels: &BTreeMap<&str, &str>) -> Option<Self> {
        let [Move(start), Line(_), Line(end), Line(_), Close] = mark.commands.as_slice() else {
            return None;
        };
        let text = |suffix| {
            labels
                .get(format!("{}-{suffix}", mark.name).as_str())
                .map(|s| (*s).to_owned())
        };
        Some(Self {
            reading: text("amount").map(|amount| Reading {
                title: labels[mark.name.as_str()].to_owned(),
                amount,
                change: text("change"),
            }),
            painted: Rc::default(),
            start: *start,
            end: *end,
        })
    }
    pub(super) fn side(&self) -> Side {
        if self.start[0] <= 0.2 {
            Side::Left
        } else if self.end[0] >= 0.79999 {
            Side::Right
        } else {
            Side::Above
        }
    }
    pub(super) fn contains(&self, bounds: Bounds<Pixels>, point: Point<Pixels>) -> bool {
        self.painted
            .get()
            .unwrap_or_else(|| {
                Bounds::from_corners(project(bounds, self.start), project(bounds, self.end))
            })
            .contains(&point)
    }
    fn touches(&self, x: f32, y: f32) -> bool {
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
            super::super::style::int(node, &surface.utilities, key, dark)
                .and_then(|value| u8::try_from(value).ok())
        };
        Some(Self {
            selected: selected.and_then(|datum| datum.node.clone()),
            normal: alpha(foundation_theme::compiled::KnownProp::RibbonAlpha)?,
            faded: alpha(foundation_theme::compiled::KnownProp::RibbonFadedAlpha)?,
        })
    }

    pub(super) fn tint(&self, mark: &DrawingMark, marks: &[DrawingMark]) -> Option<super::Brush> {
        let [
            Move([x0, y0]),
            Cubic(_, _, [x1, y1]),
            Line([_, y2]),
            Cubic(_, _, [_, y3]),
            Close,
        ] = mark.commands.as_slice()
        else {
            return None;
        };
        let connected = self.selected.as_ref().is_none_or(|node| {
            node.touches(*x0, y0.midpoint(*y3)) || node.touches(*x1, y1.midpoint(*y2))
        });
        let alpha = if connected { self.normal } else { self.faded };
        let ink = |color: u32| (color & 0xffff_ff00) | u32::from(alpha);
        let start = ink(mark.color);
        let center = y1.midpoint(*y2);
        // Use the same edge and midpoint that attach the band to its destination.
        let end = marks.iter().find_map(|target| {
            let [
                Move([left, top]),
                Line(_),
                Line([_, bottom]),
                Line(_),
                Close,
            ] = target.commands.as_slice()
            else {
                return None;
            };
            ((left - x1).abs() < f32::EPSILON && (*top..=*bottom).contains(&center))
                .then(|| ink(target.color))
        });
        Some(match end {
            Some(end) => super::Brush::gradient(start, end, 90.),
            None => super::Brush::solid(start),
        })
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
