//! Paint tracked text outlines, change strips and line icons.
use gpui::{
    canvas, fill, outline, point, px, rgb, size, AnyElement, Bounds, IntoElement, PathBuilder,
    Styled, TextLayout,
};
use std::ops::Range;

pub(super) struct Marks<'a>(Vec<(&'a str, Range<usize>)>);

impl<'a> Marks<'a> {
    pub(super) fn read(classes: &'a str, text: &str) -> Self {
        Self(
            classes
                .split_ascii_whitespace()
                .filter_map(|class| {
                    let mut fields = class.strip_prefix("editor-mark-")?.split('-');
                    let role = fields.next()?;
                    let range = fields.next()?.parse().ok()?..fields.next()?.parse().ok()?;
                    (!text.get(range.clone())?.is_empty()).then_some((role, range))
                })
                .collect(),
        )
    }

    pub(super) fn row(
        &self,
        start: usize,
        end: usize,
        dark: bool,
        layout: TextLayout,
    ) -> (Option<gpui::Rgba>, Option<AnyElement>) {
        let mut icon = None;
        let mut strip = None;
        let mut frame = None;
        let green = rgb(if dark { 0x0077_d693 } else { 0x0000_c950 });
        let red = rgb(if dark { 0x00ff_8c90 } else { 0x00ff_2c35 });
        for (role, range) in &self.0 {
            if *role == "frame" {
                frame = super::relative_range(range, start, end);
            }
            if !(start..=end).contains(&range.start) {
                continue;
            }
            match *role {
                "plus" => icon = Some((Icon::Plus, green)),
                "minus" => icon = Some((Icon::Minus, red)),
                "star" => {
                    icon = Some((
                        Icon::Star,
                        rgb(if dark { 0x006a_e4ff } else { 0x0000_b8ee }),
                    ));
                }
                "italic" => {
                    strip = Some((rgb(if dark { 0x00ff_d681 } else { 0x00f3_9a00 }), false));
                }
                "underline" => strip = Some((green, false)),
                "fill" => strip = Some((red, true)),
                _ => {}
            }
        }
        let tint = icon.and_then(|(kind, mut color)| {
            color.a = 0.12;
            (!matches!(kind, Icon::Star)).then_some(color)
        });
        if icon.is_none() && strip.is_none() && frame.is_none() {
            return (None, None);
        }
        let overlay = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                if let Some((color, deletion)) = strip {
                    paint_strip(bounds, color, deletion, window);
                }
                if let Some((kind, color)) = icon {
                    paint_icon(bounds, kind, color, window);
                }
                if let Some(range) = &frame {
                    if let (Some(left), Some(right)) = (
                        layout.position_for_index(range.start),
                        layout.position_for_index(range.end),
                    ) {
                        let rect = Bounds::new(left, size(right.x - left.x, layout.line_height()));
                        window.paint_quad(outline(
                            rect,
                            rgb(if dark { 0x00ee_eeee } else { 0x0025_2525 }),
                            gpui::BorderStyle::default(),
                        ));
                    }
                }
            },
        )
        .absolute()
        .left_0()
        .top_0()
        .size_full()
        .into_any_element();
        (tint, Some(overlay))
    }
}

fn paint_icon(
    bounds: Bounds<gpui::Pixels>,
    kind: Icon,
    color: gpui::Rgba,
    window: &mut gpui::Window,
) {
    let at = |x: f32, y: f32| {
        bounds.origin
            + point(
                px(19. + (x - 12.) * 0.6),
                bounds.size.height / 2. + px((y - 12.) * 0.6),
            )
    };
    let mut path = match kind {
        Icon::Star => PathBuilder::fill(),
        _ => PathBuilder::stroke(px(1.2)),
    };
    if matches!(kind, Icon::Star) {
        path.move_to(at(12., 2.));
        for (x, y) in [
            (15.09, 8.26),
            (22., 9.27),
            (17., 14.14),
            (18.18, 21.02),
            (12., 17.77),
            (5.82, 21.02),
            (7., 14.14),
            (2., 9.27),
            (8.91, 8.26),
        ] {
            path.line_to(at(x, y));
        }
        path.close();
    } else {
        path.move_to(at(5., 12.));
        path.line_to(at(19., 12.));
        if matches!(kind, Icon::Plus) {
            path.move_to(at(12., 5.));
            path.line_to(at(12., 19.));
        }
    }
    match path.build() {
        Ok(path) => window.paint_path(path, color),
        Err(error) => tracing::warn!(%error,"Cannot draw editor icon"),
    }
}

fn paint_strip(
    bounds: Bounds<gpui::Pixels>,
    color: gpui::Rgba,
    deletion: bool,
    window: &mut gpui::Window,
) {
    let height = if deletion { px(6.) } else { bounds.size.height };
    let y = if deletion { -px(3.) } else { px(0.) };
    let mut track = color;
    track.a = 0.6;
    for (x, width, paint) in [(px(6.), 2., color), (bounds.size.width - px(4.), 4., track)] {
        window.paint_quad(fill(
            Bounds::new(bounds.origin + point(x, y), size(px(width), height)),
            paint,
        ));
    }
}
#[derive(Clone, Copy)]
enum Icon {
    Plus,
    Minus,
    Star,
}
