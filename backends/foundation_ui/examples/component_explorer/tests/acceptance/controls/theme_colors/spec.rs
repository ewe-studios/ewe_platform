//! Verify all `ThemeColors` acceptance scenarios against the Kit specification.

use super::{dsl::ThemeColorsSteps, protocol::ThemeColorsPanel};

type ThemeGroupSpec<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str, &'a str)]);

const EXPECTED_GROUPS_AND_ENTRIES: &[ThemeGroupSpec<'_>] = &[
    (
        "Global",
        "global",
        &[
            ("global-background", "Background", "#ffffff"),
            ("global-border", "Border", "#e5e5e5"),
            ("global-foreground", "Foreground", "#0a0a0a"),
            ("global-link", "Link", "#0a0a0a"),
            ("global-overlay", "Overlay", "#0000000d"),
            ("global-ring", "Ring", "#a3a3a3"),
        ],
    ),
    (
        "Primary",
        "primary",
        &[
            ("primary-active-background", "Active Background", "#0a0a0a"),
            ("primary-background", "Background", "#171717"),
            ("primary-foreground", "Foreground", "#fafafa"),
            ("primary-hover-background", "Hover Background", "#262626"),
        ],
    ),
    (
        "Secondary",
        "secondary",
        &[
            (
                "secondary-active-background",
                "Active Background",
                "#d4d4d4",
            ),
            ("secondary-background", "Background", "#e5e5e5"),
            ("secondary-foreground", "Foreground", "#171717"),
            ("secondary-hover-background", "Hover Background", "#e5e5e5"),
        ],
    ),
    (
        "Accent",
        "accent",
        &[
            ("accent-background", "Background", "#f5f5f5"),
            ("accent-foreground", "Foreground", "#171717"),
        ],
    ),
    (
        "Base",
        "base",
        &[
            ("base-blue", "Blue", "#2563eb"),
            ("base-blue-light", "Blue Light", "#60a5fa"),
            ("base-cyan", "Cyan", "#0791b2"),
            ("base-cyan-light", "Cyan Light", "#22d3ee"),
            ("base-green", "Green", "#15a34a"),
            ("base-green-light", "Green Light", "#4ade7f"),
            ("base-magenta", "Magenta", "#9232ea"),
            ("base-magenta-light", "Magenta Light", "#c084fc"),
            ("base-red", "Red", "#dc2626"),
            ("base-red-light", "Red Light", "#f87070"),
            ("base-yellow", "Yellow", "#ca8a03"),
            ("base-yellow-light", "Yellow Light", "#facc14"),
        ],
    ),
    (
        "Chart",
        "chart",
        &[
            ("chart-bearish", "Bearish", "#dc2626"),
            ("chart-bullish", "Bullish", "#15a34a"),
            ("chart-color-1", "Color 1", "#93c5fd"),
            ("chart-color-2", "Color 2", "#3a82f6"),
            ("chart-color-3", "Color 3", "#2563eb"),
            ("chart-color-4", "Color 4", "#1c4dd8"),
            ("chart-color-5", "Color 5", "#1d3faf"),
            ("chart-grid", "Grid", "#e5e5e599"),
        ],
    ),
    (
        "Danger",
        "danger",
        &[
            ("danger-background", "Background", "#ef4343"),
            ("danger-foreground", "Foreground", "#fafafa"),
        ],
    ),
    (
        "Info",
        "info",
        &[
            ("info-background", "Background", "#05b6d4"),
            ("info-foreground", "Foreground", "#fafafa"),
        ],
    ),
    (
        "Input",
        "input",
        &[
            ("input-border", "Border", "#e5e5e5"),
            ("input-caret", "Caret", "#0a0a0a"),
            ("input-selection", "Selection", "#54a0fc4d"),
        ],
    ),
    (
        "List",
        "list",
        &[
            ("list-active-background", "Active Background", "#bfdbfe33"),
            ("list-active-border", "Active Border", "#60a5fa"),
            ("list-background", "Background", "#ffffff"),
            ("list-even-background", "Even Background", "#fafafa"),
            ("list-head-background", "Head Background", "#fafafa"),
            (
                "list-highlight-foreground",
                "Highlight Foreground",
                "#2563eb",
            ),
            ("list-hover-background", "Hover Background", "#f5f5f5"),
        ],
    ),
    (
        "Muted",
        "muted",
        &[
            ("muted-background", "Background", "#f5f5f5"),
            ("muted-foreground", "Foreground", "#737373"),
        ],
    ),
    (
        "Sidebar",
        "sidebar",
        &[
            ("sidebar-accent-background", "Accent Background", "#e5e5e5"),
            ("sidebar-accent-foreground", "Accent Foreground", "#171717"),
            ("sidebar-background", "Background", "#fafafa"),
            ("sidebar-border", "Border", "#e5e5e5"),
            ("sidebar-foreground", "Foreground", "#171717"),
            (
                "sidebar-primary-background",
                "Primary Background",
                "#171717",
            ),
            (
                "sidebar-primary-foreground",
                "Primary Foreground",
                "#fafafa",
            ),
        ],
    ),
    (
        "Skeleton",
        "skeleton",
        &[("skeleton-background", "Background", "#f5f5f5")],
    ),
    (
        "Slider",
        "slider",
        &[
            ("slider-bar", "Bar", "#171717"),
            ("slider-thumb", "Thumb", "#ffffff"),
        ],
    ),
    (
        "Success",
        "success",
        &[
            ("success-background", "Background", "#21c55e"),
            ("success-foreground", "Foreground", "#fafafa"),
        ],
    ),
    (
        "Switch",
        "switch",
        &[("switch-background", "Background", "#d4d4d4")],
    ),
    (
        "Tab",
        "tab",
        &[
            ("tab-active-background", "Active Background", "#ffffff"),
            ("tab-active-foreground", "Active Foreground", "#171717"),
            ("tab-background", "Background", "#00000000"),
            ("tab-foreground", "Foreground", "#404040"),
        ],
    ),
    (
        "Tab Bar",
        "tab-bar",
        &[
            ("tab-bar-background", "Background", "#f5f5f5"),
            (
                "tab-bar-segmented-background",
                "Segmented Background",
                "#f5f5f5",
            ),
        ],
    ),
    (
        "Table",
        "table",
        &[
            ("table-active-background", "Active Background", "#bfdbfe33"),
            ("table-active-border", "Active Border", "#60a5fa"),
            ("table-background", "Background", "#ffffff"),
            ("table-even-background", "Even Background", "#fafafa"),
            ("table-head-background", "Head Background", "#fafafa"),
            ("table-head-foreground", "Head Foreground", "#737373"),
            ("table-hover-background", "Hover Background", "#f5f5f5"),
            ("table-row-border", "Row Border", "#e5e5e5b3"),
        ],
    ),
    (
        "Warning",
        "warning",
        &[
            ("warning-background", "Background", "#eab207"),
            ("warning-foreground", "Foreground", "#fafafa"),
        ],
    ),
];

