//! Use the installed gallery and send pointer and keyboard events to its visible controls.
mod reading;
use super::protocol::{Group, OptionName, Page, SplitButtons};
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, ScrollDelta, ScrollEvent, TouchPhase};
use std::time::Duration;

pub(super) struct Desktop {
    host: HeadlessDesktop,
}

fn key(group: Group) -> &'static str {
    match group {
        Group::Export => "export",
        Group::Save => "save",
        Group::Recent => "recent",
    }
}

impl Desktop {
    pub(super) async fn gallery(server: bool) -> Self {
        let (view, core) = crate::catalog(server).await;
        let mut host = HeadlessDesktop::open_with_launch_and_platform_text(
            view,
            Some(core),
            size(px(1141.), px(1399.)),
            crate::native_theme().expect("Load desktop styles"),
            &crate::launch_assets(),
            !server,
        );
        host.set_reduce_motion(false);
        host.redraw();
        let mut desktop = Self { host };
        desktop.click("catalog-components");
        desktop
    }
    fn click(&mut self, id: &str) {
        let center = self
            .host
            .named_bounds(id)
            .map(|b| b.center())
            .filter(|p| p.x > px(0.) && p.x < px(1141.) && p.y > px(0.) && p.y < px(1399.))
            .unwrap_or_else(|| panic!("Cannot locate {id} in the viewport"));
        self.host.pointer_press(center);
        self.host.pointer_release(center);
        self.host.advance_animation(Duration::from_millis(200));
        self.host.redraw();
        if let Some(error) = self.host.surface_error() {
            panic!("Activate {id}: {error}");
        }
    }
    fn hover(&mut self, id: &str) {
        let at = self
            .host
            .named_bounds(id)
            .unwrap_or_else(|| panic!("Locate {id}"))
            .center();
        self.host.pointer_hover(at);
        self.host.redraw();
    }
    fn choose_side(&mut self, rail: &str) {
        let id = format!("{rail}-side-DropdownButton");
        let area = self
            .host
            .named_bounds(&format!("{rail}-side-scroll"))
            .expect("Locate sidebar");
        let target = self.host.named_bounds(&id).expect("Locate DropdownButton");
        if !area.contains(&target.center()) {
            self.host.scroll_event(ScrollEvent {
                position: point(area.left() + px(4.), area.center().y),
                delta: ScrollDelta::Pixels(point(px(0.), area.center().y - target.center().y)),
                touch_phase: TouchPhase::Moved,
                ..Default::default()
            });
            self.host.redraw();
        }
        self.host
            .named_bounds(&id)
            .filter(|r| area.contains(&r.center()))
            .expect("Reveal the sidebar row");
        self.click(&id);
    }
}
impl SplitButtons for Desktop {
    fn open_gallery_entry(&mut self) {
        self.choose_side("gallery");
    }
    fn choose_primary(&mut self, group: Group) {
        self.click(&format!("dropdown-{}-primary", key(group)));
    }
    fn open_commands(&mut self, group: Group) {
        self.click(&format!("dropdown-{}-arrow", key(group)));
    }
    fn choose_item(&mut self, group: Group, index: usize) {
        self.click(&format!("dropdown-{}-item-{index}", key(group)));
    }
    fn open_options(&mut self) {
        self.click("dropdown-options");
    }
    fn change(&mut self, option: OptionName) {
        let name = match option {
            OptionName::Disabled => "disabled",
            OptionName::Loading => "loading",
            OptionName::Selected => "selected",
            OptionName::Compact => "compact",
            OptionName::Shadow => "shadow",
        };
        self.click(&format!("dropdown-option-{name}"));
    }
    fn open_sizes(&mut self) {
        self.click("dropdown-size");
    }
    fn choose_large(&mut self) {
        self.click("dropdown-size-large");
    }
    fn dismiss(&mut self) {
        self.host.press_key("escape");
        self.host.redraw();
    }
    fn enter_export(&mut self) {
        self.host
            .enter_named("dropdown-export-primary")
            .then_some(())
            .expect("Activate Export");
        self.host.redraw();
    }
    fn enter_report(&mut self) {
        self.host
            .enter_named("dropdown-export-item-1")
            .then_some(())
            .expect("Choose report");
        self.host.redraw();
    }
    fn hover_latest(&mut self) {
        self.hover("dropdown-recent-primary");
    }
    fn hover_recent_arrow(&mut self) {
        self.hover("dropdown-recent-arrow");
    }
    fn hover_save(&mut self) {
        self.hover("dropdown-save-primary");
        self.host.advance_animation(Duration::from_secs(1));
        self.host.redraw();
    }
    fn rest_pointer(&mut self) {
        self.hover("dropdown-export-heading");
    }
    fn tab_to_arrow(&mut self) {
        self.host
            .focus_named("dropdown-export-primary")
            .then_some(())
            .expect("Focus Export");
        self.host.press_key("tab");
        self.host.redraw();
    }
    fn search_buttons(&mut self) {
        self.click("panel-side-search");
        for letter in "button".chars() {
            self.host.press_key(&letter.to_string());
        }
        self.host.press_key("enter");
        self.host.redraw();
    }
    fn choose_matching_entry(&mut self) {
        self.choose_side("panel");
    }
    fn read(&mut self) -> Page {
        self.snapshot()
    }
}
