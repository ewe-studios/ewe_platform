use crate::clipboard::protocol::{Action, Driver, Input, Layout, Paint, Reading};
use foundation_ui_native::desktop::{HeadlessDesktop, px, size};
use gpui::{Bounds, Pixels};
pub(in crate::clipboard) struct Desktop(HeadlessDesktop);
const FIELD: &str = "clipboard-input";
const LABEL: &str = "clipboard-default-label";
const FIRST: &str = "clipboard-default-icon";
const SECOND: &str = "clipboard-suffix-icon";
const DEFAULT: &str = "clipboard-default-copy";
const SUFFIX: &str = "clipboard-copy";
impl Desktop {
    pub(in crate::clipboard) async fn open(server: bool) -> Self {
        let mut catalog = crate::simulated_owned_outcomes::FrameCatalog::setup(server).await;
        catalog.tap("gallery-category").await;
        catalog.tap("category-messages").await;
        let (view, core) = catalog.into_view();
        let mut app = HeadlessDesktop::open_with_launch(
            view,
            Some(core),
            size(px(1141.), px(1399.)),
            crate::native_theme().unwrap(),
            &crate::launch_assets(),
            !server,
        );
        app.redraw();
        Self(app)
    }
    fn bounds(&self, name: &str) -> Bounds<Pixels> {
        self.0
            .named_bounds(name)
            .unwrap_or_else(|| panic!("Measure {name}"))
    }
    fn click(&mut self, name: &str) {
        let p = self.bounds(name).center();
        self.0.pointer_click(p);
        self.0.redraw();
    }
    fn replace(&mut self, name: &str, text: &str) {
        let old = self.0.named_value(name).expect("Read field");
        if self.0.focus_named(name) {
            let mut keys = Vec::with_capacity(1 + old.chars().count());
            keys.push("end");
            keys.extend(std::iter::repeat_n("backspace", old.chars().count()));
            self.0.press_keys(&keys);
            crate::type_into(&mut self.0, name, text);
            self.0.redraw();
        }
    }
}
impl Driver for Desktop {
    fn seed(&mut self, text: &str) {
        self.0.seed_clipboard(text);
    }
    fn search(&mut self) {
        crate::type_into(&mut self.0, "component-search", "clipboard");
        self.0.redraw();
    }
    fn open_card(&mut self) {
        self.click("Clipboard");
    }
    fn edit(&mut self, text: &str) {
        self.replace(FIELD, text);
    }
    fn append_to_preview(&mut self, text: &str) {
        crate::type_into(&mut self.0, "gallery-clipboard-input", text);
        self.0.redraw();
    }
    fn activate(&mut self, action: Action, by: Input) {
        let id = match action {
            Action::Default => DEFAULT,
            Action::Suffix => SUFFIX,
            Action::PreviewCopy => "gallery-clipboard-copy",
            Action::PreviewReset => "gallery-clipboard-reset",
        };
        match by {
            Input::Pointer => self.click(id),
            Input::Enter => {
                if self.0.enter_named(id) {
                    self.0.redraw();
                }
            }
        }
    }
    fn advance(&mut self, ms: u64) {
        self.0
            .advance_animation(std::time::Duration::from_millis(ms));
    }
    fn narrow(&mut self) {
        self.0.resize(size(px(390.), px(900.)));
        self.0.redraw();
    }
    fn read(&mut self) -> Reading {
        let tree: serde_json::Value = serde_json::from_str(
            &self
                .0
                .current_accessibility_tree()
                .expect("Read accessibility"),
        )
        .expect("Decode tree");
        let mut notices = Vec::new();
        let mut controls = Vec::new();
        for node in tree["nodes"].as_object().expect("Read nodes").values() {
            let aria = &node["aria"];
            if let Some(label) = aria["label"].as_str() {
                if label.starts_with("Copied value: ") {
                    notices.push(label.to_owned());
                }
                if aria["role"] == "Button" && label.starts_with("Copy") {
                    controls.push(label.to_owned());
                }
            }
        }
        controls.sort();
        Reading {
            text: self.0.clipboard_text(),
            writes: self.0.clipboard_write_count(),
            requests: self.0.clipboard_request_count(),
            field: self.0.named_value(FIELD),
            icons: [FIRST, SECOND].map(|name| self.0.image_source(name)),
            notices,
            controls,
            confirmation: self.0.named_text("clipboard-confirmation"),
            preview: self.0.named_value("gallery-clipboard-input"),
            status: self.0.named_text("gallery-clipboard-confirmation"),
            reset: self.0.named_bounds("clipboard-reset").is_some(),
        }
    }
    fn layout(&mut self) -> Layout {
        let bounds = |name| self.bounds(name);
        let first = bounds("clipboard-default-frame");
        let second = bounds("clipboard-input-frame");
        let button = bounds(DEFAULT);
        let label = bounds(LABEL);
        let leading = bounds(FIRST);
        let trailing = bounds(SECOND);
        let field = bounds(FIELD);
        let suffix = bounds(SUFFIX);
        let labels = [
            "panel-title",
            "panel-description",
            "clipboard-default-title",
            "clipboard-default-description",
            LABEL,
            "clipboard-input-title",
            "clipboard-input-description",
        ];
        let rows = labels
            .into_iter()
            .chain([FIELD])
            .map(|name| {
                let row = bounds(name);
                (row.top().into(), row.bottom().into())
            })
            .collect();
        let insets = labels
            .into_iter()
            .filter(|n| *n != LABEL)
            .map(|n| (bounds(n).left() - first.left()).abs().into())
            .collect();
        let panel = bounds("panel-content");
        Layout {
            rows,
            insets,
            frames: [first, second].map(|row| {
                (
                    row.left().into(),
                    row.top().into(),
                    row.size.width.into(),
                    row.size.height.into(),
                )
            }),
            frame_gap: (second.top() - first.bottom()).into(),
            centers: [(button, first), (field, second)].map(|(control, frame)| {
                (
                    (control.center().x - frame.center().x).abs().into(),
                    (control.center().y - frame.center().y).abs().into(),
                )
            }),
            field_size: (field.size.width.into(), field.size.height.into()),
            field_gap: (second.size.height - field.size.height).into(),
            icon_sizes: [leading, trailing]
                .map(|control| (control.size.width.into(), control.size.height.into())),
            anchors: [label, leading, trailing]
                .map(|control| (control.left().into(), control.top().into())),
            spacing: [
                leading.left() - button.left(),
                label.left() - leading.right(),
                button.right() - label.right(),
            ]
            .map(f32::from),
            suffix_gaps: [
                field.right() - suffix.right(),
                suffix.left() - field.center().x,
                trailing.left() - suffix.left(),
                suffix.right() - trailing.right(),
            ]
            .map(f32::from),
            vertical: [
                (leading.center().y - label.center().y).abs(),
                (trailing.center().y - field.center().y).abs(),
            ]
            .map(f32::from),
            suffix_inset: (field.right() - trailing.center().x).into(),
            clearance: [
                field.left() - second.left(),
                second.right() - field.right(),
                second.left() - panel.left(),
                panel.right() - second.right(),
            ]
            .map(f32::from),
            labels: labels
                .into_iter()
                .map(|name| {
                    self.0
                        .named_text(name)
                        .unwrap_or_else(|| panic!("Read {name}"))
                })
                .collect(),
        }
    }
    fn paint(&mut self) -> Paint {
        let scale = self.0.scale_factor();
        let bounds = self.bounds(FIELD).scale(scale);
        let quads = self.0.painted_quads();
        let layers = quads.iter().filter(|q| q.bounds == bounds);
        let fill = layers
            .clone()
            .rev()
            .find(|q| !q.background.is_transparent())
            .expect("Read field fill");
        let outline = layers
            .rev()
            .find(|q| q.border_color.a > 0. && q.border_widths.top.0 > 0.)
            .expect("Read outline");
        let corners = [fill, outline]
            .map(|q| {
                let r = &q.corner_radii;
                [r.top_left, r.top_right, r.bottom_left, r.bottom_right].map(|v| v.0 / scale)
            })
            .to_vec();
        let b = &outline.border_widths;
        let widths = [b.top, b.right, b.bottom, b.left].map(|v| v.0 / scale);
        let white: gpui::Rgba = fill.background.as_solid().expect("Read solid fill").into();
        let gray: gpui::Rgba = outline.border_color.into();
        Paint {
            corners,
            widths,
            white: [white.r, white.g, white.b, white.a],
            outline: [gray.r, gray.g, gray.b, gray.a],
        }
    }
}
