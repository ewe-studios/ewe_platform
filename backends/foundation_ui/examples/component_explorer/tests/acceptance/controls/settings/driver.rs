//! Drive the headless GPUI desktop Explorer for `Settings` acceptance tests.

use std::time::Duration;

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Quad, ScrollDelta, ScrollEvent, TouchPhase};

use super::protocol::{Bounds, ControlFace, Page, SettingsDriver};

const WIDTH: f32 = 1141.0;
const HEIGHT: f32 = 1399.0;

pub(super) struct Desktop {
    host: HeadlessDesktop,
}

impl Desktop {
    pub(super) async fn gallery(server: bool) -> Self {
        let (view, core) = crate::catalog(server).await;
        let launch = crate::launch_assets()
            .with_external_link(
                "settings-general-help",
                "settings-general-help",
                "https://gpui-kit.com/",
            )
            .with_external_link(
                "settings-other-repository",
                "settings-other-repository",
                "https://github.com/longbridge/gpui-kit",
            )
            .with_external_link(
                "settings-about-repository",
                "settings-about-repository",
                "https://github.com/longbridge/gpui-kit",
            )
            .with_external_link(
                "settings-about-rust-docs",
                "settings-about-rust-docs",
                "https://docs.rs/gpui-component",
            )
            .with_external_link(
                "settings-about-website",
                "settings-about-website",
                "https://gpui-kit.com/",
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
        let mut desktop = Self { host };
        desktop.click("catalog-components");
        desktop
    }

    fn choose_side(&mut self, rail: &str) {
        let id = format!("{rail}-side-Settings");
        let area = self
            .host
            .named_bounds(&format!("{rail}-side-scroll"))
            .expect("Locate sidebar");
        let target = self.host.named_bounds(&id).expect("Locate Settings");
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
            .expect("Reveal Settings sidebar row");
        self.click(&id);
    }

    fn face(&mut self, key: &str, paint: &[Quad]) -> ControlFace {
        let Some(area) = self.host.named_bounds(key) else {
            return ControlFace::default();
        };
        let scale = self.host.scale_factor();
        let mut fill = None;
        let mut border = None;
        for quad in paint.iter().filter(|q| q.bounds == area.scale(scale)) {
            if let Some(color) = quad.background.as_solid().filter(|v| v.a > 0.) {
                let rgba: gpui::Rgba = color.into();
                fill = Some(u32::from(rgba));
            }
            let rgba: gpui::Rgba = quad.border_color.into();
            if rgba.a > 0. && quad.border_widths.top.0 > 0. {
                border = Some(u32::from(rgba));
            }
        }
        ControlFace {
            present: true,
            text: self.host.named_text(key).unwrap_or_default(),
            value: self
                .host
                .draft_value(key)
                .or_else(|| self.host.named_value(key)),
            enabled: self.host.named_enabled(key),
            checked: self.host.checked_flag(key),
            selected: self.host.selected_flag(key),
            bounds: Bounds {
                left: area.left().into(),
                top: area.top().into(),
                right: area.right().into(),
                bottom: area.bottom().into(),
                width: area.size.width.into(),
                height: area.size.height.into(),
            },
            fill,
            border,
        }
    }

    fn select_options(&mut self, prefix: &str) -> Vec<String> {
        let results = format!("{prefix}-results");
        let items = self.host.displayed_descendants(&results);
        let mut options = Vec::new();
        for (id, _) in items {
            if id.starts_with(&format!("{prefix}-")) && self.host.named_bounds(&id).is_some() {
                let text = self
                    .host
                    .named_text(&id)
                    .or_else(|| self.host.named_value(&id));
                if let Some(text) = text.filter(|t| !t.trim().is_empty()) {
                    options.push(text);
                }
            }
        }
        options
    }

    fn read_nav_items(&mut self) -> Vec<(String, String)> {
        let mut items = Vec::new();
        for (id, _) in self.host.displayed_descendants("settings-nav-list") {
            if let Some(text) = self.host.named_text(&id) {
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    items.push((id, trimmed.to_owned()));
                }
            }
        }
        items
    }

    fn read_link_labels(&mut self) -> Vec<String> {
        let mut labels = Vec::new();
        for id in [
            "settings-row-about-repository-label",
            "settings-row-about-rust-docs-label",
            "settings-row-about-website-label",
        ] {
            if let Some(text) = self.host.named_text(id) {
                labels.push(text);
            }
        }
        labels
    }

    fn text_of(&mut self, id: &str) -> String {
        self.host.named_text(id).unwrap_or_default()
    }
}

impl SettingsDriver for Desktop {
    fn open_settings(&mut self) {
        self.choose_side("gallery");
    }

