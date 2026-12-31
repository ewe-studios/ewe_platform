//! Verify all `Icon` acceptance scenarios against the Kit specification.

use super::{dsl::IconSteps, protocol::IconPanel};

pub(super) struct IconSpec<'a, P> {
    steps: IconSteps<'a, P>,
}

impl<'a, P: IconPanel> IconSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self {
            steps: IconSteps::new(panel),
        }
    }

    pub(super) async fn open_icon(&mut self) {
        self.steps.open().await;
        for id in [
            "icon-search",
            "icon-searching",
            "icon-actions",
            "icon-clone",
            "icon-set",
            "icon-color",
            "icon-buttons",
            "icon-custom",
        ] {
            assert!(self.steps.has_node(id).await, "Expected node {id}");
        }
        self.steps
            .expect_text(
                "icon-result",
                "Choose a button or menu item to try the icon slots.",
            )
            .await;
    }

    pub(super) async fn reject_legacy_icon_controls(&mut self) {
        self.steps.open().await;
        for legacy in ["icon-replace", "icon-ready", "icon-reset"] {
            assert!(
                !self.steps.has_node(legacy).await,
                "Legacy `{legacy}` absent"
            );
        }
        self.steps
            .expect_text(
                "icon-result",
                "Choose a button or menu item to try the icon slots.",
            )
            .await;
    }

    pub(super) async fn inspect_search_button_lens(&mut self) {
        self.steps.open().await;
        let glyph = self.steps.bounds("icon-search-glyph").await;
        assert!((glyph.width - 16.0).abs() <= 1.0);
        assert!((glyph.height - 16.0).abs() <= 1.0);

        let lens = self
            .steps
            .mark_points("icon-search-glyph", "search-lens")
            .await;
        assert_eq!(lens.len(), 5, "Circular Bezier lens has four quadrant arcs");
        assert!(
            (lens[0][0] - lens[4][0]).abs() <= 0.1 && (lens[0][1] - lens[4][1]).abs() <= 0.1,
            "Circular Bezier lens closes back to its starting point"
        );
        let handle = self
            .steps
            .mark_points("icon-search-glyph", "search-handle")
            .await;
        assert_eq!(handle.len(), 2);
        assert!(handle[1][0] > handle[0][0] && handle[1][1] > handle[0][1]);
    }

    pub(super) async fn choose_search(&mut self) {
        self.steps.open().await;
        self.steps.click("icon-search").await;
        self.steps
            .expect_text("icon-result", "Search selected from the button.")
            .await;
    }

    pub(super) async fn choose_search_in_the_menu(&mut self) {
        self.steps.open().await;
        self.steps.click("icon-actions").await;
        assert!(self.steps.has_node("icon-actions-search").await);
        self.steps.click("icon-actions-search").await;
        assert!(!self.steps.has_node("icon-actions-popup").await);
        self.steps
            .expect_text("icon-result", "Search selected from the menu.")
            .await;
    }

    pub(super) async fn compare_clone_and_entity(&mut self) {
        self.steps.open().await;
        self.steps.expect_text("icon-clone-label", "Clone").await;
        self.steps.expect_text("icon-entity-label", "Entity").await;
        let clone_box = self.steps.bounds("icon-clone-arrow").await;
        let entity_box = self.steps.bounds("icon-entity-arrow").await;
        assert!((clone_box.width - 24.0).abs() <= 1.0);
        assert!((entity_box.width - 24.0).abs() <= 1.0);
        assert!((clone_box.height - entity_box.height).abs() <= 1.0);

        for arrow in ["icon-clone-arrow", "icon-entity-arrow"] {
            let shaft = self.steps.mark_points(arrow, "arrow-shaft").await;
            assert_eq!(shaft.len(), 2);
            assert!(shaft[1][0] > shaft[0][0]);
            assert!((shaft[1][1] - shaft[0][1]).abs() <= 1.0);

            let head = self.steps.mark_points(arrow, "arrow-head").await;
            assert_eq!(head.len(), 3);
            assert!(head[1][0] > head[0][0] && head[1][0] > head[2][0]);
        }
    }

    pub(super) async fn compare_the_sizes_and_colors(&mut self) {
        self.steps.open().await;
        let small = self.steps.bounds("icon-svg-small").await;
        let large = self.steps.bounds("icon-svg-large").await;
        assert!((small.width - 14.0).abs() <= 1.0);
        assert!((large.width - 24.0).abs() <= 1.0);
        self.steps
            .expect_color("icon-color-maximize", "#16a34a")
            .await;
        self.steps
            .expect_color("icon-color-minimize", "#dc2626")
            .await;
        self.steps.expect_text("icon-custom-counter", "10").await;
    }

    pub(super) async fn read_the_six_section_headings(&mut self) {
        self.steps.open().await;
        let ids = [
            ("icon-svg-heading", "SVG bytes"),
            ("icon-clone-heading", "Cloning and views"),
            ("icon-set-heading", "Icons"),
            ("icon-color-heading", "Color"),
            ("icon-buttons-heading", "Icon Buttons"),
            ("icon-custom-heading", "Custom Size"),
        ];
        let mut prev_top = f32::NEG_INFINITY;
        for (id, text) in ids {
            self.steps.expect_text(id, text).await;
            let b = self.steps.bounds(id).await;
            assert!(b.top > prev_top, "Expected `{text}` below previous heading");
            prev_top = b.top;
        }
    }

    pub(super) async fn read_the_samples_from_left_to_right(&mut self) {
        self.steps.open().await;
        let small = self.steps.bounds("icon-svg-small").await;
        let large = self.steps.bounds("icon-svg-large").await;
        let search = self.steps.bounds("icon-search").await;
        let searching = self.steps.bounds("icon-searching").await;
        let actions = self.steps.bounds("icon-actions").await;
        let result = self.steps.bounds("icon-result").await;
        assert!(small.left < large.left);
        assert!(large.left < search.left);
        assert!(search.left < searching.left);
        assert!(searching.left < actions.left);
        assert!(result.top > search.top);
        assert!(self.steps.has_node("icon-searching-spinner").await);
        assert!(!self.steps.has_node("icon-replace").await);
    }

    pub(super) async fn try_to_activate_searching(&mut self) {
        self.steps.open().await;
        self.steps.click("icon-searching").await;
        assert!(self.steps.has_node("icon-searching-spinner").await);
        self.steps
            .expect_text(
                "icon-result",
                "Choose a button or menu item to try the icon slots.",
            )
            .await;
    }

    pub(super) async fn open_actions(&mut self) {
        self.steps.open().await;
        self.steps.click("icon-search").await;
        self.steps.click("icon-actions").await;
        assert!(self.steps.has_node("icon-actions-popup").await);
        self.steps
            .expect_text("icon-actions-search", "Search")
            .await;
        self.steps
            .expect_text("icon-result", "Search selected from the button.")
            .await;
    }

    pub(super) async fn press_escape_in_actions(&mut self) {
        self.steps.open().await;
        self.steps.click("icon-search").await;
        self.steps.click("icon-actions").await;
        assert!(self.steps.has_node("icon-actions-popup").await);
        self.steps.press_on("icon-actions", "escape").await;
        assert!(!self.steps.has_node("icon-actions-popup").await);
        self.steps
            .expect_text("icon-result", "Search selected from the button.")
            .await;
    }

    pub(super) async fn read_the_symbols_in_order(&mut self) {
        self.steps.open().await;
        let expected = [
            ("icon-set-info", "info.svg"),
            ("icon-set-map", "map.svg"),
            ("icon-set-bot", "bot.svg"),
            ("icon-set-github", "github.svg"),
            ("icon-set-calendar", "calendar.svg"),
            ("icon-set-globe", "globe.svg"),
            ("icon-set-heart", "heart.svg"),
        ];
        let mut prev_left = f32::NEG_INFINITY;
        for (id, suffix) in expected {
            self.steps.expect_icon_suffix(id, suffix).await;
            let b = self.steps.bounds(id).await;
            assert!(b.left > prev_left);
            prev_left = b.left;
        }
    }

    pub(super) async fn compare_the_two_corner_symbols(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_icon_suffix("icon-color-maximize", "maximize.svg")
            .await;
        self.steps
            .expect_icon_suffix("icon-color-minimize", "minimize.svg")
            .await;
        self.steps
            .expect_color("icon-color-maximize", "#16a34a")
            .await;
        self.steps
            .expect_color("icon-color-minimize", "#dc2626")
            .await;
        let max_b = self.steps.bounds("icon-color-maximize").await;
        let min_b = self.steps.bounds("icon-color-minimize").await;
        assert!((max_b.width - min_b.width).abs() <= 1.0);
        assert!((max_b.height - min_b.height).abs() <= 1.0);
    }

    pub(super) async fn read_the_three_compact_controls(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_icon_suffix("icon-btn-muted-glyph", "heart.svg")
            .await;
        self.steps
            .expect_icon_suffix("icon-btn-danger-glyph", "heart-off.svg")
            .await;
        self.steps
            .expect_icon_suffix("icon-btn-success-glyph", "heart.svg")
            .await;
        self.steps
            .expect_color("icon-btn-muted-glyph", "#737373")
            .await;
        self.steps
            .expect_color("icon-btn-danger-glyph", "#dc2626")
            .await;
        self.steps
            .expect_color("icon-btn-success-glyph", "#16a34a")
            .await;
    }

    pub(super) async fn read_custom_size(&mut self) {
        self.steps.open().await;
        self.steps.expect_text("icon-custom-counter", "10").await;
        let counter = self.steps.bounds("icon-custom-counter").await;
        assert!((counter.width - 20.0).abs() <= 1.0);
        assert!((counter.height - 20.0).abs() <= 1.0);
    }

    pub(super) async fn compare_visible_headings_and_descriptions(&mut self) {
        self.steps.open().await;
        let pairs = [
            ("panel-title", "Icon"),
            ("panel-description", "SVG Icons based on Lucide.dev"),
            ("icon-svg-heading", "SVG bytes"),
            (
                "icon-svg-description",
                "Embedded icons share the same sizing, colors, and loading behavior.",
            ),
            ("icon-clone-heading", "Cloning and views"),
            (
                "icon-clone-description",
                "Both arrows retain their SVG bytes and 90° rotation.",
            ),
            ("icon-set-heading", "Icons"),
            (
                "icon-set-description",
                "Common interface symbols from the bundled icon set.",
            ),
            ("icon-color-heading", "Color"),
            (
                "icon-color-description",
                "Icons inherit semantic foreground colors.",
            ),
            ("icon-buttons-heading", "Icon Buttons"),
            (
                "icon-buttons-description",
                "Icons can be used as compact button content.",
            ),
            ("icon-custom-heading", "Custom Size"),
            (
                "icon-custom-description",
                "Explicit dimensions support dense controls and counters.",
            ),
        ];
        for (id, expected) in pairs {
            self.steps.expect_text(id, expected).await;
        }
    }

    pub(super) async fn press_enter_on_the_menu_action(&mut self) {
        self.steps.open().await;
        self.steps.click("icon-actions").await;
        self.steps.press_on("icon-actions-search", "enter").await;
        assert!(!self.steps.has_node("icon-actions-popup").await);
        self.steps
            .expect_text("icon-result", "Search selected from the menu.")
            .await;
    }

    pub(super) async fn activate_samples_without_new_report(&mut self) {
        self.steps.open().await;
        self.steps.click("icon-search").await;
        for sample in [
            "icon-btn-muted",
            "icon-btn-danger",
            "icon-btn-success",
            "icon-custom-counter",
        ] {
            self.steps.click(sample).await;
            self.steps
                .expect_text("icon-result", "Search selected from the button.")
                .await;
        }
        self.steps.expect_text("icon-custom-counter", "10").await;
        self.steps
            .expect_color("icon-btn-danger-glyph", "#dc2626")
            .await;
        self.steps.press_key("escape").await;
    }
}
