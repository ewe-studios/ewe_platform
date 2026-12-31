//! Drive the headless GPUI desktop Explorer for Toolbar and `ToolbarGroup` acceptance tests.

use std::time::Duration;

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Quad, ScrollDelta, ScrollEvent, TouchPhase};

use super::protocol::{Arrow, Bounds, ControlFace, Page, ToolbarDriver, ToolbarSize};

const WIDTH: f32 = 1141.0;
const HEIGHT: f32 = 1399.0;

pub(super) struct Desktop {
    host: HeadlessDesktop,
    width: f32,
    height: f32,
}

impl Desktop {
    pub(super) async fn gallery(server: bool) -> Self {
        let (view, core) = crate::catalog(server).await;
        let mut host = HeadlessDesktop::open_with_launch_and_platform_text(
            view,
            Some(core),
            size(px(WIDTH), px(HEIGHT)),
            crate::native_theme().expect("Load desktop styles"),
            &crate::launch_assets(),
            !server,
        );
        host.set_reduce_motion(false);
        host.redraw();
        let mut desktop = Self {
            host,
            width: WIDTH,
            height: HEIGHT,
        };
        desktop.click_exact("catalog-components");
        desktop
    }

    fn click_exact(&mut self, id: &str) {
        let center = self
            .host
            .named_bounds(id)
            .map(|b| b.center())
            .filter(|p| {
                p.x > px(0.) && p.x < px(self.width) && p.y > px(0.) && p.y < px(self.height)
            })
            .unwrap_or_else(|| panic!("Cannot locate {id} in the viewport"));
        self.host.pointer_press(center);
        self.host.pointer_release(center);
        self.host.advance_animation(Duration::from_millis(200));
        self.host.redraw();
        if let Some(error) = self.host.surface_error() {
            panic!("Activate {id}: {error}");
        }
    }

    fn try_click_exact(&mut self, id: &str) {
        let Some(center) = self.host.named_bounds(id).map(|b| b.center()) else {
            return;
        };
        self.host.pointer_press(center);
        self.host.pointer_release(center);
        self.host.advance_animation(Duration::from_millis(200));
        self.host.redraw();
    }

    fn choose_side(&mut self, rail: &str) {
        let id = format!("{rail}-side-Toolbar");
        let area = self
            .host
            .named_bounds(&format!("{rail}-side-scroll"))
            .expect("Locate sidebar");
        let target = self.host.named_bounds(&id).expect("Locate Toolbar");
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
            .expect("Reveal Toolbar sidebar row");
        self.click_exact(&id);
    }

    fn face(&mut self, key: &str, paint: &[Quad]) -> ControlFace {
        let Some(area) = self.host.named_bounds(key) else {
            return ControlFace::default();
        };
        let scale = self.host.scale_factor();
        let mut fill = None;
        for quad in paint.iter().filter(|q| q.bounds == area.scale(scale)) {
            if let Some(color) = quad.background.as_solid().filter(|v| v.a > 0.) {
                let rgba: gpui::Rgba = color.into();
                fill = Some(u32::from(rgba));
            }
        }
        ControlFace {
            present: true,
            text: self.host.named_text(key).unwrap_or_default(),
            value: self.host.named_value(key),
            placeholder: self.host.named_input_placeholder(key),
            enabled: self.host.named_enabled(key),
            checked: self.host.checked_flag(key),
            selected: self.host.selected_flag(key),
            menu_mark: self.host.named_menu_mark(key),
            bounds: Bounds {
                left: area.left().into(),
                top: area.top().into(),
                right: area.right().into(),
                bottom: area.bottom().into(),
                width: area.size.width.into(),
                height: area.size.height.into(),
            },
            fill,
        }
    }

    fn menu_options(&mut self, menu_id: &str, prefix: &str) -> Vec<(String, String)> {
        self.host
            .displayed_descendants(menu_id)
            .into_iter()
            .filter(|(key, _)| key.starts_with(prefix))
            .map(|(key, _)| {
                let text = self.host.named_text(&key).unwrap_or_default();
                (key, text)
            })
            .collect()
    }
}

