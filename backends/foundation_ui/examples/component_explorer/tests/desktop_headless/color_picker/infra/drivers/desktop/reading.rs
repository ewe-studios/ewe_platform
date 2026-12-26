//! Capture text, final paint and layout from the same frame.
use super::{Desktop, HeadlessDesktop};
use crate::color_picker::protocol::{BoxReading, Field, Page, Popup, Section, Swatch};
use gpui::{Quad, px};
use num_traits::ToPrimitive;
struct Paint<'a> {
    host: &'a mut HeadlessDesktop,
    quads: Vec<Quad>,
    scale: f32,
}
fn id(part: &str) -> String {
    if part.starts_with("panel-") {
        part.into()
    } else {
        format!("color-picker-{part}")
    }
}
fn radii(q: &Quad, scale: f32) -> [f32; 4] {
    let r = &q.corner_radii;
    [r.top_left, r.top_right, r.bottom_left, r.bottom_right].map(|v| v.0 / scale)
}
fn is_border_strip(q: &Quad, bounds: gpui::Bounds<gpui::ScaledPixels>, scale: f32) -> bool {
    let mask = q.content_mask.bounds;
    let edge = gpui::ScaledPixels(scale * 2.0);
    (mask.size.width <= edge && mask.size.width < bounds.size.width)
        || (mask.size.height <= edge && mask.size.height < bounds.size.height)
}
impl Paint<'_> {
    fn shown(&self, part: &str) -> bool {
        self.host.named_bounds(&id(part)).is_some()
    }
    fn item(&mut self, part: &str) -> BoxReading {
        let name = id(part);
        let Some(b) = self.host.named_bounds(&name) else {
            return BoxReading::default();
        };
        let bounds = b.scale(self.scale);
        let mut item = BoxReading {
            width: b.size.width.into(),
            height: b.size.height.into(),
            left: b.left().into(),
            right: b.right().into(),
            top: b.top().into(),
            bottom: b.bottom().into(),
            center_x: b.center().x.into(),
            center_y: b.center().y.into(),
            visible: b.left() >= px(0.)
                && b.top() >= px(0.)
                && b.right() <= px(1141.)
                && b.bottom() <= px(1399.)
                && b.size.width > px(0.)
                && b.size.height > px(0.),
            text: self.host.named_text(&name),
            ..BoxReading::default()
        };
        for q in self.quads.iter().filter(|q| q.bounds == bounds) {
            // Skip border strip quads clipped to a thin edge smaller than the box interior.
            if !is_border_strip(q, bounds, self.scale) {
                if let Some(color) = q.background.as_solid().filter(|c| c.a > 0.) {
                    let color: gpui::Rgba = color.into();
                    let [r, g, b, a] = [color.r, color.g, color.b, color.a]
                        .map(|v| (v * 255.).round().to_u8().expect("Read channel"));
                    item.color = Some(if a == 255 {
                        format!("#{r:02X}{g:02X}{b:02X}")
                    } else {
                        format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
                    });
                    item.radii = radii(q, self.scale);
                }
            }
            let w = &q.border_widths;
            if q.border_color.a > 0.
                && [w.left, w.top, w.right, w.bottom] == [gpui::ScaledPixels(self.scale); 4]
            {
                item.framed = true;
                item.radii = radii(q, self.scale);
            }
        }
        item
    }
    fn field(&mut self, key: &str) -> Field {
        let swatch = self.item(&format!("{key}-swatch"));
        let text = self.item(&format!("{key}-value"));
        let caret = format!("{key}-caret");
        Field {
            frame: self.item(key),
            text_gap: text.left - swatch.right,
            swatch,
            text,
            caret: self.item(&caret),
            value: self.host.named_value(&id(key)),
            icon: self.host.image_source(&id(&caret)),
            clear: self.shown(&format!("{key}-clear")),
        }
    }
    fn section(&mut self, key: &str, child: &BoxReading) -> Section {
        let frame = self.item(&format!("{key}-frame"));
        Section {
            heading: self.item(&format!("{key}-heading")),
            description: self.item(&format!("{key}-description")),
            top_inset: child.top - frame.top,
            center_offset: child.center_x - frame.center_x,
            frame,
        }
    }
    fn palette(&mut self, prefix: &str) -> Vec<Swatch> {
        let mut origin = None;
        self.host
            .displayed_descendants("color-picker-popup")
            .into_iter()
            .filter_map(|(name, _)| {
                let key = name.strip_prefix("color-picker-")?;
                if !key.starts_with(prefix) {
                    return None;
                }
                let tile = self.item(key);
                let (x, y) = *origin.get_or_insert((tile.left, tile.top));
                Some(Swatch {
                    delta_x: tile.left - x,
                    delta_y: tile.top - y,
                    tile,
                })
            })
            .collect()
    }
    fn popup(&mut self) -> Popup {
        Popup {
            readings: [
                "hue-value",
                "saturation-value",
                "lightness-value",
                "alpha-value",
            ]
            .map(|s| self.item(s)),
            panel: self.item("popup"),
            palette: self.item("palette"),
            channels: self.item("hsla"),
            featured: self.palette("swatch-"),
            shades: self.palette("shade-"),
            sliders: [
                "hue-label",
                "saturation-label",
                "lightness-label",
                "alpha-label",
            ]
            .map(|s| self.item(s))
            .into(),
            draft: self.host.draft_value("color-picker-hex"),
            preview: self.item("preview"),
            editing: self.host.focused_name().as_deref() == Some("color-picker-hex"),
            input: self.shown("hex"),
        }
    }
    fn clip(&mut self, result: &BoxReading) -> [f32; 4] {
        let Some(bounds) = self.host.named_bounds("color-picker-selected-label") else {
            return [f32::NAN; 4];
        };
        // The footer glyphs retain the result frame's clip. Rounded quads split it into strips.
        self.host
            .painted_monochrome_sprites()
            .into_iter()
            .find(|glyph| bounds.scale(self.scale).contains(&glyph.bounds.center()))
            .map_or([f32::NAN; 4], |glyph| {
                let b = glyph.content_mask.bounds;
                [
                    b.left().0 / self.scale - result.left,
                    b.top().0 / self.scale - result.top,
                    result.right - b.right().0 / self.scale,
                    result.bottom - b.bottom().0 / self.scale,
                ]
            })
    }
}
impl Desktop {
    pub(super) fn snapshot(&mut self) -> Page {
        let mut p = Paint {
            scale: self.host.scale_factor(),
            quads: self.host.painted_quads(),
            host: &mut self.host,
        };
        let fields = [p.field("first"), p.field("second")];
        let card = p.item("card");
        let result = p.item("result");
        let label = p.item("accent-label");
        let help = p.item("accent-help");
        let sample = p.item("sample");
        let accent = p.item("accent");
        let theme = p.section("theme", &card);
        let select = p.section("select", &fields[0].frame);
        Page {
            matches: p
                .host
                .displayed_descendants("panel-side-scroll")
                .into_iter()
                .filter_map(|(name, _)| p.host.named_text(&name))
                .collect(),
            query: p
                .host
                .draft_value("panel-side-search")
                .or_else(|| p.host.named_value("panel-side-search")),
            status: p.host.named_text("panel-status-name"),
            selected: p.host.selected_flag("panel-side-ColorPicker"),
            title: p.item("panel-title"),
            description: p.item("panel-description"),
            size: p.item("size"),
            selected_label: p.item("selected-label"),
            selected_value: p.item("accent-value"),
            popup: p.popup(),
            dark: p.host.is_dark(),
            third: p.shown("third"),
            accent_caret: p.shown("accent-caret"),
            accent_offset: accent.center_y - label.top.midpoint(help.bottom),
            help_gap: help.top - label.bottom,
            accent_clearance: accent.left - label.right.max(help.right),
            section_gap: select.heading.top - theme.frame.bottom,
            field_gap: fields[1].frame.top - fields[0].frame.bottom,
            sample_insets: [
                sample.left - result.left,
                sample.top - result.top,
                result.right - sample.right,
            ],
            card_insets: [
                result.left - card.left,
                card.right - result.right,
                card.bottom - result.bottom,
                card.right - accent.right,
                result.top - help.bottom,
            ],
            text_inset: label.left - card.left,
            help_inset: help.left - card.left,
            lower_inset: select.frame.bottom - fields[1].frame.bottom,
            clip_insets: p.clip(&result),
            menu_marks: self.marks.clone(),
            theme,
            select,
            card,
            result,
            accent,
            label,
            help,
            sample,
            fields,
        }
    }
}
