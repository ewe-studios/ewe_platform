//! Translate Editor actions into real desktop events.
use super::protocol::{Paint, Panel, Rect, Tab};
use crate::simulated_owned_outcomes::FrameCatalog;
use foundation_ui_native::desktop::{px, size, DesktopNode, HeadlessDesktop};

pub(super) struct Desktop(HeadlessDesktop);
fn name(item: &str) -> String {
    format!("editor-{item}")
}
fn field(tab: Tab) -> &'static str {
    match tab {
        Tab::Code => "editor-content",
        Tab::Decorations => "editor-decoration-content",
        Tab::Completions => "editor-completion-content",
    }
}
impl Desktop {
    pub(super) async fn open(server: bool, width: f32) -> Self {
        let mut d = crate::explorer(server).await;
        d.resize(size(px(width), px(1399.)));
        assert!(d.enter_named("catalog-components"));
        assert!(d.enter_named("Editor"));
        d.redraw();
        Self(d)
    }
}
impl Panel for Desktop {
    fn activate(&mut self, item: &str) {
        assert!(self.0.enter_named(&name(item)), "Activate {item}");
        self.0.redraw();
    }
    fn toggle_fold(&mut self, line: usize) -> (String, bool) {
        let item = format!("fold-{}", line - 1);
        let source = self.draft(Tab::Code);
        let offset = source
            .split_inclusive('\n')
            .take(line - 1)
            .map(str::len)
            .sum();
        let mut gutter = self
            .0
            .editor_position(field(Tab::Code), offset)
            .expect("Locate line start");
        gutter.x -= px(7.);
        self.0.pointer_press(gutter);
        self.0.pointer_release(gutter);
        self.0.redraw();
        let next = self.label(&item);
        let selected = self.checked(&item).expect("Read fold state");
        (next, selected)
    }
    fn click_word(&mut self, word: &str) {
        let point = self
            .0
            .named_bounds(&name(&format!("complete-{word}")))
            .expect("Measure suggestion")
            .center();
        self.0.pointer_press(point);
        self.0.pointer_release(point);
        self.0.redraw();
    }
    fn draft(&self, tab: Tab) -> String {
        self.0
            .draft_value(field(tab))
            .unwrap_or_else(|| panic!("Read {tab:?}"))
    }
    fn paint(&mut self) -> Vec<Paint> {
        let scale = self.0.scale_factor();
        self.0
            .painted_quads()
            .into_iter()
            .filter_map(|q| {
                let color: gpui::Rgba = q.background.as_solid()?.into();
                let bounds = q.bounds.intersect(&q.content_mask.bounds);
                Some(Paint {
                    rect: Rect {
                        left: bounds.left().0 / scale,
                        right: bounds.right().0 / scale,
                        top: bounds.top().0 / scale,
                        bottom: bounds.bottom().0 / scale,
                    },
                    rgb: [color.r, color.g, color.b].map(|channel| {
                        num_traits::ToPrimitive::to_u8(&(channel * 255.).round())
                            .expect("Color channel fits in a byte")
                    }),
                    alpha: color.a,
                })
            })
            .collect()
    }
    fn position(&self, offset: usize) -> (f32, f32) {
        let point = self
            .0
            .editor_position(field(Tab::Decorations), offset)
            .expect("Locate marked text");
        (point.x.into(), point.y.into())
    }
    fn focus(&mut self, tab: Tab) {
        assert!(self.0.focus_named(field(tab)), "Focus {tab:?}");
    }
    fn key(&mut self, key: &str) {
        let modifier = if cfg!(target_os = "macos") {
            "cmd"
        } else {
            "ctrl"
        };
        match key {
            "all" => self.0.press_key(&format!("{modifier}-a")),
            "copy" => self.0.press_key(&format!("{modifier}-c")),
            "paste" => self.0.press_key(&format!("{modifier}-v")),
            "undo" => self.0.press_key(&format!("{modifier}-z")),
            "redo" => self.0.press_key(if cfg!(target_os = "macos") {
                "cmd-shift-z"
            } else {
                "ctrl-y"
            }),
            "find" => self.0.press_key(&format!("{modifier}-f")),
            " " => self.0.press_key("space"),
            _ => self.0.press_key(key),
        }
    }
    fn copy(&mut self) -> String {
        self.key("copy");
        self.0.clipboard_text().expect("Copy selection")
    }
    fn label(&mut self, item: &str) -> String {
        self.0
            .named_text(&name(item))
            .unwrap_or_else(|| panic!("Read {item}"))
    }
    fn checked(&self, item: &str) -> Option<bool> {
        self.0.selected_flag(&name(item))
    }
    fn bounds(&self, item: &str) -> Rect {
        let b = self
            .0
            .named_bounds(&name(item))
            .unwrap_or_else(|| panic!("Measure {item}"));
        Rect {
            left: b.left().into(),
            right: b.right().into(),
            top: b.top().into(),
            bottom: b.bottom().into(),
        }
    }
    fn suggestions(&mut self) -> Vec<(String, Rect)> {
        let mut items = Vec::new();
        for word in [
            "flag",
            "profile",
            "file_loader",
            "fallback",
            "dialog_log",
            "catalog",
        ] {
            let id = format!("complete-{word}");
            if let Some(text) = self.0.named_text(&name(&id)) {
                items.push((text, self.bounds(&id)));
            }
        }
        items.sort_by(|a, b| a.1.top.total_cmp(&b.1.top));
        items
    }
    fn accessible(&self) -> String {
        self.0
            .current_accessibility_tree()
            .expect("Read Editor accessibility tree")
    }
}

pub(super) async fn menu(server: bool) -> Vec<String> {
    fn visit(n: &DesktopNode, out: &mut Vec<String>) {
        if let Some(s) = n.text() {
            out.push(s.to_owned());
        }
        for child in n.children() {
            visit(child, out);
        }
    }
    let mut frame = FrameCatalog::setup(server).await;
    frame.tap("Editor").await;
    frame.tap("editor-options").await;
    let mut out = Vec::new();
    visit(frame.node("editor-menu").expect("Read Options"), &mut out);
    out
}
