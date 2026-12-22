//! Drive a fresh desktop and read its current gallery.
use super::protocol::{Commands, Palette, Reading};
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, ScrollDelta, ScrollEvent, TouchPhase};
use std::time::Duration;
mod readings;

pub(super) struct Desktop {
    host: HeadlessDesktop,
    palette: Palette,
}
fn root(p: Palette) -> &'static str {
    match p {
        Palette::Inline => "command-inline",
        Palette::Dialog => "command-dialog",
        Palette::Quick => "command-quick",
        Palette::Scrollable => "command-scrollable",
        Palette::Variable => "command-variable",
        Palette::Stock => "command-stock",
    }
}
impl Desktop {
    pub(super) async fn gallery(server: bool) -> Self {
        Self::mount(server, false).await
    }

    /// Use the host font metrics when the example checks the painted text.
    pub(super) async fn measured_gallery(server: bool) -> Self {
        Self::mount(server, true).await
    }

    async fn mount(server: bool, platform_text: bool) -> Self {
        let (view, core) = crate::catalog(server).await;
        let open = if platform_text {
            HeadlessDesktop::open_with_launch_and_platform_text
        } else {
            HeadlessDesktop::open_with_launch
        };
        let mut host = open(
            view,
            Some(core),
            size(px(1141.), px(1399.)),
            crate::native_theme().expect("Load desktop styles"),
            &crate::launch_assets(),
            !server,
        );
        host.set_reduce_motion(true);
        host.redraw();
        let mut desktop = Self {
            host,
            palette: Palette::Inline,
        };
        desktop.click("catalog-components");
        desktop
    }
    fn click(&mut self, id: &str) {
        let center = self
            .host
            .named_bounds(id)
            .unwrap_or_else(|| panic!("Cannot locate {id} for input"))
            .center();
        self.host.pointer_press(center);
        self.host.pointer_release(center);
        self.host.redraw();
    }
    fn key(&mut self, key: &str) {
        self.host.press_key(key);
        self.host.redraw();
    }
    fn reveal(&mut self, id: &str, scroll: &str) {
        let area = self.host.named_bounds(scroll).expect("Locate viewport");
        let bounds = self
            .host
            .named_bounds(id)
            .unwrap_or_else(|| panic!("Cannot reveal {id}"));
        if !area.contains(&bounds.center()) {
            let delta = area.center().y - bounds.center().y;
            self.host.scroll_event(ScrollEvent {
                position: point(area.left() + px(4.), area.center().y),
                delta: ScrollDelta::Pixels(point(px(0.), delta)),
                touch_phase: TouchPhase::Moved,
                ..Default::default()
            });
            self.host.redraw();
        }
    }
}
impl Commands for Desktop {
    fn switch_theme(&mut self) {
        self.click("catalog-theme");
    }
    fn find_command(&mut self) {
        self.click("component-search");
        self.search("command");
        self.key("enter");
    }
    fn open_command(&mut self) {
        self.reveal("gallery-side-Command", "gallery-side-scroll");
        self.click("gallery-side-Command");
    }
    fn focus_stocks(&mut self) {
        self.palette = Palette::Stock;
        self.reveal("command-stock-trigger", "panel-detail-scroll");
        let _focused = self.host.focus_named("command-stock-trigger");
    }
    fn visit(&mut self, p: Palette) {
        self.palette = p;
        let suffix = match p {
            Palette::Dialog | Palette::Stock => "trigger",
            Palette::Quick => "row-0",
            _ => "query",
        };
        let id = format!("{}-{suffix}", root(p));
        self.reveal(&id, "panel-detail-scroll");
        if p == Palette::Quick {
            let _focused = self.host.focus_named(&id);
        } else {
            self.click(&id);
        }
    }
    fn search(&mut self, text: &str) {
        for ch in text.chars() {
            if ch == ' ' {
                self.host.press_key("space");
            } else {
                self.host.press_key(&ch.to_string());
            }
        }
        self.host.redraw();
    }
    fn confirm(&mut self) {
        self.key("enter");
    }
    fn dismiss(&mut self) {
        self.key("escape");
    }
    fn shortcut(&mut self, action: super::protocol::Shortcut) {
        use super::protocol::Shortcut;
        let key = match action {
            Shortcut::Profile => "p",
            Shortcut::Billing => "b",
            Shortcut::Settings => "s",
            Shortcut::Home => "h",
            Shortcut::Inbox => "i",
            Shortcut::Documents => "d",
            Shortcut::Folders => "f",
            Shortcut::NewFile => "n",
            Shortcut::Copy => "c",
        };
        let modifier = if cfg!(target_os = "macos") {
            "cmd"
        } else {
            "ctrl"
        };
        self.key(&format!("{modifier}-{key}"));
    }
    fn backspace(&mut self) {
        self.key("backspace");
    }
    fn focus_next_control(&mut self) {
        self.key("tab");
    }
    fn finish_delay(&mut self) {
        self.host.advance_animation(Duration::from_millis(1));
    }
    fn next(&mut self) {
        self.key("down");
    }
    fn clear_query(&mut self) {
        self.key(if cfg!(target_os = "macos") {
            "cmd-a"
        } else {
            "ctrl-a"
        });
        self.key("backspace");
    }
    fn wait_for_quotes(&mut self) {
        self.host.advance_animation(Duration::from_millis(400));
    }
    fn wait_before_quotes(&mut self) {
        self.host.advance_animation(Duration::from_millis(399));
    }
    fn read(&mut self) -> Reading {
        self.capture()
    }
}
