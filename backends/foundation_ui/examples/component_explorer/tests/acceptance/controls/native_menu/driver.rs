//! Drive the headless GPUI desktop Explorer for `NativeMenu` acceptance tests.

use std::time::Duration;

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, ScrollDelta, ScrollEvent, TouchPhase};

use super::protocol::{Bounds, MenuItemView, MenuPopupView, NativeMenuDriver, Page};

const WIDTH: f32 = 1141.0;
const HEIGHT: f32 = 1399.0;

pub(super) struct Desktop {
    host: HeadlessDesktop,
    last_right_click: Option<[f32; 2]>,
}

impl Desktop {
    pub(super) async fn gallery(server: bool) -> Self {
        let (view, core) = crate::catalog(server).await;
        let launch = crate::launch_assets().with_external_link(
            "nm-item-github",
            "nm-item-github",
            "https://github.com",
        );
        let mut host = HeadlessDesktop::open_with_launch_and_platform_text(
            view,
            Some(core),
            size(px(WIDTH), px(HEIGHT)),
            crate::native_theme().expect("Load desktop styles"),
            &launch,
            !server,
        );
        host.set_reduce_motion(true);
        host.redraw();
        let mut desktop = Self {
            host,
            last_right_click: None,
        };
        desktop.left_click("catalog-components");
        desktop
    }

    fn bounds_of(&self, id: &str) -> Bounds {
        self.host.named_bounds(id).map_or_else(Bounds::default, |b| Bounds {
            left: b.left().into(),
            top: b.top().into(),
            right: b.right().into(),
            bottom: b.bottom().into(),
            width: b.size.width.into(),
            height: b.size.height.into(),
        })
    }

    fn choose_side(&mut self, rail: &str) {
        let id = format!("{rail}-side-NativeMenu");
        let area = self
            .host
            .named_bounds(&format!("{rail}-side-scroll"))
            .expect("Locate sidebar");
        let target = self.host.named_bounds(&id).expect("Locate NativeMenu");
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
            .expect("Reveal NativeMenu sidebar row");
        self.left_click(&id);
    }

    fn read_popup(&mut self, name: &str) -> Option<MenuPopupView> {
        self.host.named_bounds(name)?;
        let bounds = self.bounds_of(name);
        let descendants = self.host.displayed_descendants(name);
        let mut rows = Vec::new();
        for (id, _) in descendants {
            if id.starts_with("nm-separator-") {
                rows.push(MenuItemView {
                    id,
                    label: "|".to_owned(),
                    icon: String::new(),
                    arrow: String::new(),
                    checked: false,
                    enabled: false,
                });
            } else if let Some(parent) = id
                .strip_suffix("-label")
                .filter(|n| n.starts_with("nm-item-"))
            {
                let label = self.host.named_text(&id).unwrap_or_default();
                let icon = self
                    .host
                    .image_source(&format!("{parent}-icon"))
                    .and_then(|p| p.rsplit('/').next().map(str::to_owned))
                    .unwrap_or_default();
                let arrow = self
                    .host
                    .image_source(&format!("{parent}-arrow"))
                    .and_then(|p| p.rsplit('/').next().map(str::to_owned))
                    .unwrap_or_default();
                let checked = self.host.named_bounds(&format!("{parent}-check")).is_some();
                let enabled = self.host.named_enabled(parent).unwrap_or(false);
                rows.push(MenuItemView {
                    id: parent.to_owned(),
                    label,
                    icon,
                    arrow,
                    checked,
                    enabled,
                });
            }
        }
        Some(MenuPopupView { bounds, rows })
    }
}

impl NativeMenuDriver for Desktop {
    fn open_native_menu(&mut self) {
        self.choose_side("gallery");
    }

    fn search_sidebar(&mut self, query: &str) {
        self.left_click("panel-side-search");
        for ch in query.chars() {
            self.host.press_key(&ch.to_string());
        }
        self.host.press_key("enter");
        self.host.redraw();
    }

    fn choose_native_menu_from_sidebar(&mut self) {
        self.choose_side("panel");
    }

