//! Read the measured faces and their final paint from the same frame.
use super::super::protocol::{Face, Pair, Popup};
use super::{Desktop, Page};
use gpui::Quad;

impl Desktop {
    fn text(&mut self, key: &str) -> String {
        self.host.named_text(key).unwrap_or_default()
    }
    fn face(&mut self, key: &str, paint: &[Quad]) -> Face {
        let Some(area) = self.host.named_bounds(key) else {
            return Face::default();
        };
        let scale = self.host.scale_factor();
        let mut face = Face {
            text: self.text(key),
            right: area.right().into(),
            bottom: area.bottom().into(),
            center_x: area.center().x.into(),
            center_y: area.center().y.into(),
            left: area.left().into(),
            top: area.top().into(),
            width: area.size.width.into(),
            height: area.size.height.into(),
            enabled: self.host.named_enabled(key),
            selected: self.host.selected_flag(key),
            padding: self.host.named_horizontal_padding(key).map(f32::from),
            ..Face::default()
        };
        for quad in paint.iter().filter(|q| q.bounds == area.scale(scale)) {
            if let Some(fill) = quad.background.as_solid().filter(|v| v.a > 0.) {
                let color: gpui::Rgba = fill.into();
                face.fill = Some(u32::from(color));
            }
            if quad.border_color.a > 0. {
                let b = quad.border_widths;
                face.border = [b.left, b.top, b.right, b.bottom].map(|v| v.0 / scale);
            }
        }
        face
    }
    fn pair(&mut self, name: &str, paint: &[Quad]) -> Pair {
        let mut part = |key: &str| self.face(&format!("dropdown-{name}-{key}"), paint);
        let primary = part("primary");
        let arrow = part("arrow");
        Pair {
            midpoint: f32::midpoint(primary.left, arrow.right),
            width: primary.width + arrow.width,
            heading: part("heading"),
            frame: part("frame"),
            primary,
            arrow,
            caret: part("chevron"),
            icon: self.host.image_source(&format!("dropdown-{name}-chevron")),
        }
    }
    fn menu(&mut self, name: &str, paint: &[Quad]) -> Option<Popup> {
        let id = format!("dropdown-{name}-menu");
        let scale = self.host.scale_factor();
        let area = self.host.named_bounds(&id)?.scale(scale);
        let shadows = self
            .host
            .painted_shadows()
            .into_iter()
            .filter(|layer| area.contains(&layer.shape_bounds.center()))
            .map(|s| {
                let shape = s.shape_bounds;
                [
                    (shape.center().y.0 - area.center().y.0) / scale,
                    s.blur_radius.0 / scale,
                    (shape.size.width.0 - area.size.width.0) / (2. * scale),
                    s.color.a,
                ]
            })
            .collect();
        let items = self
            .host
            .displayed_descendants(&id)
            .into_iter()
            .filter(|(key, _)| key.starts_with(&format!("dropdown-{name}-item-")))
            .map(|(key, _)| self.face(&key, paint))
            .collect();
        Some(Popup {
            frame: self.face(&id, paint),
            items,
            shadows,
        })
    }
    fn choices(&mut self, menu: &str, prefix: &str, paint: &[Quad]) -> Vec<(Face, Option<String>)> {
        self.host
            .displayed_descendants(menu)
            .into_iter()
            .filter(|(key, _)| key.starts_with(prefix))
            .map(|(key, _)| (self.face(&key, paint), self.host.named_menu_mark(&key)))
            .collect()
    }
    pub(super) fn snapshot(&mut self) -> Page {
        let paint = self.host.painted_quads();
        let names = ["export", "save", "recent"];
        Page {
            title: self.text("panel-title"),
            description: self.text("panel-description"),
            status: self.text("panel-status-name"),
            search: self
                .host
                .draft_value("panel-side-search")
                .unwrap_or_default(),
            highlighted: self.host.selected_flag("panel-side-DropdownButton"),
            alternative: self.host.named_text("panel-side-Button"),
            ghost: self.face("dropdown-recent-pair", &paint),
            size: self.face("dropdown-size", &paint),
            options: self.face("dropdown-options", &paint),
            prefix: self.text("dropdown-last-prefix"),
            last: self.text("dropdown-last"),
            pairs: names.map(|name| self.pair(name, &paint)),
            menus: names.map(|name| self.menu(name, &paint)),
            settings: self.choices("dropdown-options-menu", "dropdown-option-", &paint),
            sizes: self.choices("dropdown-size-menu", "dropdown-size-", &paint),
            focus: self.host.focused_name(),
            tip: self.host.named_text("dropdown-save-tip"),
            busy: names.map(|name| {
                self.host
                    .named_bounds(&format!("dropdown-{name}-loader"))
                    .is_some()
            }),
        }
    }
}