impl ToolbarDriver for Desktop {
    fn open_toolbar(&mut self) {
        self.choose_side("gallery");
    }

    fn search_sidebar(&mut self, query: &str) {
        self.click_exact("panel-side-search");
        for ch in query.chars() {
            self.host.press_key(&ch.to_string());
        }
        self.host.press_key("enter");
        self.host.redraw();
    }

    fn choose_toolbar_from_sidebar(&mut self) {
        self.choose_side("panel");
    }

    fn click(&mut self, id: &str) {
        self.click_exact(id);
    }

    fn try_click(&mut self, id: &str) {
        self.try_click_exact(id);
    }

    fn focus(&mut self, id: &str) {
        assert!(self.host.focus_named(id), "Focus {id}");
        self.host.redraw();
    }

    fn press_arrow(&mut self, arrow: Arrow) {
        let key = match arrow {
            Arrow::Right => "right",
            Arrow::Left => "left",
        };
        self.host.press_key(key);
        self.host.redraw();
    }

    fn type_into(&mut self, id: &str, text: &str) {
        self.click_exact(id);
        for ch in text.chars() {
            self.host.press_key(&ch.to_string());
        }
        self.host.redraw();
    }

    fn try_type_into(&mut self, id: &str, text: &str) {
        self.try_click_exact(id);
        for ch in text.chars() {
            self.host.press_key(&ch.to_string());
        }
        self.host.redraw();
    }

    fn press_enter(&mut self) {
        self.host.press_key("enter");
        self.host.redraw();
    }

    fn open_size_menu(&mut self) {
        self.click_exact("toolbar-size");
    }

    fn choose_size(&mut self, size: ToolbarSize) {
        let id = match size {
            ToolbarSize::XSmall => "toolbar-size-xsmall",
            ToolbarSize::Small => "toolbar-size-small",
            ToolbarSize::Medium => "toolbar-size-medium",
        };
        self.click_exact(id);
    }

    fn toggle_disabled(&mut self) {
        self.click_exact("toolbar-option-disabled");
    }

    fn toggle_dark_theme(&mut self) {
        self.click_exact("catalog-theme");
    }

    fn resize(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
        self.host.resize(size(px(width), px(height)));
        self.host.redraw();
    }