    fn left_click(&mut self, id: &str) {
        let center = self
            .host
            .named_bounds(id)
            .map(|b| b.center())
            .filter(|p| p.x > px(0.) && p.x < px(WIDTH) && p.y > px(0.) && p.y < px(HEIGHT))
            .unwrap_or_else(|| panic!("Cannot locate {id} in viewport"));
        self.host.pointer_press(center);
        self.host.pointer_release(center);
        self.host.advance_animation(Duration::from_millis(200));
        self.host.redraw();
        if let Some(error) = self.host.surface_error() {
            panic!("Activate {id}: {error}");
        }
    }

    fn right_click(&mut self, id: &str) {
        let center = self
            .host
            .named_bounds(id)
            .map_or_else(|| panic!("Cannot locate {id} for right-click"), |b| b.center());
        self.last_right_click = Some([center.x.into(), center.y.into()]);
        self.host.pointer_secondary_click(center);
        self.host.advance_animation(Duration::from_millis(200));
        self.host.redraw();
    }

    fn hover(&mut self, id: &str) {
        let center = self
            .host
            .named_bounds(id)
            .map_or_else(|| panic!("Cannot locate {id} for hover"), |b| b.center());
        self.host.pointer_hover(center);
        self.host.redraw();
    }

    fn try_click(&mut self, id: &str) {
        let Some(center) = self.host.named_bounds(id).map(|b| b.center()) else {
            return;
        };
        self.host.pointer_press(center);
        self.host.pointer_release(center);
        self.host.advance_animation(Duration::from_millis(200));
        self.host.redraw();
    }

    fn request_keyboard_activation(&mut self, id: &str) -> bool {
        let accepted = self.host.enter_named(id);
        self.host.redraw();
        accepted
    }

    fn press_escape(&mut self) {
        self.host.press_key("escape");
        self.host.redraw();
    }

    fn take_link_requests(&mut self) -> Vec<String> {
        self.host.take_link_requests()
    }

    fn read(&mut self) -> Page {
        let mut popups = Vec::new();
        if let Some(root) = self.read_popup("nm-popup") {
            popups.push(root);
        }
        for level in 1..=3 {
            if let Some(branch) = self.read_popup(&format!("nm-popup-{level}")) {
                popups.push(branch);
            }
        }
        let visible_texts = self
            .host
            .displayed_descendants("nm-gallery")
            .into_iter()
            .filter_map(|(id, _)| {
                let text = self.host.named_text(&id)?;
                let trimmed = text.trim();
                (!trimmed.is_empty()).then(|| trimmed.to_owned())
            })
            .collect();
        Page {
            title: self.host.named_text("panel-title").unwrap_or_default(),
            description: self
                .host
                .named_text("panel-description")
                .unwrap_or_default(),
            status: self.host.named_text("panel-status-name").unwrap_or_default(),
            sidebar_search: self
                .host
                .draft_value("panel-side-search")
                .or_else(|| self.host.named_value("panel-side-search"))
                .unwrap_or_default(),
            sidebar_highlighted: self.host.selected_flag("panel-side-NativeMenu"),
            builder_heading: self
                .host
                .named_text("nm-builder-heading")
                .unwrap_or_default(),
            builder_description: self
                .host
                .named_text("nm-builder-description")
                .unwrap_or_default(),
            builder_trigger_text: self
                .host
                .named_text("nm-builder-label")
                .unwrap_or_default(),
            builder_trigger_bounds: self.bounds_of("nm-builder-trigger"),
            items_heading: self
                .host
                .named_text("nm-items-heading")
                .unwrap_or_default(),
            items_description: self
                .host
                .named_text("nm-items-description")
                .unwrap_or_default(),
            items_trigger_text: self.host.named_text("nm-items-label").unwrap_or_default(),
            items_trigger_bounds: self.bounds_of("nm-items-trigger"),
            dropdown_heading: self
                .host
                .named_text("nm-dropdown-heading")
                .unwrap_or_default(),
            dropdown_description: self
                .host
                .named_text("nm-dropdown-description")
                .unwrap_or_default(),
            dropdown_trigger_text: self
                .host
                .named_text("nm-dropdown-trigger")
                .unwrap_or_default(),
            dropdown_trigger_bounds: self.bounds_of("nm-dropdown-trigger"),
            popups,
            visible_texts,
            last_right_click: self.last_right_click,
        }
    }
}
