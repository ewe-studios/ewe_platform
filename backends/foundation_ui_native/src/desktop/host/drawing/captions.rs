//! Fit side columns to the measured text and keep each ribbon on its node.
use super::{
    drawing_tint, flow::Node, guide::Guides, project, DesktopNode, DrawingCommand, DrawingMark,
    Surface,
};
use gpui::{point, px, rgba, App, Bounds, Pixels, ShapedLine, TextAlign, TextRun, Window};
use DrawingCommand::{Close, Cubic, Line, Move};

struct Caption {
    id: String,
    node: Node,
    lines: Vec<(&'static str, String, u32)>,
}

pub(super) struct Labels {
    items: Vec<Caption>,
    #[cfg(feature = "desktop-headless-tests")]
    plot: String,
    #[cfg(feature = "desktop-headless-tests")]
    measured: super::PaintedPlots,
}

impl Labels {
    pub(super) fn new(
        node: &DesktopNode,
        surface: &Surface,
        dark: bool,
        guides: Option<&Guides>,
    ) -> Option<Self> {
        let ink = |key| drawing_tint(node, surface, dark, key);
        let amount = ink("flow-text-color")?;
        let muted = ink("flow-muted-color")?;
        let up = ink("flow-growth-color")?;
        let down = ink("flow-decline-color")?;
        let mut items = Vec::new();
        for datum in guides?.candidates.iter() {
            let Some(stage) = &datum.node else { continue };
            let Some(reading) = &stage.reading else {
                continue;
            };
            let mut lines = vec![("amount", reading.amount.clone(), amount)];
            if let Some(text) = &reading.change {
                lines.push((
                    "change",
                    text.clone(),
                    if text.starts_with('▲') { up } else { down },
                ));
            }
            lines.push(("name", reading.title.clone(), muted));
            items.push(Caption {
                id: datum.name.clone(),
                node: stage.clone(),
                lines,
            });
        }
        (!items.is_empty()).then(|| Self {
            items,
            #[cfg(feature = "desktop-headless-tests")]
            plot: node.name().unwrap_or_default().to_owned(),
            #[cfg(feature = "desktop-headless-tests")]
            measured: surface.painted_plots.clone(),
        })
    }
    pub(super) fn layout(&self, bounds: Bounds<Pixels>, window: &mut Window) -> Layout {
        let width = f32::from(bounds.size.width).max(1.);
        let cap = width * 0.2;
        let mut left = 0_f32;
        let mut right = 0_f32;
        for item in &self.items {
            let margin = match item.node.side() {
                Side::Left => &mut left,
                Side::Right => &mut right,
                Side::Above => continue,
            };
            for (_, text, ink) in &item.lines {
                let size = f32::from(shape(text, *ink, window).width());
                *margin = margin.max(size + 6.).min(cap);
            }
        }
        let mut layout = Layout::default();
        let node = (10. / width).min(0.6);
        let span = 1. - left / width - right / width - node;
        for item in &self.items {
            let start = item.node.start;
            let end = item.node.end;
            let x = left / width + (start[0] - 0.2) / 0.56 * span;
            // Reversing an addition can change the last bit of a coordinate.
            // Reuse the exact projected edge for each attached band.
            layout.edges.insert(start[0].to_bits(), x);
            layout.edges.insert(end[0].to_bits(), x + node);
            item.node.painted.set(Some(Bounds::from_corners(
                project(bounds, [x, start[1]]),
                project(bounds, [x + node, end[1]]),
            )));
        }
        layout
    }

    pub(super) fn paint_fading(
        &self,
        bounds: Bounds<Pixels>,
        clip: Option<gpui::ContentMask<Pixels>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let width = clip.map_or(bounds.size.width, |mask| mask.bounds.size.width);
        // Only the ribbons and nodes use the reveal mask. All captions fade together.
        self.paint(bounds, width, window, cx);
    }

