//! Start one unfiltered desktop and send input through visible targets.
use super::protocol::{Action, Driver, Page, Scroll};
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Bounds, Pixels, ScrollDelta, ScrollEvent, TouchPhase};
mod readings;
type Area = Bounds<Pixels>;
pub(super) struct Desktop {
    host: HeadlessDesktop,
    motion: Vec<Scroll>,
    links: Vec<String>,
    destinations: Vec<String>,
}
impl Desktop {
    pub(super) async fn gallery(server: bool) -> Self {
        let (view, core) = crate::catalog(server).await;
        let mut host = HeadlessDesktop::open_with_launch_and_platform_text(
            view,
            Some(core),
            size(px(1141.), px(1399.)),
            crate::native_theme().expect("Load desktop theme"),
            &crate::launch_assets(),
            !server,
        );
        host.set_reduce_motion(true);
        let mut desktop = Self {
            host,
            motion: Vec::new(),
            links: Vec::new(),
            destinations: Vec::new(),
        };
        desktop.click("catalog-components");
        desktop
    }
    fn bounds(&self, id: &str) -> Area {
        self.host
            .named_bounds(id)
            .unwrap_or_else(|| panic!("Locate {id} for input"))
    }
    fn click(&mut self, id: &str) {
        let point = self.bounds(id).center();
        self.host.pointer_press(point);
        self.host.pointer_release(point);
    }
    fn wheel(&mut self, id: &str, target: &str) {
        let viewport = self.bounds(id);
        let center = self.bounds(target).center();
        if !viewport.contains(&center) {
            self.host.scroll_event(ScrollEvent {
                position: viewport.center(),
                delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - center.y)),
                touch_phase: TouchPhase::Moved,
                ..Default::default()
            });
            self.host.redraw();
        }
    }
    fn sample_scroll(&mut self) {
        let view = self.bounds("menu-scroll");
        let row = self.bounds("menu-item-more-99");
        let offset = self
            .host
            .vertical_scroll_offset("menu-scroll")
            .map(Into::into);
        self.motion.push(Scroll {
            actions: self.host.action_count(),
            view: [view.top().into(), view.bottom().into()],
            row: [row.top().into(), row.bottom().into()],
            offset,
        });
    }
    fn context(&mut self, id: &str) {
        let point = self.bounds(id).center();
        self.host.pointer_secondary_click(point);
    }
    fn choose(&mut self, slug: &str) {
        self.click(&format!("menu-item-{slug}"));
    }
    fn branch(&mut self, slug: &str) {
        let at = self.bounds(&format!("menu-item-{slug}")).center();
        self.host.pointer_hover(at);
        self.host.redraw();
    }
    fn inspect_links(&mut self) {
        for (index, (branches, slug)) in [
            (&["links"][..], "gpui-component"),
            (&["links"][..], "gpui-kit"),
            (&["links"][..], "zed"),
            (&["other-links"][..], "crates"),
            (&["other-links"][..], "rust-docs"),
            (&["other-links", "nested"][..], "docs-rs"),
            (&["other-links", "nested", "deeper"][..], "gpui-kit"),
        ]
        .into_iter()
        .enumerate()
        {
            if index != 0 {
                if self.host.named_bounds("menu-popup").is_none() {
                    self.click("menu-edit");
                }
                for branch in branches {
                    self.branch(branch);
                }
            }
            let id = format!("menu-item-{slug}-label");
            self.links
                .push(self.host.named_text(&id).unwrap_or_default());
            self.choose(slug);
            self.destinations.extend(self.host.take_link_requests());
        }
    }
}
impl Driver for Desktop {
    fn perform(&mut self, action: Action) {
        match action {
            Action::Open => {
                self.wheel("gallery-side-scroll", "gallery-side-Menu");
                self.click("gallery-side-Menu");
            }
            Action::Filter => {
                self.click("panel-side-search");
                for key in ["m", "e", "n", "u"] {
                    self.host.press_key(key);
                }
            }
            Action::ChooseTitle => self.click("panel-side-Menu"),
            Action::Edit => self.click("menu-edit"),
            Action::Destructive => self.click("menu-destructive"),
            Action::Copy => self.choose("copy"),
            Action::Cut => self.choose("cut"),
            Action::Paste => self.choose("paste"),
            Action::Handle => self.choose("handle-click"),
            Action::Custom => self.choose("custom-subtitle"),
            Action::Checked => self.choose("custom-checked"),
            Action::Toggle => self.choose("check-side"),
            Action::Disabled => self.choose("disabled-item"),
            Action::Permanent => self.choose("delete-permanently"),
            Action::Rename => self.choose("rename"),
            Action::Links => self.branch("links"),
            Action::InspectLinks => self.inspect_links(),
            Action::First => self.context("menu-context-1"),
            Action::Second => self.context("menu-context-2"),
            Action::Third => self.context("menu-context-3"),
            Action::Settings => self.branch("settings"),
            Action::More => self.branch("more"),
            Action::Deeper => self.branch("even-more"),
            Action::Deepest => self.branch("deepest"),
            Action::Leaf => self.choose("leaf-2"),
            Action::Long => self.click("menu-long"),
            Action::Short => self.click("menu-short"),
            Action::Last => {
                self.sample_scroll();
                self.wheel("menu-scroll", "menu-item-more-99");
                self.sample_scroll();
                let at = self.bounds("menu-item-more-99").center();
                self.host.pointer_hover(at);
                self.sample_scroll();
                self.host.redraw();
                self.sample_scroll();
                self.host.pointer_hover(point(at.x + px(2.), at.y));
                self.sample_scroll();
            }
            Action::Duplicate => self.choose("99-duplicate"),
            Action::SearchAll => self.host.press_key(if cfg!(target_os = "macos") {
                "cmd-shift-f"
            } else {
                "ctrl-shift-f"
            }),
            Action::ClearShortcut => self.host.press_key("ctrl-shift-alt-t"),
            Action::Read => self.host.redraw(),
        }
    }
    fn read(&mut self) -> Page {
        self.capture()
    }
}