    fn click(&mut self, id: &str) {
        let center = self
            .host
            .named_bounds(id)
            .map_or_else(|| panic!("Cannot locate {id}"), |b| b.center());
        self.host.pointer_press(center);
        self.host.pointer_release(center);
        self.host.advance_animation(Duration::from_millis(200));
        self.host.redraw();
        if let Some(error) = self.host.surface_error() {
            panic!("Activate {id}: {error}");
        }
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

    fn type_into(&mut self, id: &str, text: &str) {
        assert!(self.host.focus_named(id), "Focus {id}");
        for ch in text.chars() {
            if ch == ' ' {
                self.host.press_key("space");
            } else {
                self.host.press_key(&ch.to_string());
            }
        }
        self.host.redraw();
    }

    fn replace_text(&mut self, id: &str, text: &str) {
        let initial = self
            .host
            .draft_value(id)
            .or_else(|| self.host.named_value(id))
            .unwrap_or_default();
        assert!(self.host.focus_named(id), "Focus {id}");
        for _ in initial.chars() {
            self.host.press_key("backspace");
        }
        for ch in text.chars() {
            if ch == ' ' {
                self.host.press_key("space");
            } else {
                self.host.press_key(&ch.to_string());
            }
        }
        self.host.press_key("enter");
        self.host.redraw();
    }

    fn try_type_into(&mut self, id: &str, text: &str) {
        if !self.host.focus_named(id) {
            return;
        }
        for ch in text.chars() {
            self.host.press_key(&ch.to_string());
        }
        self.host.redraw();
    }

    fn clear_search(&mut self) {
        let initial = self
            .host
            .draft_value("settings-search")
            .or_else(|| self.host.named_value("settings-search"))
            .unwrap_or_default();
        assert!(self.host.focus_named("settings-search"), "Focus search");
        for _ in initial.chars() {
            self.host.press_key("backspace");
        }
        self.host.redraw();
    }

    fn take_link_requests(&mut self) -> Vec<String> {
        self.host.take_link_requests()
    }

    fn read(&mut self) -> Page {
        let paint = self.host.painted_quads();
        Page {
            title: self.text_of("panel-title"),
            description: self.text_of("panel-description"),
            status: self.text_of("panel-status-name"),
            showing_status: self.text_of("settings-showing-status"),
            active_heading: self.text_of("settings-page-title"),
            search_value: self
                .host
                .draft_value("settings-search")
                .or_else(|| self.host.named_value("settings-search"))
                .unwrap_or_default(),
            focused: self.host.focused_name(),
            app_font_family: self
                .host
                .named_label_font("panel-title")
                .map(|f| f.family.to_string()),

            toolbar_open_font: self.face("settings-open-general-font", &paint),
            toolbar_reveal_line_height: self.face("settings-reveal-line-height", &paint),
            toolbar_reveal_auto_update: self.face("settings-reveal-auto-update", &paint),
            toolbar_search_update: self.face("settings-search-update", &paint),

            nav_items: self.read_nav_items(),
            reset_all: self.face("settings-reset-all", &paint),
            general_help: self.face("settings-general-help", &paint),

            group_appearance: self.face("settings-group-appearance", &paint),
            group_appearance_box: self.face("settings-group-appearance-box", &paint),
            group_font: self.face("settings-group-font", &paint),
            group_font_box: self.face("settings-group-font-box", &paint),
            font_footer: self.text_of("settings-font-footer"),
            group_other: self.face("settings-group-other", &paint),
            group_other_box: self.face("settings-group-other-box", &paint),
            group_updates: self.face("settings-group-updates", &paint),
            group_links: self.face("settings-group-links", &paint),

            dark_mode: self.face("settings-dark-mode", &paint),
            auto_switch_theme: self.face("settings-auto-switch-theme", &paint),
            resettable: self.face("settings-resettable", &paint),
            group_variant: self.face("settings-group-variant", &paint),
            group_variant_label: self.text_of("settings-group-variant-trigger"),
            group_variant_options: self.select_options("settings-group-variant"),
            group_size: self.face("settings-group-size", &paint),
            group_size_label: self.text_of("settings-group-size-trigger"),
            group_size_options: self.select_options("settings-group-size"),

            font_family: self.face("settings-font-family", &paint),
            font_family_label: self.text_of("settings-font-family-trigger"),
            font_size: self.face("settings-font-size", &paint),
            font_size_increase: self.face("settings-font-size-increase", &paint),
            line_height: self.face("settings-line-height", &paint),
            line_height_decrease: self.face("settings-line-height-decrease", &paint),
            row_line_height: self.face("settings-row-line-height", &paint),

            disable_settings: self.face("settings-disable-settings", &paint),
            foo: self.face("settings-foo", &paint),
            other_repository: self.face("settings-other-repository", &paint),
            density_comfortable: self.face("settings-density-comfortable", &paint),
            density_compact: self.face("settings-density-compact", &paint),
            density_reset: self.face("settings-density-reset", &paint),
            cli_path: self.face("settings-cli-path", &paint),
            cli_path_label: self.face("settings-cli-path-label", &paint),
            cli_path_description: self.face("settings-cli-path-description", &paint),

            enable_notifications: self.face("settings-enable-notifications", &paint),
            updates_auto_update: self.face("settings-updates-auto-update", &paint),
            row_updates_auto_update: self.face("settings-row-updates-auto-update", &paint),

            about_logo: self.face("settings-about-logo", &paint),
            about_name: self.text_of("settings-about-name"),
            about_subtitle: self.text_of("settings-about-subtitle"),
            about_repository: self.face("settings-about-repository", &paint),
            about_rust_docs: self.face("settings-about-rust-docs", &paint),
            about_website: self.face("settings-about-website", &paint),
            link_row_labels: self.read_link_labels(),
        }
    }
}
