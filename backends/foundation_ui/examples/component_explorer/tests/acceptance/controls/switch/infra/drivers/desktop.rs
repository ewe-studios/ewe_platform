use foundation_ui_native::desktop::{px, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};
use std::future::{ready, Future};

use super::super::super::protocol::{AccessibleSwitch, Control, Setting, Size, SwitchPanel};

pub(crate) struct SimulatedSwitch<const SERVER: bool>(DesktopSwitch);

pub(crate) struct DesktopSwitch(HeadlessDesktop);

impl<const SERVER: bool> SimulatedSwitch<SERVER> {
    pub(crate) async fn setup() -> Self {
        Self(DesktopSwitch(crate::explorer(SERVER).await))
    }

    pub(crate) fn driver(&mut self) -> &mut DesktopSwitch {
        &mut self.0
    }
}

fn name(control: Control) -> &'static str {
    match control {
        Control::Setting(setting) => match setting {
            Setting::Updates => "switch-enabled",
            Setting::Security => "switch-security",
            Setting::Transcribe => "switch-transcribe",
            Setting::Success => "switch-success",
            Setting::Destructive => "switch-destructive",
            Setting::Download => "switch-download",
            Setting::LockedPreference => "switch-locked",
            Setting::Airplane => "switch-airplane",
            Setting::Disabled => "switch-disabled",
            Setting::WeeklySummary => "switch-long-label",
            Setting::LockedUpdates => "switch-locked-updates",
        },
        Control::Size(size) => match size {
            Size::ExtraSmall => "switch-size-xsmall",
            Size::Small => "switch-size-small",
            Size::Medium => "switch-size-medium",
            Size::Large => "switch-size-large",
        },
        Control::Preview => "gallery-switch-enabled",
        Control::Detail => "Switch",
        Control::Back => "panel-back",
        Control::Reset => "switch-reset",
    }
}

impl SwitchPanel for DesktopSwitch {
    async fn open_gallery(&mut self) {
        assert!(self.0.enter_named("catalog-components"), "Open Components");
    }

    async fn find_switch_preview(&mut self) {
        crate::type_into(&mut self.0, "component-search", "switch");
    }

    async fn click(&mut self, control: Control) {
        click(&mut self.0, name(control));
    }

    fn enter(&mut self, control: Control) -> impl Future<Output = bool> {
        let accepted = self.0.enter_named(name(control));
        self.0.redraw();
        ready(accepted)
    }

    fn focus(&mut self, control: Control) -> impl Future<Output = bool> {
        ready(self.0.focus_named(name(control)))
    }

    async fn press_space(&mut self) {
        self.0.press_key("space");
        self.0.redraw();
    }

    fn checked(&mut self, control: Control) -> impl Future<Output = Option<bool>> {
        ready(self.0.checked_flag(name(control)))
    }

    fn disabled(&mut self, setting: Setting) -> impl Future<Output = Option<bool>> {
        ready(
            self.0
                .checked_control_accessibility_disabled(name(Control::Setting(setting))),
        )
    }

    fn accessible_switches(&mut self) -> impl Future<Output = Vec<AccessibleSwitch>> {
        let tree: serde_json::Value = serde_json::from_str(
            &self
                .0
                .current_accessibility_tree()
                .expect("Read the accessibility tree"),
        )
        .expect("Decode the accessibility tree");
        ready(
            tree["nodes"]
                .as_object()
                .expect("Read accessibility nodes")
                .values()
                .map(|node| &node["aria"])
                .filter(|aria| aria["role"] == "Switch")
                .filter_map(|aria| {
                    let label = aria["label"].as_str()?.to_owned();
                    let checked = match aria["toggled"].as_str() {
                        Some("True") => Some(true),
                        Some("False") => Some(false),
                        _ => None,
                    };
                    Some(AccessibleSwitch { label, checked })
                })
                .collect(),
        )
    }

    fn has_focus(&mut self, control: Control) -> impl Future<Output = bool> {
        ready(self.0.focused_name().as_deref() == Some(name(control)))
    }

    fn selected(&mut self, size: Size) -> impl Future<Output = Option<bool>> {
        ready(self.0.selected_flag(name(Control::Size(size))))
    }

    fn change_count(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.named_text("switch-activation-count"))
    }

    fn update_status(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.named_text("switch-status"))
    }
}

pub(crate) fn reveal(host: &mut HeadlessDesktop, name: &str) {
    let viewport = host.named_bounds("panel-detail-scroll").unwrap();
    let item = host
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Find {name}"));
    if item.top() < viewport.top() || item.bottom() > viewport.bottom() {
        host.scroll_event(ScrollEvent {
            position: viewport.center(),
            delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - item.center().y)),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        host.redraw();
    }
    let shown = host.named_bounds(name).unwrap();
    assert!(
        shown.top() >= viewport.top() && shown.bottom() <= viewport.bottom(),
        "Show {name}"
    );
}

pub(crate) fn click(host: &mut HeadlessDesktop, name: &str) {
    reveal(host, name);
    let point = host.named_bounds(name).unwrap().center();
    host.pointer_press(point);
    host.pointer_release(point);
    host.redraw();
}