    fn paint(
        &self,
        bounds: Bounds<Pixels>,
        paint_width: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) {
        let opacity = f32::from(paint_width) / f32::from(bounds.size.width).max(f32::EPSILON);
        for item in &self.items {
            let Some(rect) = item.node.painted.get() else {
                continue;
            };
            let center = rect.center();
            let gap = px(6.);
            let side = item.node.side();
            let available = match side {
                Side::Left => rect.left() - bounds.left() - gap,
                Side::Right => bounds.right() - rect.right() - gap,
                Side::Above => (center.x - bounds.left()).min(bounds.right() - center.x) * 2.,
            };
            let height = item.lines.iter().fold(px(0.), |sum, _| sum + px(12.));
            let mut y = match side {
                Side::Above => rect.top() - height - px(2.),
                _ => (center.y - height / 2.)
                    .min(bounds.bottom() - height)
                    .max(bounds.top()),
            };
            for (kind, text, ink) in &item.lines {
                let color = if opacity >= 1. {
                    *ink
                } else {
                    u32::from(rgba(*ink).opacity(opacity))
                };
                let Some((actual, line)) = fitted(text, color, available, window) else {
                    continue;
                };
                #[cfg(not(feature = "desktop-headless-tests"))]
                let _ = (kind, actual);
                let x = match side {
                    Side::Left => rect.left() - gap - line.width(),
                    Side::Right => rect.right() + gap,
                    Side::Above => center.x - line.width() / 2.,
                };
                let origin = point(x, y);
                y += px(12.);
                if let Err(error) = line.paint(origin, px(10.), TextAlign::Left, None, window, cx) {
                    tracing::warn!(stage=%item.id,%error,"Cannot paint flow label");
                    continue;
                }
                #[cfg(feature = "desktop-headless-tests")]
                self.measured.borrow_mut().insert(
                    (self.plot.clone(), format!("{}-{kind}", item.id)),
                    super::PaintedMark {
                        stroke: gpui::Pixels::default(),
                        gradient: None,
                        points: vec![
                            origin,
                            point(x + line.width(), origin.y),
                            point(x + line.width(), origin.y + px(10.)),
                        ],
                        color: Some(color),
                        tooltip: Some(actual),
                        paint_width,
                    },
                );
            }
        }
    }
}

pub(super) enum Side {
    Left,
    Right,
    Above,
}

fn fitted(
    text: &str,
    ink: u32,
    width: Pixels,
    window: &mut Window,
) -> Option<(String, ShapedLine)> {
    let mut prefix = text;
    loop {
        let actual = if prefix == text {
            text.to_owned()
        } else {
            format!("{prefix}…")
        };
        let line = shape(&actual, ink, window);
        if line.width() <= width {
            return Some((actual, line));
        }
        let (last, _) = prefix.char_indices().next_back()?;
        prefix = &prefix[..last];
    }
}
fn shape(text: &str, ink: u32, window: &mut Window) -> ShapedLine {
    let run = TextRun {
        len: text.len(),
        font: window.text_style().font(),
        color: rgba(ink).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(text.to_owned().into(), px(10.), &[run], None)
}

#[derive(Default)]
pub(super) struct Layout {
    edges: std::collections::BTreeMap<u32, f32>,
}
impl Layout {
    fn x(&self, at: f32) -> f32 {
        self.edges.get(&at.to_bits()).copied().unwrap_or(at)
    }
    pub(super) fn place(&self, mark: &mut DrawingMark) {
        match mark.commands.as_mut_slice() {
            [Move(a), Line(b), Line(c), Line(d), Close] => {
                a[0] = self.x(a[0]);
                d[0] = a[0];
                b[0] = self.x(b[0]);
                c[0] = b[0];
            }
            [Move(source_top), Cubic(first, second, target_top), Line(target_bottom), Cubic(third, fourth, source_bottom), Close] =>
            {
                source_top[0] = self.x(source_top[0]);
                source_bottom[0] = source_top[0];
                target_top[0] = self.x(target_top[0]);
                target_bottom[0] = target_top[0];
                let mid = source_top[0].midpoint(target_top[0]);
                for control in [first, second, third, fourth] {
                    control[0] = mid;
                }
            }
            _ => {}
        }
    }
}
