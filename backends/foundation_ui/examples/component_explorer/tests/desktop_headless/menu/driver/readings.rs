//! Extract rendered text, relative positions, checks and clipping.
use super::{Area, Desktop, Page};
use crate::menu::protocol::{Item, Panel, Side};
use foundation_ui_native::desktop::{px, size};
use gpui::point;
impl Desktop {
    fn text(&mut self, name: &str) -> String {
        self.host.named_text(name).unwrap_or_default()
    }
    fn rect(&self, name: &str) -> [f32; 4] {
        self.host.named_bounds(name).map_or([f32::NAN; 4], |b| {
            [b.left(), b.top(), b.size.width, b.size.height].map(Into::into)
        })
    }
    fn art(&self, id: &str) -> String {
        self.host
            .image_source(id)
            .and_then(|path| path.rsplit('/').next().map(str::to_owned))
            .unwrap_or_default()
    }
    fn item(&mut self, name: &str, clip: Area) -> Item {
        let key = format!("{name}-label");
        let detail = format!("{name}-detail");
        let icon = format!("{name}-icon");
        let label = self.host.named_bounds(&key);
        let suffix = self.host.named_bounds(&detail);
        let check = self.host.named_bounds(&format!("{name}-check"));
        let area = self.host.named_bounds(name);
        let mark = check.zip(label).map(|(glyph, words)| {
            if glyph.center().x < words.center().x {
                Side::Left
            } else {
                Side::Right
            }
        });
        let visible = area.is_some_and(|a| {
            a.left() >= clip.left()
                && a.right() <= clip.right()
                && a.top() >= clip.top()
                && a.bottom() <= clip.bottom()
        });
        Item {
            right: area.map_or(f32::NAN, |b| b.right().into()),
            middle: area.map_or(f32::NAN, |b| b.center().y.into()),
            name: if name.starts_with("menu-separator-") {
                String::from("|")
            } else {
                self.text(&key)
            },
            detail: self.text(&detail),
            icon: self.art(&icon),
            size: self
                .host
                .named_bounds(&icon)
                .map_or(0., |a| a.size.width.into()),
            color: self.host.named_text_color(&key),
            enabled: self.host.named_enabled(name).unwrap_or_default(),
            visible,
            external: self.art(&format!("{name}-external")),
            arrow: self.art(&format!("{name}-arrow")),
            mark,
            detail_below: label
                .zip(suffix)
                .is_some_and(|(a, b)| b.top() >= a.bottom()),
        }
    }
    fn read_panel(&mut self, name: &str) -> Option<Panel> {
        let panel = self.host.named_bounds(name)?;
        let window = Area::new(point(px(0.), px(0.)), size(px(1141.), px(1399.)));
        let clip = window.intersect(&panel);
        let view = if name == "menu-popup" {
            self.host
                .named_bounds("menu-scroll")
                .map_or(clip, |area| area.intersect(&clip))
        } else {
            clip
        };
        let ids = self.host.displayed_descendants(name);
        let mut rows = Vec::new();
        for (id, _) in ids {
            if id.starts_with("menu-separator-") {
                rows.push(self.item(&id, view));
            } else if let Some(parent) = id
                .strip_suffix("-label")
                .filter(|n| n.starts_with("menu-item-"))
                .filter(|_| self.host.named_text(&id).is_some())
            {
                rows.push(self.item(parent, view));
            }
        }
        Some(Panel {
            left: panel.left().into(),
            top: panel.top().into(),
            width: panel.size.width.into(),
            height: panel.size.height.into(),
            rows,
        })
    }
    pub(super) fn capture(&mut self) -> Page {
        let mut panels = Vec::new();
        if let Some(root) = self.read_panel("menu-popup") {
            panels.push(root);
        }
        for level in 1..=4 {
            if let Some(panel) = self.read_panel(&format!("menu-popup-{level}")) {
                panels.push(panel);
            }
        }
        let sections = ["popup", "context", "scrollable"]
            .map(|key| {
                let prefix = format!("menu-{key}");
                (
                    self.text(&format!("{prefix}-heading")),
                    self.text(&format!("{prefix}-description")),
                    self.rect(&format!("{prefix}-frame")),
                )
            })
            .into_iter()
            .filter(|(_, _, rect)| rect[0].is_finite())
            .collect();
        let triggers = ["menu-edit", "menu-destructive", "menu-long", "menu-short"]
            .map(|name| (self.text(name), self.rect(name)))
            .into_iter()
            .collect();
        let regions = (1..=3)
            .map(|i| {
                let id = format!("menu-context-{i}");
                (self.text(&format!("{id}-label")), self.rect(&id))
            })
            .collect();
        Page {
            title: self.text("panel-title"),
            description: self.text("panel-description"),
            sections,
            motion: self.motion.clone(),
            edit_focused: self.host.focused_name().as_deref() == Some("menu-edit"),
            triggers,
            regions,
            hint: self.text("menu-context-1-hint"),
            report: self.host.named_text("menu-result"),
            selected: self
                .host
                .displayed_descendants("panel-side-scroll")
                .into_iter()
                .find(|(name, _)| self.host.selected_flag(name) == Some(true))
                .and_then(|(name, _)| self.host.named_text(&name))
                .unwrap_or_default(),
            query: self
                .host
                .draft_value("panel-side-search")
                .or_else(|| self.host.named_value("panel-side-search"))
                .unwrap_or_default(),
            status: self.text("panel-status-name"),
            panels,
            links: self.links.clone(),
            destinations: self.destinations.clone(),
        }
    }
}
