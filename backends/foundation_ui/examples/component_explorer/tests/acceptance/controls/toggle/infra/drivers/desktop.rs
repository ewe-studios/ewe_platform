use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use std::future::{ready, Future};

use super::super::super::protocol::{Choice, PressedButton, Route, Size, Summary, TogglePanel};
use crate::simulated_toggle::{click, reveal};

pub(crate) struct DesktopToggle(HeadlessDesktop);

impl DesktopToggle {
    pub(crate) async fn setup(server: bool) -> Self {
        Self(crate::explorer(server).await)
    }
}

fn choice_name(choice: Choice) -> &'static str {
    match choice {
        Choice::GalleryPreview => "gallery-toggle-preview",
        Choice::GalleryFavorite => "gallery-toggle-favorite",
        Choice::Preview => "toggle-preview",
        Choice::Favorite => "toggle-favorite",
        Choice::Day => "toggle-day",
        Choice::Week => "toggle-week",
        Choice::Month => "toggle-month",
        Choice::Compact => "toggle-compact",
        Choice::Comfortable => "toggle-comfortable",
        Choice::Spacious => "toggle-spacious",
        Choice::Bold => "toggle-bold",
        Choice::Italic => "toggle-italic",
        Choice::Code => "toggle-code",
        Choice::GhostBell => "toggle-ghost-bell",
        Choice::GhostInbox => "toggle-ghost-inbox",
        Choice::GhostCheck => "toggle-ghost-check",
        Choice::OutlineBell => "toggle-outline-bell",
        Choice::OutlineInbox => "toggle-outline-inbox",
        Choice::OutlineCheck => "toggle-outline-check",
    }
}

fn size_name(size: Size) -> &'static str {
    match size {
        Size::ExtraSmall => "toggle-size-xsmall",
        Size::Small => "toggle-size-small",
        Size::Medium => "toggle-size-medium",
        Size::Large => "toggle-size-large",
    }
}

impl TogglePanel for DesktopToggle {
    fn enter(&mut self, route: Route) -> impl Future<Output = bool> {
        let name = match route {
            Route::Components => "catalog-components",
            Route::Detail => "Toggle",
            Route::Back => "panel-back",
        };
        let accepted = self.0.enter_named(name);
        self.0.redraw();
        ready(accepted)
    }

    async fn filter_components(&mut self, query: &str) {
        crate::type_into(&mut self.0, "component-search", query);
    }

    async fn use_narrow_window(&mut self) {
        self.0.resize(size(px(640.), px(760.)));
    }

    async fn click_choice(&mut self, choice: Choice) {
        click(&mut self.0, choice_name(choice));
    }

    fn focus_choice(&mut self, choice: Choice) -> impl Future<Output = bool> {
        let name = choice_name(choice);
        if !matches!(choice, Choice::GalleryPreview) {
            reveal(&mut self.0, name);
        }
        ready(self.0.focus_named(name))
    }

    async fn press_space(&mut self) {
        self.0.press_key("space");
        self.0.redraw();
    }

    async fn click_size(&mut self, size: Size) {
        click(&mut self.0, size_name(size));
    }

    fn reset(&mut self) -> impl Future<Output = bool> {
        let accepted = self.0.enter_named("toggle-reset");
        self.0.redraw();
        ready(accepted)
    }

    fn checked(&mut self, choice: Choice) -> impl Future<Output = Option<bool>> {
        ready(self.0.checked_flag(choice_name(choice)))
    }

    fn selected(&mut self, size: Size) -> impl Future<Output = Option<bool>> {
        ready(self.0.selected_flag(size_name(size)))
    }

    fn summary(&mut self, summary: Summary) -> impl Future<Output = Option<String>> {
        let name = match summary {
            Summary::Period => "toggle-current-period",
            Summary::Formatting => "toggle-current-formatting",
        };
        ready(self.0.named_text(name))
    }

    fn pressed_buttons(&mut self) -> impl Future<Output = Vec<PressedButton>> {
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
                .filter(|aria| aria["role"] == "Button")
                .filter_map(|aria| {
                    let label = aria["label"].as_str()?.to_owned();
                    let pressed = match aria["toggled"].as_str()? {
                        "True" => true,
                        "False" => false,
                        _ => return None,
                    };
                    Some(PressedButton { label, pressed })
                })
                .collect(),
        )
    }
}