    #[expect(
        clippy::too_many_lines,
        reason = "The snapshot reads every named toolbar control in one frame"
    )]
    fn read(&mut self) -> Page {
        let paint = self.host.painted_quads();
        let size_menu_open = self.host.named_bounds("toolbar-size-menu").is_some();
        let size_menu_items = if size_menu_open {
            self.host
                .displayed_descendants("toolbar-size-menu")
                .into_iter()
                .filter(|(key, _)| {
                    key.starts_with("toolbar-size-") && key != "toolbar-size-divider"
                        || key == "toolbar-option-disabled"
                })
                .map(|(key, _)| {
                    let face = self.face(&key, &paint);
                    (key, face)
                })
                .collect()
        } else {
            Vec::new()
        };
        let size_menu_has_divider = self.host.named_bounds("toolbar-size-divider").is_some();

        let dividers = [
            "toolbar-divider-1",
            "toolbar-divider-2",
            "toolbar-divider-3",
        ]
        .into_iter()
        .map(|id| self.face(id, &paint))
        .filter(|face| face.present)
        .collect();

        let mixed_dividers = self
            .host
            .displayed_descendants("toolbar-mixed")
            .into_iter()
            .filter(|(key, _)| key.contains("divider") || key.contains("separator"))
            .count();

        let default_visible_texts = self
            .host
            .displayed_descendants("toolbar-default")
            .into_iter()
            .filter_map(|(key, _)| {
                let text = self.host.named_text(&key)?;
                let trimmed = text.trim();
                (!trimmed.is_empty()).then(|| trimmed.to_owned())
            })
            .collect();

        let font_menu_open = self.host.named_bounds("toolbar-font-menu").is_some();
        let font_options = if font_menu_open {
            self.menu_options("toolbar-font-menu", "toolbar-font-")
        } else {
            Vec::new()
        };

        let market_menu_open = self.host.named_bounds("toolbar-market-menu").is_some();
        let market_options = if market_menu_open {
            self.menu_options("toolbar-market-menu", "toolbar-market-")
        } else {
            Vec::new()
        };

        let order_menu_open = self
            .host
            .named_bounds("toolbar-order-status-menu")
            .is_some();
        let order_options = if order_menu_open {
            self.menu_options("toolbar-order-status-results", "toolbar-order-status-")
        } else {
            Vec::new()
        };

        Page {
            title: self.host.named_text("panel-title").unwrap_or_default(),
            description: self
                .host
                .named_text("panel-description")
                .unwrap_or_default(),
            status: self
                .host
                .named_text("panel-status-name")
                .unwrap_or_default(),
            sidebar_search: self
                .host
                .named_value("panel-side-search")
                .or_else(|| self.host.draft_value("panel-side-search"))
                .unwrap_or_default(),
            sidebar_highlighted: self.host.selected_flag("panel-side-Toolbar"),
            dark: self.host.is_dark(),

            default_heading: self
                .host
                .named_text("toolbar-default-heading")
                .unwrap_or_default(),
            default_description: self
                .host
                .named_text("toolbar-default-description")
                .unwrap_or_default(),
            mixed_heading: self
                .host
                .named_text("toolbar-mixed-heading")
                .unwrap_or_default(),
            mixed_description: self
                .host
                .named_text("toolbar-mixed-description")
                .unwrap_or_default(),

            size_trigger: self.face("toolbar-size", &paint),
            size_menu_open,
            size_menu_items,
            size_menu_has_divider,

            default_bar: self.face("toolbar-default", &paint),
            mixed_bar: self.face("toolbar-mixed", &paint),
            dividers,
            mixed_dividers,

            group_document: self.face("toolbar-group-document", &paint),
            group_history: self.face("toolbar-group-history", &paint),
            group_formatting: self.face("toolbar-group-formatting", &paint),

            new_cmd: self.face("toolbar-new", &paint),
            save_cmd: self.face("toolbar-save", &paint),
            undo_cmd: self.face("toolbar-undo", &paint),
            redo_cmd: self.face("toolbar-redo", &paint),
            bold: self.face("toolbar-bold", &paint),
            italic: self.face("toolbar-italic", &paint),
            underline: self.face("toolbar-underline", &paint),

            new_icon: self.host.image_source("toolbar-new-icon"),
            save_icon: self.host.image_source("toolbar-save-icon"),
            undo_icon: self.host.image_source("toolbar-undo-icon"),
            redo_icon: self.host.image_source("toolbar-redo-icon"),
            search_icon: self.host.image_source("toolbar-search-icon"),
            refresh_icon: self.host.image_source("toolbar-refresh-icon"),
            configure_icon: self.host.image_source("toolbar-configure-columns-icon"),

            font_picker: self.face("toolbar-font", &paint),
            font_trigger: self.face("toolbar-font-trigger", &paint),
            font_label: self
                .host
                .named_text("toolbar-font-label")
                .unwrap_or_default(),
            font_menu_open,
            font_options,

            search_input: self.face("toolbar-search", &paint),
            market_picker: self.face("toolbar-market", &paint),
            market_trigger: self.face("toolbar-market-trigger", &paint),
            market_label: self
                .host
                .named_text("toolbar-market-label")
                .unwrap_or_default(),
            market_menu_open,
            market_options,

            order_picker: self.face("toolbar-order-status", &paint),
            order_trigger: self.face("toolbar-order-status-trigger", &paint),
            order_label: self
                .host
                .named_text("toolbar-order-status-label")
                .unwrap_or_default(),
            order_menu_open,
            order_options,

            refresh_cmd: self.face("toolbar-refresh", &paint),
            configure_cmd: self.face("toolbar-configure-columns", &paint),

            focused: self.host.focused_name(),
            default_visible_texts,
        }
    }
}
