//! Define the 19 Dock acceptance scenarios shared across desktop modes.

use super::{
    dsl::DockSteps,
    protocol::{DockPanel, DropTarget, Input},
};

pub(super) struct DockSpec<'a, P> {
    panel: &'a mut P,
}

fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() <= 2.0
}

impl<'a, P: DockPanel> DockSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open_dock(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        assert!(s.has_node("dock-group-left").await);
        assert!(s.has_node("dock-group-editor").await);
        assert!(s.has_node("dock-group-preview").await);
        assert!(s.has_node("dock-group-bottom").await);
        assert!(s.has_node("dock-group-right").await);
        s.expect_text(
            "dock-body-explorer-text",
            "Drag this tab into the center to open it beside the editor.",
        )
        .await;
        s.expect_text(
            "dock-body-editor-text",
            "Drop a tab near an edge to split this group.",
        )
        .await;
        s.expect_text(
            "dock-body-preview-text",
            "Drag the divider to resize the two center groups.",
        )
        .await;
        s.expect_text(
            "dock-body-outline-text",
            "Side docks resize from their inner edge and collapse from the tab bar.",
        )
        .await;
        s.expect_text(
            "dock-body-terminal-text",
            "The bottom dock shares the workspace column.",
        )
        .await;
        for group in ["left", "editor", "preview", "bottom", "right"] {
            assert!(s.has_node(&format!("dock-menu-{group}")).await);
        }
        assert_eq!(
            s.image_source("dock-toggle-left-icon").await.as_deref(),
            Some("/explorer-media/panel-left.svg")
        );
        assert_eq!(
            s.image_source("dock-toggle-right-icon").await.as_deref(),
            Some("/explorer-media/panel-right.svg")
        );
        assert_eq!(
            s.image_source("dock-toggle-bottom-icon").await.as_deref(),
            Some("/explorer-media/panel-bottom.svg")
        );
        let left = s.bounds("dock-group-left").await;
        let bottom = s.bounds("dock-group-bottom").await;
        let right = s.bounds("dock-group-right").await;
        assert!(bottom.left >= left.left + left.width - 1.0);
        assert!(bottom.left + bottom.width <= right.left + 1.0);
    }

    pub(super) async fn choose_search(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("dock-tab-search")).await);
        s.expect_text(
            "dock-body-search-text",
            "Two panels can share one tab group.",
        )
        .await;
        assert!(!s.has_node("dock-body-explorer").await);
        assert!(s.has_node("dock-tab-explorer").await);
    }

    pub(super) async fn choose_problems(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("dock-tab-problems")).await);
        s.expect_text("dock-body-problems-text", "No problems detected.")
            .await;
        assert!(s.has_node("dock-body-editor").await);
    }

    pub(super) async fn drag_explorer_into_editor_center(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        s.drag_panel("dock-tab-explorer", "dock-group-editor", DropTarget::Center)
            .await;
        assert!(s.has_node("dock-tab-explorer").await);
        assert!(s.has_node("dock-tab-editor").await);
        assert!(s.has_node("dock-tab-search").await);
        s.expect_text(
            "dock-body-explorer-text",
            "Drag this tab into the center to open it beside the editor.",
        )
        .await;
        let left = s.bounds("dock-group-left").await;
        let explorer = s.bounds("dock-tab-explorer").await;
        assert!(explorer.left >= left.left + left.width);
    }

    pub(super) async fn drop_tab_at_edge(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        s.drag_panel("dock-tab-explorer", "dock-group-editor", DropTarget::Center)
            .await;
        s.drag_panel(
            "dock-tab-explorer",
            "dock-group-editor",
            DropTarget::RightEdge,
        )
        .await;
        assert!(s.has_node("dock-group-editor").await);
        assert!(s.has_node("dock-group-split-1").await);
        assert!(s.has_node("dock-body-explorer").await);
    }

    pub(super) async fn drag_center_divider(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        let editor_before = s.bounds("dock-group-editor").await;
        let preview_before = s.bounds("dock-group-preview").await;
        s.drag_divider("dock-divider-center", 40.0, 0.0).await;
        let editor_after = s.bounds("dock-group-editor").await;
        let preview_after = s.bounds("dock-group-preview").await;
        assert!(near(editor_after.width - editor_before.width, 40.0));
        assert!(near(preview_before.width - preview_after.width, 40.0));
        assert!(s.has_node("dock-body-editor").await);
        assert!(s.has_node("dock-body-preview").await);
    }

    pub(super) async fn collapse_side_dock(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        let center_before = s.bounds("dock-center-area").await;
        assert!(s.act(Input::Enter("dock-toggle-right")).await);
        assert!(!s.has_node("dock-group-right").await);
        assert_eq!(
            s.image_source("dock-toggle-right-icon").await.as_deref(),
            Some("/explorer-media/panel-right-open.svg")
        );
        let center_after = s.bounds("dock-center-area").await;
        assert!(near(center_after.width - center_before.width, 200.0));

        assert!(s.act(Input::Enter("dock-toggle-right")).await);
        assert!(s.has_node("dock-group-right").await);
        let right = s.bounds("dock-group-right").await;
        assert!(near(right.width, 200.0));
    }

    pub(super) async fn choose_restore_layout(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        s.drag_divider("dock-divider-center", 40.0, 0.0).await;
        let saved_editor = s.bounds("dock-group-editor").await;
        assert!(s.act(Input::Enter("dock-tab-search")).await);
        assert!(s.act(Input::Enter("dock-tab-problems")).await);
        assert!(s.act(Input::Enter("dock-save-layout")).await);

        assert!(s.act(Input::Enter("dock-tab-explorer")).await);
        assert!(s.act(Input::Enter("dock-tab-terminal")).await);
        s.drag_panel("dock-tab-preview", "dock-group-editor", DropTarget::Center)
            .await;
        assert!(!s.has_node("dock-group-preview").await);

        assert!(s.act(Input::Enter("dock-restore-layout")).await);
        assert!(s.has_node("dock-group-preview").await);
        assert!(s.has_node("dock-body-search").await);
        assert!(s.has_node("dock-body-problems").await);
        let restored_editor = s.bounds("dock-group-editor").await;
        assert!(near(restored_editor.width, saved_editor.width));
    }

    pub(super) async fn try_to_move_tab_when_locked(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("dock-options")).await);
        assert!(s.act(Input::Enter("dock-opt-lock-layout")).await);
        assert!(s.act(Input::Enter("dock-options")).await);
        s.drag_panel("dock-tab-explorer", "dock-group-editor", DropTarget::Center)
            .await;
        let left = s.bounds("dock-group-left").await;
        let explorer = s.bounds("dock-tab-explorer").await;
        assert!(explorer.left < left.left + left.width);

        assert!(s.act(Input::Enter("dock-options")).await);
        assert!(s.act(Input::Enter("dock-opt-lock-layout")).await);
        assert!(s.act(Input::Enter("dock-options")).await);
        s.drag_panel("dock-tab-explorer", "dock-group-editor", DropTarget::Center)
            .await;
        let explorer_after = s.bounds("dock-tab-explorer").await;
        assert!(explorer_after.left >= left.left + left.width);
    }

    pub(super) async fn read_layout_choices(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("dock-options")).await);
        assert!(s.act(Input::Enter("dock-opt-panel-style")).await);
        assert!(s.has_node("dock-opt-style-auto").await);
        assert!(s.has_node("dock-opt-style-tabbar").await);
        assert!(s.act(Input::Enter("dock-opt-style-tabbar")).await);
        assert!(s.has_node("dock-tab-wrap-editor").await);
        assert!(s.act(Input::Enter("dock-opt-style-auto")).await);
        assert!(!s.has_node("dock-tab-wrap-editor").await);
        assert!(s.has_node("dock-title-editor").await);
    }

    pub(super) async fn compare_visible_headings_and_descriptions(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        s.expect_text("panel-title", "Dock").await;
        s.expect_text(
            "panel-description",
            "Drag tabs between groups or towards an edge to split the workspace.",
        )
        .await;
        let save = s.bounds("dock-save-layout").await;
        let restore = s.bounds("dock-restore-layout").await;
        let options = s.bounds("dock-options").await;
        assert!(save.left < restore.left && restore.left < options.left);
        assert!(near(save.top, restore.top) && near(restore.top, options.top));
    }

    pub(super) async fn compare_initial_panel_dimensions(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        let left = s.bounds("dock-group-left").await;
        let right = s.bounds("dock-group-right").await;
        let bottom = s.bounds("dock-group-bottom").await;
        let editor = s.bounds("dock-group-editor").await;
        let preview = s.bounds("dock-group-preview").await;
        assert!(near(left.width, 220.0));
        assert!(near(right.width, 200.0));
        assert!(near(bottom.height, 160.0));
        assert!(
            editor.width >= 195.0 && preview.width >= 225.0 && editor.width < preview.width,
            "Unexpected initial center split: editor={}, preview={}",
            editor.width,
            preview.width
        );
        assert!(
            (preview.width / editor.width - 320.0 / 278.0).abs() <= 0.05,
            "Unexpected initial center split ratio: editor={}, preview={}",
            editor.width,
            preview.width
        );

        assert!(s.act(Input::ResizeWindow(1400.0, 1399.0)).await);
        let preview_wide = s.bounds("dock-group-preview").await;
        assert!(near(preview_wide.width, 320.0));
    }

    pub(super) async fn read_all_seven_tab_bodies(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        s.expect_text(
            "dock-body-explorer-text",
            "Drag this tab into the center to open it beside the editor.",
        )
        .await;
        s.expect_text(
            "dock-body-editor-text",
            "Drop a tab near an edge to split this group.",
        )
        .await;
        s.expect_text(
            "dock-body-preview-text",
            "Drag the divider to resize the two center groups.",
        )
        .await;
        s.expect_text(
            "dock-body-outline-text",
            "Side docks resize from their inner edge and collapse from the tab bar.",
        )
        .await;
        s.expect_text(
            "dock-body-terminal-text",
            "The bottom dock shares the workspace column.",
        )
        .await;
        assert!(s.act(Input::Enter("dock-tab-search")).await);
        s.expect_text(
            "dock-body-search-text",
            "Two panels can share one tab group.",
        )
        .await;
        assert!(s.act(Input::Enter("dock-tab-problems")).await);
        s.expect_text("dock-body-problems-text", "No problems detected.")
            .await;
    }

    pub(super) async fn check_dock_options(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("dock-options")).await);
        assert!(s.act(Input::Enter("dock-opt-panel-style")).await);
        assert_eq!(s.checked("dock-opt-style-auto").await, Some(true));
        assert_eq!(s.checked("dock-opt-style-tabbar").await, Some(false));
        assert_eq!(s.checked("dock-opt-lock-layout").await, Some(false));
        assert_eq!(s.checked("dock-opt-tab-close").await, Some(false));
        assert_eq!(s.checked("dock-opt-collapsed-bottom").await, Some(true));
        assert_eq!(s.checked("dock-opt-split-lines").await, Some(true));
        assert_eq!(s.checked("dock-opt-dock-toggles").await, Some(true));
    }

    pub(super) async fn save_layout(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        assert_eq!(s.enabled("dock-restore-layout").await, Some(false));
        assert!(s.act(Input::Enter("dock-save-layout")).await);
        assert_eq!(s.enabled("dock-restore-layout").await, Some(true));
        assert!(s.has_node("dock-body-explorer").await);
        assert!(s.has_node("dock-body-editor").await);
        assert!(s.has_node("dock-body-preview").await);
        assert!(s.has_node("dock-body-outline").await);
        assert!(s.has_node("dock-body-terminal").await);
    }

    pub(super) async fn enable_tab_close_buttons(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("dock-options")).await);
        assert!(s.act(Input::Enter("dock-opt-panel-style")).await);
        assert!(s.act(Input::Enter("dock-opt-style-tabbar")).await);
        assert!(s.act(Input::Enter("dock-opt-tab-close")).await);
        assert!(s.act(Input::Enter("dock-options")).await);
        for panel in [
            "explorer", "search", "preview", "outline", "terminal", "problems",
        ] {
            assert!(s.has_node(&format!("dock-close-{panel}")).await);
        }
        assert!(!s.has_node("dock-close-editor").await);
        assert!(s.act(Input::Enter("dock-close-search")).await);
        assert!(!s.has_node("dock-tab-search").await);
        assert!(s.has_node("dock-body-explorer").await);
    }

    pub(super) async fn disable_collapsed_bottom_tab_bar(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("dock-toggle-bottom")).await);
        assert!(s.has_node("dock-tab-terminal").await);
        assert!(s.has_node("dock-tab-problems").await);
        assert!(!s.has_node("dock-body-terminal").await);
        let editor_collapsed = s.bounds("dock-group-editor").await;
        assert!(s.act(Input::Enter("dock-options")).await);
        assert!(s.act(Input::Enter("dock-opt-collapsed-bottom")).await);
        assert!(s.act(Input::Enter("dock-options")).await);
        assert!(!s.has_node("dock-group-bottom").await);
        let editor_expanded = s.bounds("dock-group-editor").await;
        assert!(editor_expanded.height > editor_collapsed.height);
    }

    pub(super) async fn disable_split_divider_lines(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        s.act(Input::HoverPoint(271.0, 61.0)).await;
        let div_before = s.bounds("dock-divider-center").await;
        let quads_before = s.quads().await;
        assert!(quads_before.iter().any(|q| near(q.width, 1.0)
            && (q.left - (div_before.left + 4.0)).abs() <= 1.0
            && q.height >= div_before.height - 2.0));

        let editor_before = s.bounds("dock-group-editor").await;
        let preview_before = s.bounds("dock-group-preview").await;
        assert!(s.act(Input::Enter("dock-options")).await);
        assert!(s.act(Input::Enter("dock-opt-split-lines")).await);
        assert!(s.act(Input::Enter("dock-options")).await);
        s.act(Input::HoverPoint(271.0, 61.0)).await;

        let editor_after = s.bounds("dock-group-editor").await;
        let preview_after = s.bounds("dock-group-preview").await;
        assert!(near(editor_before.width, editor_after.width));
        assert!(near(preview_before.width, preview_after.width));

        let quads_after = s.quads().await;
        assert!(!quads_after.iter().any(|q| near(q.width, 1.0)
            && (q.left - (div_before.left + 4.0)).abs() <= 1.0
            && q.height >= div_before.height - 2.0));

        s.drag_divider("dock-divider-center", 40.0, 0.0).await;
        let editor_dragged = s.bounds("dock-group-editor").await;
        assert!(near(editor_dragged.width - editor_after.width, 40.0));
    }

    pub(super) async fn disable_dock_toggle_buttons(&mut self) {
        let mut s = DockSteps::new(self.panel);
        s.open().await;
        assert!(s.has_node("dock-toggle-left").await);
        assert!(s.has_node("dock-toggle-right").await);
        assert!(s.has_node("dock-toggle-bottom").await);
        assert!(s.act(Input::Enter("dock-options")).await);
        assert!(s.act(Input::Enter("dock-opt-dock-toggles")).await);
        assert!(s.act(Input::Enter("dock-options")).await);
        assert!(!s.has_node("dock-toggle-left").await);
        assert!(!s.has_node("dock-toggle-right").await);
        assert!(!s.has_node("dock-toggle-bottom").await);
        assert!(s.has_node("dock-body-explorer").await);
        assert!(s.has_node("dock-body-editor").await);
        assert!(s.has_node("dock-body-preview").await);
        assert!(s.has_node("dock-body-outline").await);
        assert!(s.has_node("dock-body-terminal").await);
    }
}
