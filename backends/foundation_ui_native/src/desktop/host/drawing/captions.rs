//! Fit side columns to the measured text and keep each ribbon on its node.
mod placement;

use super::{
    DesktopNode, DrawingCommand, DrawingMark, Surface, drawing_tint, flow::Node, guide::Guides,
    project,
};
use DrawingCommand::{Close, Cubic, Line, Move};
use gpui::{App, Bounds, Pixels, ShapedLine, TextAlign, TextRun, Window, point, px, rgba};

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
        use foundation_theme::compiled::KnownProp;
        let ink = |key| drawing_tint(node, surface, dark, key);
        let amount = ink(KnownProp::FlowTextColor)?;
        let muted = ink(KnownProp::FlowMutedColor)?;
        let up = ink(KnownProp::FlowGrowthColor)?;
        let down = ink(KnownProp::FlowDeclineColor)?;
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
        #[cfg_attr(
            not(feature = "desktop-headless-tests"),
            expect(
                clippy::unnecessary_lazy_evaluations,
                reason = "Headless tests allocate plot name and clone painted_plots inside closure"
            )
        )]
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
        for block in placement::arrange(&self.items, bounds, window) {
            let item = block.caption;
            let mut y = block.top;
            for (kind, text, ink) in &item.lines {
                let available = if *kind == "name" {
                    block.name_width
                } else {
                    block.available
                };
                let color = if opacity >= 1. {
                    *ink
                } else {
                    u32::from(rgba(*ink).opacity(opacity))
                };
                let (actual, line) = if *kind == "name" {
                    let Some(label) = fitted(text, color, available, window) else {
                        continue;
                    };
                    label
                } else {
                    (text.clone(), figure(text, color, available, window))
                };
                #[cfg(not(feature = "desktop-headless-tests"))]
                let _ = actual;
                let x = block.left(line.width());
                let origin = point(x, y);
                y += px(12.);
                if let Err(error) =
                    line.paint(origin, line.font_size, TextAlign::Left, None, window, cx)
                {
                    tracing::warn!(stage=%item.id,%error,"Cannot paint flow label");
                    #[cfg(feature = "desktop-headless-tests")]
                    continue;
                }
                #[cfg(feature = "desktop-headless-tests")]
                self.measured.borrow_mut().insert(
                    (self.plot.clone(), format!("{}-{kind}", item.id)),
                    super::PaintedMark {
                        stroke: gpui::Pixels::default(),
                        gradient: None,
                        points: caption_points(origin, &line, *kind == "change"),
                        color: Some(color),
                        tooltip: Some(actual),
                        paint_width,
                    },
                );
            }
        }
    }
}

#[cfg(feature = "desktop-headless-tests")]
fn caption_points(
    origin: gpui::Point<Pixels>,
    line: &ShapedLine,
    change: bool,
) -> Vec<gpui::Point<Pixels>> {
    let end = origin.x + line.width();
    let mut points = vec![
        origin,
        point(end, origin.y),
        point(end, origin.y + line.font_size),
    ];
    if let (true, Some(space)) = (change, line.text.find(' ')) {
        points.push(point(origin.x + line.x_for_index(space), origin.y));
        points.push(point(origin.x + line.x_for_index(space + 1), origin.y));
    }
    points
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
// Only a numeric line may change size. Keep the same row pitch and all digits.
fn figure(text: &str, ink: u32, available: Pixels, window: &mut Window) -> ShapedLine {
    let natural = shape(text, ink, window);
    if natural.width() <= available + px(0.001) {
        return natural;
    }
    // Start with the proportional estimate in hundredths of a point. Test the
    // adjacent size first. Only rounded advances need a wider search.
    let mut low = 800_f32;
    let mut high = 999_f32;
    let mut probe = (1000. * f32::from(available) / f32::from(natural.width()))
        .floor()
        .clamp(low, high);
    let mut best = None;
    let mut first = true;
    while low <= high {
        let line = shape_at(text, ink, px(probe / 100.), window);
        let fits = line.width() <= available + px(0.001);
        if fits {
            best = Some(line);
            low = probe + 1.;
        } else {
            high = probe - 1.;
        }
        probe = match (first, fits) {
            (true, true) => low,
            (true, false) => high,
            _ => low.midpoint(high).floor(),
        };
        first = false;
    }
    best.unwrap_or_else(|| fit_separator(shape_at(text, ink, px(8.), window), available))
}

// Keep the cached layout unchanged. Move the signed value as a unit, preserving
// glyph identities and every advance except the space following the arrow.
fn fit_separator(mut line: ShapedLine, available: Pixels) -> ShapedLine {
    let Some(space) = line.text.find(' ') else {
        return line;
    };
    let gap = line.x_for_index(space + 1) - line.x_for_index(space);
    let excess = line.width() - available;
    let shift = excess.min(gap.max(px(0.)));
    if shift < excess {
        tracing::warn!(
            ?available,
            "The column cannot fit the numeric glyphs at eight points"
        );
    }
    let mut runs = line.runs.clone();
    for run in &mut runs {
        let mut glyphs = std::mem::take(&mut run.glyphs).into_vec();
        for glyph in &mut glyphs {
            if glyph.index > space {
                glyph.position.x -= shift;
            }
        }
        run.glyphs = gpui::ShapedGlyphs::from_vec(glyphs);
    }
    *line = std::sync::Arc::new(gpui::LineLayout {
        font_size: line.font_size,
        width: line.width() - shift,
        ascent: line.ascent,
        descent: line.descent,
        runs,
        len: line.len(),
    });
    line
}

fn shape(text: &str, ink: u32, window: &mut Window) -> ShapedLine {
    shape_at(text, ink, px(10.), window)
}

fn shape_at(text: &str, ink: u32, font_size: Pixels, window: &mut Window) -> ShapedLine {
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
        .shape_line(text.to_owned().into(), font_size, &[run], None)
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
            [
                Move(source_top),
                Cubic(first, second, target_top),
                Line(target_bottom),
                Cubic(third, fourth, source_bottom),
                Close,
            ] => {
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
