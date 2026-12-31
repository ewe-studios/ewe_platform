//! Provide domain steps for the `ThemeColors` acceptance specification.

use super::protocol::{Input, Rect, ThemeColorsPanel};

pub(super) struct ThemeColorsSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: ThemeColorsPanel> ThemeColorsSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(
            self.panel.act(Input::OpenThemeColors).await,
            "Open ThemeColors"
        );
    }

    pub(super) async fn click(&mut self, name: &'static str) {
        assert!(self.panel.act(Input::Click(name)).await, "Click {name}");
    }

    pub(super) async fn context_menu(
        &mut self,
        target: &'static str,
        fallback_trigger: &'static str,
    ) {
        assert!(
            self.panel
                .act(Input::ContextClick(target, fallback_trigger))
                .await,
            "Open context menu for {target}"
        );
    }

    pub(super) async fn hover(&mut self, name: &'static str) {
        assert!(self.panel.act(Input::Hover(name)).await, "Hover {name}");
    }

    pub(super) async fn search(&mut self, query: &'static str) {
        assert!(
            self.panel.act(Input::Search(query)).await,
            "Search `{query}`"
        );
    }

    pub(super) async fn clear_search(&mut self) {
        assert!(self.panel.act(Input::ClearSearch).await, "Clear search");
    }

    pub(super) async fn scroll_samples(&mut self, offset: f32) {
        assert!(
            self.panel.act(Input::ScrollSamplePane(offset)).await,
            "Scroll sample pane to {offset}"
        );
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Text on {name}"
        );
    }

    pub(super) async fn expect_value(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.value(name).await.as_deref(),
            Some(expected),
            "Value on {name}"
        );
    }

    pub(super) async fn expect_placeholder(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.placeholder(name).await.as_deref(),
            Some(expected),
            "Placeholder on {name}"
        );
    }

    pub(super) async fn expect_menu_checked(&mut self, name: &str, expected: bool) {
        assert_eq!(
            self.panel.menu_checked(name).await,
            Some(expected),
            "Menu check mark on {name}"
        );
    }

    pub(super) async fn expect_icon_suffix(&mut self, name: &str, suffix: &str) {
        let src = self
            .panel
            .image_source(name)
            .await
            .unwrap_or_else(|| panic!("Icon source on {name}"));
        assert!(
            src.ends_with(suffix),
            "Expected icon {name} source `{src}` to end with `{suffix}`"
        );
    }

    pub(super) async fn expect_clipboard(&mut self, expected: &str) {
        assert_eq!(
            self.panel.clipboard().await.as_deref(),
            Some(expected),
            "Clipboard text"
        );
    }

    pub(super) async fn expect_dark_window(&mut self, expected: bool) {
        assert_eq!(
            self.panel.is_dark_window().await,
            expected,
            "Window dark state"
        );
    }

    pub(super) async fn checker_color(&mut self, row: u16, col: u16) -> u32 {
        self.panel
            .checker_color(row, col)
            .await
            .unwrap_or_else(|| panic!("Checker square ({row}, {col}) color"))
    }

    pub(super) async fn checker_points(&mut self, row: u16, col: u16) -> Vec<[f32; 2]> {
        self.panel
            .checker_bounds(row, col)
            .await
            .unwrap_or_else(|| panic!("Checker square ({row}, {col}) points"))
    }

    pub(super) async fn swatch_color(&mut self, slug: &str) -> u32 {
        self.panel
            .swatch_color(slug)
            .await
            .unwrap_or_else(|| panic!("Swatch color for `{slug}`"))
    }

    pub(super) async fn has_node(&mut self, name: &str) -> bool {
        self.panel.has_node(name).await
    }

    pub(super) async fn bounds(&mut self, name: &str) -> Rect {
        self.panel
            .bounds(name)
            .await
            .unwrap_or_else(|| panic!("Measure {name}"))
    }
}
