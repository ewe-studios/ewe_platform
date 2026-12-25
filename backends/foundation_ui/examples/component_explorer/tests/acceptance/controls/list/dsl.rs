//! Provide domain steps for the `List` acceptance specification.

use super::protocol::{Input, ListPanel, Rect};

pub(super) struct ListSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: ListPanel> ListSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenList).await, "Open List");
    }

    pub(super) async fn click(&mut self, name: &'static str) {
        assert!(self.panel.act(Input::Click(name)).await, "Click {name}");
    }

    pub(super) async fn type_search(&mut self, text: &'static str) {
        assert!(
            self.panel.act(Input::TypeSearch(text)).await,
            "Type search `{text}`"
        );
    }

    pub(super) async fn press(&mut self, key: &'static str) {
        assert!(self.panel.act(Input::Key(key)).await, "Press {key}");
    }

    pub(super) async fn right_click(&mut self, name: &'static str) {
        assert!(
            self.panel.act(Input::RightClick(name)).await,
            "Right click {name}"
        );
    }

    pub(super) async fn click_outside(&mut self) {
        assert!(self.panel.act(Input::ClickOutside).await, "Click outside");
    }

    pub(super) async fn wait_one_second(&mut self) {
        assert!(
            self.panel.act(Input::AdvanceOneSecond).await,
            "Advance 1 second"
        );
    }

    pub(super) async fn scroll_bottom(&mut self, viewport: &'static str) {
        assert!(
            self.panel.act(Input::ScrollToBottom(viewport)).await,
            "Scroll {viewport} to bottom"
        );
    }

    pub(super) async fn scroll_by(&mut self, viewport: &'static str, delta_y: f32) {
        assert!(
            self.panel.act(Input::ScrollBy(viewport, delta_y)).await,
            "Scroll {viewport} by {delta_y}"
        );
    }

    pub(super) async fn drag_above(&mut self, source: &'static str, target: &'static str) {
        assert!(
            self.panel.act(Input::DragAboveCenter(source, target)).await,
            "Drag {source} above {target}"
        );
    }

    pub(super) async fn drag_below(&mut self, source: &'static str, target: &'static str) {
        assert!(
            self.panel.act(Input::DragBelowCenter(source, target)).await,
            "Drag {source} below {target}"
        );
    }

    pub(super) async fn drag_outside(&mut self, source: &'static str) {
        assert!(
            self.panel.act(Input::DragOutside(source)).await,
            "Drag {source} outside"
        );
    }

    pub(super) async fn hover_drag_above(&mut self, source: &'static str, target: &'static str) {
        assert!(
            self.panel.act(Input::HoverDragAbove(source, target)).await,
            "Hover drag {source} above {target}"
        );
    }

    pub(super) async fn hover_drag_below(&mut self, source: &'static str, target: &'static str) {
        assert!(
            self.panel.act(Input::HoverDragBelow(source, target)).await,
            "Hover drag {source} below {target}"
        );
    }

    pub(super) async fn cancel_drag(&mut self) {
        assert!(
            self.panel.act(Input::CancelActiveDrag).await,
            "Cancel active drag"
        );
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Text on {name}"
        );
    }

    pub(super) async fn expect_draft(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.draft(name).await.as_deref(),
            Some(expected),
            "Draft on {name}"
        );
    }

    pub(super) async fn expect_placeholder(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.placeholder(name).await.as_deref(),
            Some(expected),
            "Placeholder on {name}"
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

    pub(super) async fn has_node(&mut self, name: &str) -> bool {
        self.panel.has_node(name).await
    }

    pub(super) async fn enabled(&mut self, name: &str) -> Option<bool> {
        self.panel.enabled(name).await
    }

    pub(super) async fn bounds(&mut self, name: &str) -> Rect {
        self.panel
            .bounds(name)
            .await
            .unwrap_or_else(|| panic!("Measure {name}"))
    }

    pub(super) async fn selected(&mut self, name: &str) -> Option<bool> {
        self.panel.selected_flag(name).await
    }

    pub(super) async fn checked(&mut self, name: &str) -> Option<bool> {
        self.panel.checked_flag(name).await
    }

    pub(super) async fn text_color(&mut self, name: &str) -> Option<String> {
        self.panel.text_color(name).await
    }

    pub(super) async fn has_blue_insertion_line(&mut self, row_id: &str) -> bool {
        self.panel.has_blue_insertion_line(row_id).await
    }
}