pub(super) struct ThemeColorsSpec<'a, P> {
    steps: ThemeColorsSteps<'a, P>,
}

impl<'a, P: ThemeColorsPanel> ThemeColorsSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self {
            steps: ThemeColorsSteps::new(panel),
        }
    }

    pub(super) async fn open_theme_colors(&mut self) {
        self.steps.open().await;
        assert!(self.steps.has_node("theme-colors-sidebar").await);
        assert!(self.steps.has_node("theme-colors-search").await);
        assert!(self.steps.has_node("theme-colors-samples").await);
        for slug in ["global", "primary", "secondary", "accent", "base"] {
            assert!(
                self.steps
                    .has_node(&format!("theme-colors-group-{slug}"))
                    .await
            );
        }
        assert!(!self.steps.has_node("theme-colors-group-structure").await);
        self.steps
            .expect_text("theme-colors-leaf-label-global-background", "Background")
            .await;
        self.steps
            .expect_text("theme-colors-leaf-label-global-foreground", "Foreground")
            .await;
        assert!(
            !self
                .steps
                .has_node("theme-colors-leaf-primary-background")
                .await
        );
    }

    pub(super) async fn choose_expand_all(&mut self) {
        self.steps.open().await;
        self.steps
            .context_menu("theme-colors-cat-global", "theme-colors-cat-ctx-global")
            .await;
        self.steps.click("theme-colors-ctx-expand").await;
        assert!(
            self.steps
                .has_node("theme-colors-leaf-primary-background")
                .await
        );
        self.steps
            .expect_text("theme-colors-hex-primary-background", "#171717")
            .await;
        self.steps
            .expect_text("theme-colors-hex-warning-background", "#eab207")
            .await;
    }

    pub(super) async fn choose_collapse_all(&mut self) {
        self.steps.open().await;
        self.steps
            .context_menu("theme-colors-cat-global", "theme-colors-cat-ctx-global")
            .await;
        self.steps.click("theme-colors-ctx-expand").await;
        assert!(
            self.steps
                .has_node("theme-colors-leaf-primary-background")
                .await
        );

        self.steps
            .context_menu("theme-colors-cat-global", "theme-colors-cat-ctx-global")
            .await;
        self.steps.click("theme-colors-ctx-collapse").await;
        assert!(
            !self
                .steps
                .has_node("theme-colors-leaf-global-background")
                .await
        );
        assert!(
            !self
                .steps
                .has_node("theme-colors-leaf-primary-background")
                .await
        );
        assert!(self.steps.has_node("theme-colors-cat-global").await);
        assert!(self.steps.has_node("theme-colors-cat-primary").await);
    }

    pub(super) async fn search_for_primary(&mut self) {
        self.steps.open().await;
        self.steps.search("Primary").await;
        for slug in [
            "primary-active-background",
            "primary-background",
            "primary-foreground",
            "primary-hover-background",
            "sidebar-primary-background",
            "sidebar-primary-foreground",
        ] {
            assert!(
                self.steps
                    .has_node(&format!("theme-colors-name-{slug}"))
                    .await
            );
        }
        assert!(
            !self
                .steps
                .has_node("theme-colors-name-sidebar-background")
                .await
        );
        assert!(!self.steps.has_node("theme-colors-group-global").await);
        assert!(!self.steps.has_node("theme-colors-group-accent").await);
    }

    pub(super) async fn clear_search(&mut self) {
        self.steps.open().await;
        self.steps.search("Primary").await;
        self.steps.clear_search().await;
        self.steps
            .expect_text("theme-colors-selector-label", "Default Light")
            .await;
        assert!(self.steps.has_node("theme-colors-group-global").await);
        assert!(self.steps.has_node("theme-colors-group-primary").await);
        assert!(self.steps.has_node("theme-colors-group-accent").await);
    }

    pub(super) async fn search_for_displayed_color_value(&mut self) {
        self.steps.open().await;
        self.steps.search("#000000").await;
        self.steps
            .expect_text("theme-colors-hex-global-overlay", "#0000000d")
            .await;
        self.steps
            .expect_text("theme-colors-hex-tab-background", "#00000000")
            .await;
        assert!(
            !self
                .steps
                .has_node("theme-colors-name-global-background")
                .await
        );
        assert!(!self.steps.has_node("theme-colors-group-primary").await);
    }

    pub(super) async fn search_without_leading_hash(&mut self) {
        self.steps.open().await;
        self.steps.search("0000000d").await;
        self.steps
            .expect_text("theme-colors-hex-global-overlay", "#0000000d")
            .await;
        assert!(
            !self
                .steps
                .has_node("theme-colors-name-tab-background")
                .await
        );
    }

    pub(super) async fn copy_the_swatch(&mut self) {
        self.steps.open().await;
        self.steps.click("theme-colors-copy-global-overlay").await;
        self.steps.expect_clipboard("#0000000d").await;
        self.steps
            .expect_text("theme-colors-notice", "Copied #0000000d to clipboard")
            .await;
    }

    pub(super) async fn disable_inherited_colors(&mut self) {
        self.steps.open().await;
        self.steps.click("theme-colors-options").await;
        self.steps.click("theme-colors-option-inherited").await;
        self.steps.search("switch").await;
        assert!(
            self.steps
                .has_node("theme-colors-item-dot-switch-thumb")
                .await
        );
        self.steps
            .expect_text("theme-colors-name-switch-thumb", "Thumb")
            .await;

        self.steps.click("theme-colors-options").await;
        self.steps.click("theme-colors-option-inherited").await;
        assert!(!self.steps.has_node("theme-colors-name-switch-thumb").await);
        self.steps
            .expect_text("theme-colors-hex-switch-background", "#d4d4d4")
            .await;
    }

    pub(super) async fn choose_a_different_theme(&mut self) {
        self.steps.open().await;
        self.steps.click("theme-colors-selector").await;
        self.steps.click("theme-colors-theme-default-dark").await;
        self.steps
            .expect_text("theme-colors-hex-global-background", "#0a0a0a")
            .await;
        self.steps.expect_dark_window(false).await;

        self.steps.click("theme-colors-selector").await;
        self.steps
            .expect_menu_checked("theme-colors-theme-default-light", true)
            .await;
        self.steps
            .expect_menu_checked("theme-colors-theme-default-dark", false)
            .await;
    }

    pub(super) async fn compare_visible_headings_and_descriptions(&mut self) {
        self.steps.open().await;
        self.steps.expect_text("panel-title", "Theme Colors").await;
        self.steps
            .expect_text(
                "panel-description",
                "A color theme viewer to explore colors organized by categories.",
            )
            .await;
    }

    pub(super) async fn choose_set_theme(&mut self) {
        self.steps.open().await;
        self.steps.click("theme-colors-selector").await;
        self.steps.click("theme-colors-theme-default-dark").await;
        self.steps.click("theme-colors-set").await;
        self.steps.expect_dark_window(true).await;

        self.steps.click("theme-colors-selector").await;
        self.steps
            .expect_menu_checked("theme-colors-theme-default-dark", true)
            .await;
        self.steps
            .expect_menu_checked("theme-colors-theme-default-light", false)
            .await;
    }

    pub(super) async fn inspect_inherited_colors_and_expand_all(&mut self) {
        self.steps.open().await;
        self.steps.click("theme-colors-options").await;
        self.steps
            .expect_menu_checked("theme-colors-option-inherited", false)
            .await;
        self.steps
            .expect_menu_checked("theme-colors-option-expand", false)
            .await;
    }

    pub(super) async fn clear_expand_all(&mut self) {
        self.steps.open().await;
        self.steps.click("theme-colors-options").await;
        self.steps.click("theme-colors-option-expand").await;
        assert!(
            self.steps
                .has_node("theme-colors-leaf-primary-background")
                .await
        );

        self.steps.click("theme-colors-options").await;
        self.steps
            .expect_menu_checked("theme-colors-option-expand", true)
            .await;
        self.steps.click("theme-colors-option-expand").await;
        assert!(
            !self
                .steps
                .has_node("theme-colors-leaf-global-background")
                .await
        );
        assert!(
            !self
                .steps
                .has_node("theme-colors-leaf-primary-background")
                .await
        );

        self.steps.click("theme-colors-options").await;
        self.steps
            .expect_menu_checked("theme-colors-option-expand", false)
            .await;
    }

    pub(super) async fn hover_over_swatch(&mut self) {
        self.steps.open().await;
        self.steps
            .hover("theme-colors-item-global-background")
            .await;
        self.steps
            .expect_icon_suffix("theme-colors-copy-icon-global-background", "copy.svg")
            .await;
    }

    pub(super) async fn activate_copy_icon(&mut self) {
        self.steps.open().await;
        self.steps
            .click("theme-colors-copy-global-background")
            .await;
        self.steps.expect_clipboard("#ffffff").await;
        self.steps
            .expect_icon_suffix("theme-colors-copy-icon-global-background", "check.svg")
            .await;
        self.steps
            .expect_text("theme-colors-notice", "Copied #ffffff to clipboard")
            .await;
    }

    pub(super) async fn choose_filter_by_value_from_context_menu(&mut self) {
        self.steps.open().await;
        self.steps
            .context_menu(
                "theme-colors-leaf-global-overlay",
                "theme-colors-leaf-ctx-global-overlay",
            )
            .await;
        self.steps.click("theme-colors-ctx-filter-value").await;
        self.steps
            .expect_text("theme-colors-hex-global-overlay", "#0000000d")
            .await;
        assert!(
            !self
                .steps
                .has_node("theme-colors-name-tab-background")
                .await
        );
        assert!(
            !self
                .steps
                .has_node("theme-colors-name-global-background")
                .await
        );
    }

    pub(super) async fn choose_show_all_values_from_context_menu(&mut self) {
        self.steps.open().await;
        self.steps.search("Global").await;
        self.steps.click("theme-colors-cat-global").await;
        self.steps
            .context_menu(
                "theme-colors-leaf-global-overlay",
                "theme-colors-leaf-ctx-global-overlay",
            )
            .await;
        self.steps.click("theme-colors-ctx-filter-value").await;
        assert!(
            !self
                .steps
                .has_node("theme-colors-name-global-background")
                .await
        );

        self.steps
            .context_menu(
                "theme-colors-leaf-global-overlay",
                "theme-colors-leaf-ctx-global-overlay",
            )
            .await;
        self.steps.click("theme-colors-ctx-show-all").await;
        for slug in [
            "global-background",
            "global-border",
            "global-foreground",
            "global-link",
            "global-overlay",
            "global-ring",
        ] {
            assert!(
                self.steps
                    .has_node(&format!("theme-colors-name-{slug}"))
                    .await
            );
        }
        assert!(!self.steps.has_node("theme-colors-group-primary").await);
    }

    pub(super) async fn compare_category_and_sample_panes(&mut self) {
        self.steps.open().await;
        let sidebar = self.steps.bounds("theme-colors-sidebar").await;
        let samples = self.steps.bounds("theme-colors-samples").await;
        let item = self
            .steps
            .bounds("theme-colors-item-global-background")
            .await;
        assert!((sidebar.width - 300.0).abs() <= 2.0);
        assert!((samples.left - (sidebar.left + sidebar.width + 16.0)).abs() <= 2.0);
        assert!((item.width - 220.0).abs() <= 2.0);
    }

    pub(super) async fn read_final_categories(&mut self) {
        self.steps.open().await;
        self.steps.scroll_samples(3200.0).await;
        let tab_bar = self.steps.bounds("theme-colors-group-tab-bar").await;
        let table = self.steps.bounds("theme-colors-group-table").await;
        let warning = self.steps.bounds("theme-colors-group-warning").await;
        assert!(tab_bar.top < table.top && table.top < warning.top);
        self.steps
            .expect_text("theme-colors-name-warning-background", "Background")
            .await;
        self.steps
            .expect_text("theme-colors-name-warning-foreground", "Foreground")
            .await;
    }

    pub(super) async fn search_without_matches(&mut self) {
        self.steps.open().await;
        self.steps.search("zzzzzz").await;
        for (_, slug, _) in EXPECTED_GROUPS_AND_ENTRIES {
            assert!(
                !self
                    .steps
                    .has_node(&format!("theme-colors-cat-{slug}"))
                    .await
            );
            assert!(
                !self
                    .steps
                    .has_node(&format!("theme-colors-group-{slug}"))
                    .await
            );
        }
        self.steps
            .expect_text("theme-colors-selector-label", "Default Light")
            .await;
    }

    pub(super) async fn compare_all_samples_and_checkerboard(&mut self) {
        self.steps.open().await;
        self.steps.expect_value("theme-colors-search", "").await;
        self.steps
            .expect_placeholder("theme-colors-search", "Search...")
            .await;

        let light_00 = self.steps.checker_color(0, 0).await;
        let light_01 = self.steps.checker_color(0, 1).await;
        let light_40_0 = self.steps.checker_color(0, 40).await;
        let light_41_0 = self.steps.checker_color(0, 41).await;
        let light_40_1 = self.steps.checker_color(1, 40).await;
        let light_41_1 = self.steps.checker_color(1, 41).await;
        assert_eq!(light_00, 0xF2F2_F2FF);
        assert_eq!(light_01, 0xFFFF_FFFF);
        assert_eq!(light_40_0, 0xF2F2_F2FF);
        assert_eq!(light_41_0, 0xFFFF_FFFF);
        assert_eq!(light_40_1, 0xFFFF_FFFF);
        assert_eq!(light_41_1, 0xF2F2_F2FF);

        let sq = self.steps.checker_points(0, 0).await;
        assert_eq!(sq.len(), 4);
        assert!((sq[1][0] - sq[0][0] - 12.0).abs() <= 0.5);
        assert!((sq[2][1] - sq[1][1] - 12.0).abs() <= 0.5);

        let mut total_entries = 0usize;
        let mut previous_group_top = f32::NEG_INFINITY;
        for (group_name, group_slug, entries) in EXPECTED_GROUPS_AND_ENTRIES {
            self.steps
                .expect_text(&format!("theme-colors-group-{group_slug}"), group_name)
                .await;
            let group_bounds = self
                .steps
                .bounds(&format!("theme-colors-group-{group_slug}"))
                .await;
            assert!(
                group_bounds.top > previous_group_top,
                "Expected `{group_name}` below previous group"
            );
            previous_group_top = group_bounds.top;
            for (slug, name, hex) in *entries {
                total_entries += 1;
                self.steps
                    .expect_text(&format!("theme-colors-name-{slug}"), name)
                    .await;
                self.steps
                    .expect_text(&format!("theme-colors-hex-{slug}"), hex)
                    .await;
                let painted = self.steps.swatch_color(slug).await;
                if *slug == "global-overlay" {
                    assert_eq!(painted, 0x0000_000D);
                } else if *slug == "tab-background" {
                    assert_eq!(painted, 0x0000_0000);
                }
            }
        }
        assert_eq!(EXPECTED_GROUPS_AND_ENTRIES.len(), 20);
        assert_eq!(total_entries, 81);

        self.steps.scroll_samples(3200.0).await;
        assert_eq!(self.steps.checker_color(0, 40).await, light_40_0);
        assert_eq!(self.steps.checker_color(1, 41).await, light_41_1);

        self.steps.click("theme-colors-selector").await;
        self.steps.click("theme-colors-theme-default-dark").await;
        assert_eq!(self.steps.checker_color(0, 0).await, 0x2121_21FF);
        assert_eq!(self.steps.checker_color(0, 1).await, 0x1A1A_1AFF);
    }
}
