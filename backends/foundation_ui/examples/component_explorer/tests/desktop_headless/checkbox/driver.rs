//! Use visible desktop input and capture plain observations.
use super::domain::*;
use gpui::{point, Bounds, Pixels};
impl Choice {
    fn id(self) -> &'static str {
        use Choice::*;
        match self {
            Updates => "checkbox-updates",
            Remember => "checkbox-remember",
            Bare => "checkbox-unlabelled",
            All => "checkbox-all",
            Readme => "checkbox-readme",
            Cargo => "checkbox-cargo",
            Main => "checkbox-main",
            Checked => "checkbox-disabled-on",
            Unchecked => "checkbox-disabled-off",
            Automatic => "checkbox-automatic",
            Notify => "checkbox-notify",
            Terms => "checkbox-terms",
        }
    }
}
impl Size {
    fn id(self) -> &'static str {
        match self {
            Self::XSmall => "checkbox-size-xsmall",
            Self::Small => "checkbox-size-small",
            Self::Medium => "checkbox-size-medium",
            Self::Large => "checkbox-size-large",
        }
    }
}
#[derive(Debug)]
pub(super) struct Value {
    pub label: Option<String>,
    pub checked: Option<bool>,
    pub disabled: Option<bool>,
}
#[derive(Debug)]
pub(super) struct Panel {
    pub closed: bool,
    pub title: Option<String>,
    pub values: [Value; 12],
    pub checks: Vec<(String, Option<State>)>,
    pub links: Vec<String>,
    pub requests: Vec<String>,
    pub size: Option<String>,
    pub help: Option<String>,
    pub terms: [Option<String>; 3],
    pub focused: Option<Choice>,
}
#[derive(Debug)]
pub(super) struct Row {
    pub label: Option<String>,
    pub selected: Option<bool>,
    pub symbol: Option<String>,
    pub y: f32,
}
#[derive(Debug)]
pub(super) struct PreviewState {
    pub total: Option<String>,
    pub search: Option<String>,
    pub card_focus: bool,
    pub values: [Option<bool>; 4],
    pub count: Option<String>,
    pub locked: Option<bool>,
    pub mixed: Option<State>,
}
#[derive(Debug)]
pub(super) struct Hit {
    pub visible: bool,
    pub reachable: bool,
    pub delivered: bool,
}
#[derive(Debug)]
pub(super) struct Layout {
    pub labels: Vec<(String, f32, f32, f32)>,
    pub frames: Vec<(f32, f32, f32, f32)>,
    pub boxes: [(f32, f32, f32, f32); 12],
    pub gaps: [f32; 2],
    pub centers: [f32; 5],
    pub folder: [(f32, f32); 3],
    pub label_gaps: [f32; 2],
    pub disjoint: bool,
    pub dark: bool,
}
#[derive(Debug)]
pub(super) struct Paint {
    pub side: f32,
    pub height: f32,
    pub borders: [f32; 4],
    pub corners: [f32; 4],
    pub icons: Vec<(f32, f32, f32, f32)>,
    pub fill: Option<u32>,
}
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
pub(super) struct Driver(HeadlessDesktop);
impl Driver {
    pub(super) async fn open(server: bool) -> Self {
        let mut catalog = crate::simulated_owned_outcomes::FrameCatalog::setup(server).await;
        catalog.tap("gallery-category").await;
        catalog.tap("category-settings").await;
        let (view, core) = catalog.into_view();
        let mut app = HeadlessDesktop::open_with_launch_and_platform_text(
            view,
            Some(core),
            size(px(1141.), px(1399.)),
            crate::native_theme().unwrap(),
            &crate::launch_assets(),
            !server,
        );
        app.set_reduce_motion(true);
        app.redraw();
        Self(app)
    }
    pub(super) fn open_card(&mut self) -> Hit {
        self.click("component-results-scroll", "Checkbox", false)
    }
    fn reveal(&mut self, pane: &str, id: &str) -> (Bounds<Pixels>, Bounds<Pixels>) {
        let area = self.bounds(pane);
        let b = self.bounds(id);
        if b.top() < area.top() || b.bottom() > area.bottom() {
            self.0.scroll_event(gpui::ScrollEvent {
                position: area.center(),
                delta: gpui::ScrollDelta::Pixels(point(px(0.), area.center().y - b.center().y)),
                touch_phase: gpui::TouchPhase::Moved,
                ..Default::default()
            });
            self.0.redraw();
        }
        (area, self.bounds(id))
    }
    fn bounds(&self, id: &str) -> Bounds<Pixels> {
        self.0
            .named_bounds(id)
            .unwrap_or_else(|| panic!("Measure {id}"))
    }
    fn click(&mut self, pane: &str, id: &str, last: bool) -> Hit {
        let (area, b) = self.reveal(pane, id);
        let p = if last {
            point(b.left() + px(32.), b.bottom() - px(8.))
        } else {
            b.center()
        };
        let visible = b.left() >= area.left()
            && b.right() <= area.right()
            && b.top() >= area.top()
            && b.bottom() <= area.bottom();
        let reachable = area.contains(&p) && b.contains(&p);
        if reachable {
            self.0.pointer_press(p);
            self.0.pointer_release(p);
            self.0.redraw();
        }
        Hit {
            visible,
            reachable,
            delivered: reachable,
        }
    }
    fn detail(&mut self, id: &str) -> Hit {
        self.click("panel-detail-scroll", id, false)
    }
    fn key(&mut self, id: &str, key: &str) -> Hit {
        let accepted = self.0.focus_named(id);
        if accepted {
            self.0.press_key(key);
            self.0.redraw();
        }
        Hit {
            visible: self.0.named_bounds(id).is_some(),
            reachable: accepted,
            delivered: accepted,
        }
    }
    pub(super) fn activate(&mut self, c: Choice, a: Activation) -> Hit {
        let id = c.id();
        match a {
            Activation::Pointer => self.detail(id),
            Activation::Space => self.key(id, "space"),
            Activation::Enter => self.key(id, "enter"),
            Activation::LastLine => self.click("panel-detail-scroll", id, true),
            Activation::Help => self.detail("checkbox-automatic-help"),
        }
    }
    pub(super) fn filter_catalog(&mut self) {
        if self.0.focus_named("component-search") {
            for c in "check".chars() {
                self.0.press_key(&c.to_string());
            }
            self.0.press_key("enter");
            self.0.redraw();
        }
    }
    pub(super) fn change_related_setting(&mut self) -> Option<String> {
        assert!(self.0.named_bounds("related-product-updates").is_none());
        if !self.0.enter_named("panel-back")
            || !self.0.enter_named("catalog-stories")
            || !self.0.enter_named("product-updates")
        {
            return None;
        }
        self.0.redraw();
        let p = self.bounds("product-updates-switch").center();
        self.0.pointer_press(p);
        self.0.pointer_release(p);
        self.0.redraw();
        self.0.named_text("accepted-setting-changes")
    }
    pub(super) fn leave_settings(&mut self) -> Hit {
        let _ = self.0.enter_named("show-catalog");
        let _ = self.0.enter_named("catalog-components");
        self.0.redraw();
        self.key("Checkbox", "enter")
    }
    pub(super) fn options_inside_panel(&self) -> [bool; 6] {
        use Choice::*;
        let panel = self.bounds("panel-content");
        [Updates, Remember, Bare, Automatic, Notify, Terms].map(|option| {
            let b = self.bounds(option.id());
            b.left() >= panel.left() && b.right() <= panel.right()
        })
    }
    pub(super) fn next(&mut self) -> Hit {
        self.key(Choice::Main.id(), "tab")
    }
    pub(super) fn open_sizes(&mut self) -> Hit {
        self.detail("checkbox-size")
    }
    pub(super) fn choose(&mut self, s: Size) -> Hit {
        self.key(s.id(), "enter")
    }
    pub(super) fn link(&mut self, keyboard: bool) -> Hit {
        if keyboard {
            self.key("checkbox-terms-link", "enter")
        } else {
            self.detail("checkbox-terms-link")
        }
    }
    pub(super) fn resize(&mut self, w: Window) {
        let (width, height) = match w {
            Window::Narrow => (640., 760.),
            Window::Wide => (1320., 1000.),
        };
        self.0.resize(size(px(width), px(height)));
        self.0.redraw();
    }
    pub(super) fn theme(&mut self) -> Hit {
        self.key("catalog-theme", "enter")
    }
    pub(super) fn back(&mut self) -> Hit {
        self.key("panel-back", "enter")
    }
    pub(super) fn preview_action(&mut self, item: Preview, key: bool) -> Hit {
        let id = match item {
            Preview::Locked => "gallery-checkbox-locked",
            Preview::Group => "gallery-checkbox-all",
            Preview::Notes => "gallery-checkbox-notes",
            Preview::Reset => "gallery-checkbox-reset",
        };
        if key {
            self.key(id, "enter")
        } else {
            self.click("component-results-scroll", id, false)
        }
    }
    fn tree(&self) -> serde_json::Value {
        serde_json::from_str(
            &self
                .0
                .current_accessibility_tree()
                .expect("Read accessibility"),
        )
        .expect("Decode accessibility")
    }
    fn checks(&self) -> Vec<(String, Option<State>)> {
        nodes_with_role(&self.tree(), "CheckBox")
            .filter_map(|aria| {
                let name = aria["label"].as_str()?.to_owned();
                let state = match aria["toggled"].as_str() {
                    _ if aria["numeric_value"].as_f64() == Some(2.) => Some(State::Mixed),
                    Some("Mixed") => Some(State::Mixed),
                    Some("True") => Some(State::Checked),
                    Some("False") => Some(State::Clear),
                    _ => None,
                };
                Some((name, state))
            })
            .collect()
    }
    pub(super) fn preview(&mut self) -> PreviewState {
        let values = ["all", "notes", "photos", "locked"]
            .map(|id| self.0.checked_flag(&format!("gallery-checkbox-{id}")));
        PreviewState {
            total: self.0.named_text("gallery-checkbox-selected-count"),
            search: self.0.named_value("component-search"),
            card_focus: self.0.focused_name().as_deref() == Some("Checkbox"),
            values,
            count: self.0.named_text("gallery-checkbox-activation-count"),
            locked: self
                .0
                .checkbox_accessibility_disabled("gallery-checkbox-locked"),
            mixed: self
                .checks()
                .into_iter()
                .find(|(s, _)| s == "All files")
                .and_then(|(_, v)| v),
        }
    }
    pub(super) fn panel(&mut self) -> Panel {
        let title = self.0.named_text("panel-title");
        let focused = self.0.focused_name();
        Panel {
            title,
            closed: SIZES
                .into_iter()
                .all(|s| self.0.named_bounds(s.id()).is_none()),
            focused: CHOICES
                .into_iter()
                .find(|c| Some(c.id()) == focused.as_deref()),
            values: CHOICES.map(|c| Value {
                label: self.0.named_text(c.id()),
                checked: self.0.checked_flag(c.id()),
                disabled: self.0.checkbox_accessibility_disabled(c.id()),
            }),
            checks: self.checks(),
            links: nodes_with_role(&self.tree(), "Link")
                .filter_map(|a| a["label"].as_str().map(str::to_owned))
                .collect(),
            requests: self.0.take_link_requests(),
            help: self.0.named_text("checkbox-automatic-help"),
            size: self.0.named_text("checkbox-size"),
            terms: ["before", "link", "after"]
                .map(|part| self.0.named_text(&format!("checkbox-terms-{part}"))),
        }
    }
    pub(super) fn menu(&mut self) -> [Row; 4] {
        SIZES.map(|s| {
            let id = s.id();
            Row {
                label: self.0.named_text(id),
                selected: self.0.selected_flag(id),
                symbol: self.0.named_menu_mark(id),
                y: self.bounds(id).top().into(),
            }
        })
    }
    pub(super) fn layout(&mut self) -> Layout {
        let mut labels = Vec::new();
        let mut frames = Vec::new();
        for key in [
            "panel",
            "checkbox-default",
            "checkbox-unlabelled",
            "checkbox-indeterminate",
            "checkbox-disabled",
            "checkbox-labels",
        ] {
            for suffix in ["title", "description"] {
                let id = format!("{key}-{suffix}");
                let b = self.bounds(&id);
                labels.push((
                    self.0.named_text(&id).expect("Read heading"),
                    b.top().into(),
                    b.bottom().into(),
                    b.size.width.into(),
                ));
            }
            if key != "panel" {
                let b = self.bounds(&format!("{key}-frame"));
                frames.push((
                    b.left().into(),
                    b.top().into(),
                    b.size.width.into(),
                    b.size.height.into(),
                ));
            }
        }
        let b = CHOICES.map(|c| {
            self.bounds(match c {
                Choice::Automatic => "checkbox-automatic-row",
                Choice::Terms => "checkbox-terms-row",
                _ => c.id(),
            })
        });
        Layout {
            labels,
            frames,
            dark: self.0.is_dark(),
            boxes: b.map(|v| {
                (
                    v.left().into(),
                    v.top().into(),
                    v.size.width.into(),
                    v.size.height.into(),
                )
            }),
            gaps: [0, 7].map(|i| (b[i + 1].left() - b[i].right()).into()),
            centers: [(0, 1), (7, 8), (9, 9), (10, 10), (11, 11)]
                .map(|(l, r)| f32::from((b[l].left() + b[r].right()) / 2. - b[2].center().x).abs()),
            folder: [4, 5, 6].map(|i| {
                (
                    (b[i].left() - b[3].left()).into(),
                    (b[i].top() - b[i - 1].bottom()).into(),
                )
            }),
            label_gaps: [9, 10].map(|i| (b[i + 1].top() - b[i].bottom()).into()),
            disjoint: [1, 2, 3, 4, 5, 6, 8, 9, 10]
                .into_iter()
                .all(|i| b[i].bottom() <= b[i + 1].top()),
        }
    }
    pub(super) fn paint(&mut self) -> [Option<Paint>; 12] {
        let scale = self.0.scale_factor();
        let quads = self.0.painted_quads();
        let sprites = self.0.painted_monochrome_sprites();
        CHOICES.map(|c| {
            let b = self.bounds(c.id()).scale(scale);
            let q = quads.iter().find(|q| {
                b.contains(&q.bounds.center())
                    && q.bounds.size.width == q.bounds.size.height
                    && q.border_widths.left.0 > 0.
            })?;
            let square = q.bounds;
            let w = q.border_widths;
            let r = q.corner_radii;
            let icons = sprites
                .iter()
                .filter(|s| square.contains(&s.bounds.center()) && s.color.a > 0.)
                .map(|s| {
                    (
                        s.bounds.size.width.0 / scale,
                        s.bounds.size.height.0 / scale,
                        ((s.bounds.center().x - square.center().x).0 / scale).abs(),
                        ((s.bounds.center().y - square.center().y).0 / scale).abs(),
                    )
                })
                .collect();
            let fill = quads
                .iter()
                .filter(|p| p.bounds == square)
                .filter_map(|p| p.background.as_solid())
                .find(|color| color.a > 0.)
                .map(|color| u32::from(color.to_rgb()));
            Some(Paint {
                side: square.size.width.0 / scale,
                height: square.size.height.0 / scale,
                borders: [w.left, w.right, w.top, w.bottom].map(|e| e.0 / scale),
                corners: [r.top_left, r.top_right, r.bottom_left, r.bottom_right]
                    .map(|e| e.0 / scale),
                icons,
                fill,
            })
        })
    }
}
fn nodes_with_role<'a>(
    tree: &'a serde_json::Value,
    role: &'static str,
) -> impl Iterator<Item = &'a serde_json::Value> {
    tree["nodes"]
        .as_object()
        .expect("Read accessibility nodes")
        .values()
        .map(|node| &node["aria"])
        .filter(move |aria| aria["role"] == role)
}
