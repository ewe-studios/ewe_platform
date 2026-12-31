//! Provide Given, When, and Then steps for the Diff gallery scenarios.

use super::protocol::{DiffPanel, Input, Rect};

pub(super) struct DiffDsl<'a, D>(&'a mut D);

impl<'a, D: DiffPanel> DiffDsl<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self(driver)
    }

    pub(super) async fn given_diff_is_open(&mut self) {
        assert!(self.0.act(Input::OpenDiff).await, "Open Diff");
    }

    pub(super) async fn when_i_activate(&mut self, target: &'static str) {
        assert!(
            self.0.act(Input::Activate(target)).await,
            "Activate {target}"
        );
    }

    pub(super) async fn when_i_open_example(&mut self, index: usize) {
        let ex = match index {
            0 => "diff-ex-0",
            1 => "diff-ex-1",
            2 => "diff-ex-2",
            3 => "diff-ex-3",
            4 => "diff-ex-4",
            5 => "diff-ex-5",
            6 => "diff-ex-6",
            7 => "diff-ex-7",
            8 => "diff-ex-8",
            9 => "diff-ex-9",
            10 => "diff-ex-10",
            _ => panic!("Invalid example index {index}"),
        };
        self.when_i_activate("diff-options").await;
        self.when_i_activate("diff-sub-example").await;
        self.when_i_activate(ex).await;
    }

    pub(super) async fn when_i_open_option(&mut self, submenu: &'static str, item: &'static str) {
        self.when_i_activate("diff-options").await;
        self.when_i_activate(submenu).await;
        self.when_i_activate(item).await;
    }

    pub(super) async fn when_i_search(&mut self, query: &'static str) {
        assert!(self.0.act(Input::TypeSearch(query)).await, "Search {query}");
    }

    pub(super) async fn when_i_focus(&mut self, target: &'static str) {
        assert!(self.0.act(Input::Focus(target)).await, "Focus {target}");
    }

    pub(super) async fn when_i_hover(&mut self, target: &'static str) {
        assert!(self.0.act(Input::Hover(target)).await, "Hover {target}");
    }

    pub(super) async fn when_i_press(&mut self, key: &'static str) {
        assert!(self.0.act(Input::PressKey(key)).await, "Press {key}");
    }

    pub(super) async fn when_i_select_range(&mut self, first: &'static str, last: &'static str) {
        assert!(
            self.0.act(Input::SelectRange(first, last)).await,
            "Select range {first}..={last}"
        );
    }

    pub(super) async fn when_i_toggle_theme(&mut self) {
        assert!(self.0.act(Input::ToggleTheme).await, "Toggle theme");
    }

    pub(super) async fn then_text(&mut self, name: &str, expected: &str) {
        assert_eq!(self.0.text(name).await.as_deref(), Some(expected), "{name}");
    }

    pub(super) async fn then_placeholder(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.0.placeholder(name).await.as_deref(),
            Some(expected),
            "{name} placeholder"
        );
    }

    pub(super) async fn then_present(&mut self, name: &str, present: bool) {
        assert_eq!(
            self.0.has_node(name).await,
            present,
            "{name} present={present}"
        );
    }

    pub(super) async fn then_enabled(&mut self, name: &str, enabled: bool) {
        assert_eq!(self.0.enabled(name).await, Some(enabled), "{name} enabled");
    }

    pub(super) async fn then_selected(&mut self, name: &str, selected: bool) {
        assert_eq!(
            self.0.selected(name).await,
            Some(selected),
            "{name} selected"
        );
    }

    pub(super) async fn then_checked(&mut self, name: &str, checked: bool) {
        assert_eq!(self.0.checked(name).await, Some(checked), "{name} checked");
    }

    pub(super) async fn then_has_class(&mut self, name: &str, class: &str, expected: bool) {
        assert_eq!(
            self.0.has_class(name, class).await,
            expected,
            "{name} class {class}={expected}"
        );
    }

    pub(super) async fn then_bounds(&mut self, name: &str) -> Rect {
        self.0
            .bounds(name)
            .await
            .unwrap_or_else(|| panic!("Measure {name}"))
    }

    pub(super) async fn then_fill(&mut self, name: &str) -> [u8; 3] {
        self.0
            .fill_color(name)
            .await
            .unwrap_or_else(|| panic!("Read fill color for {name}"))
    }

    pub(super) async fn then_clipboard(&mut self, expected: &str) {
        assert_eq!(self.0.clipboard().await.as_deref(), Some(expected));
    }

    pub(super) async fn then_tooltip(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.0.tooltip_label(name).await.as_deref(),
            Some(expected),
            "{name} tooltip"
        );
    }
}
