use foundation_ui_native::desktop::{px, HeadlessDesktop};

use super::type_into;

fn act(desktop: &mut HeadlessDesktop, name: &str) {
    assert!(desktop.enter_named(name), "Activate {name}");
    assert_eq!(desktop.surface_error(), None, "{name}");
}

fn text(desktop: &mut HeadlessDesktop, name: &str, expected: &str) {
    assert_eq!(
        desktop.named_text(name).as_deref(),
        Some(expected),
        "{name}"
    );
}

fn visible(desktop: &HeadlessDesktop, name: &str, expected: bool) {
    assert_eq!(desktop.named_bounds(name).is_some(), expected, "{name}");
}

fn drag_to(desktop: &mut HeadlessDesktop, from: &str, to: &str) {
    let start = desktop.named_bounds(from).expect(from).center();
    let finish = desktop.named_bounds(to).expect(to).center();
    desktop.pointer_press(start);
    desktop.pointer_drag(gpui::point(start.x + px(20.), start.y));
    desktop.pointer_drag(finish);
    desktop.pointer_release(finish);
    desktop.redraw();
    assert_eq!(desktop.surface_error(), None, "{from} to {to}");
}

pub(super) fn component(desktop: &mut HeadlessDesktop, key: &str) {
    match key {
        "Label" => {
            text(desktop, "label-value", "AAA中文BB");
            act(desktop, "label-highlight");
            assert!(desktop
                .current_accessibility_tree()
                .unwrap()
                .contains("AAA中文BB"));
            act(desktop, "label-mask");
            text(desktop, "label-value", "•••••••");
            assert!(!desktop
                .current_accessibility_tree()
                .unwrap()
                .contains("AAA中文BB"));
            act(desktop, "label-reset");
            text(desktop, "label-value", "AAA中文BB");
        }
        "LayoutDirection" => {
            let before = desktop
                .named_bounds("layout-direction-save")
                .unwrap()
                .origin
                .x;
            act(desktop, "layout-direction-flip");
            let save = desktop.named_bounds("layout-direction-save").unwrap();
            let cancel = desktop.named_bounds("layout-direction-cancel").unwrap();
            assert!(save.origin.x > cancel.origin.x);
            act(desktop, "layout-direction-details");
            assert_eq!(
                desktop.selected_flag("layout-direction-details"),
                Some(true)
            );
            act(desktop, "layout-direction-save");
            text(desktop, "layout-direction-result", "Saved");
            act(desktop, "layout-direction-reset");
            assert_eq!(
                desktop
                    .named_bounds("layout-direction-save")
                    .unwrap()
                    .origin
                    .x,
                before
            );
            assert_eq!(
                desktop.selected_flag("layout-direction-overview"),
                Some(true)
            );
        }
        "LiveRegion" => {
            act(desktop, "live-region-save");
            text(desktop, "live-region-save-status", "Saved");
            act(desktop, "live-region-save");
            text(desktop, "live-region-save-status", "Saved");
            act(desktop, "live-region-fail");
            text(desktop, "live-region-error-status", "Save failed");
            assert_eq!(
                format!("{:?}", desktop.live_priority("live-region-save-status")),
                "Some(Polite)"
            );
            assert_eq!(
                format!("{:?}", desktop.live_priority("live-region-error-status")),
                "Some(Assertive)"
            );
            act(desktop, "live-region-reset");
            assert_ne!(
                desktop.named_text("live-region-save-status").as_deref(),
                Some("Saved")
            );
            assert_ne!(
                desktop.named_text("live-region-error-status").as_deref(),
                Some("Save failed")
            );
        }
        "ThemeColors" => {
            text(desktop, "theme-colors-current", "Paper");
            act(desktop, "theme-colors-preview");
            text(desktop, "theme-colors-current", "Paper");
            text(desktop, "theme-colors-candidate", "Ink");
            act(desktop, "theme-colors-apply");
            text(desktop, "theme-colors-current", "Ink");
            act(desktop, "theme-colors-reset");
            text(desktop, "theme-colors-current", "Paper");
        }
        "Accordion" => {
            act(desktop, "accordion-rich");
            act(desktop, "accordion-notices");
            assert_eq!(desktop.checked_flag("accordion-notices"), Some(true));
            assert!(!desktop.enter_named("accordion-locked"));
            visible(desktop, "accordion-locked-content", false);
            act(desktop, "accordion-reset");
            visible(desktop, "accordion-rich-content", false);
            act(desktop, "accordion-rich");
            assert_eq!(desktop.checked_flag("accordion-notices"), Some(false));
            act(desktop, "accordion-reset");
        }
        "Breadcrumb" => {
            act(desktop, "breadcrumb-documents");
            text(desktop, "breadcrumb-result", "Selected: Documents");
            assert!(!desktop.enter_named("breadcrumb-current"));
            act(desktop, "breadcrumb-reset");
            text(desktop, "breadcrumb-result", "Selected: Home");
        }
        "Collapsible" => {
            act(desktop, "collapsible-outer");
            act(desktop, "collapsible-inner");
            visible(desktop, "collapsible-inner-content", true);
            act(desktop, "collapsible-outer");
            visible(desktop, "collapsible-inner", false);
            act(desktop, "collapsible-outer");
            visible(desktop, "collapsible-inner-content", true);
            act(desktop, "collapsible-reset");
            visible(desktop, "collapsible-inner", false);
        }
        "Dock" => {
            drag_to(desktop, "dock-explorer", "dock-split-target");
            text(desktop, "dock-result", "Explorer moved to Editor");
            visible(desktop, "dock-explorer", false);
            act(desktop, "dock-bottom");
            visible(desktop, "dock-terminal", false);
            act(desktop, "dock-bottom");
            act(desktop, "dock-problems");
            visible(desktop, "dock-problems-pane", true);
            act(desktop, "dock-reset");
            text(desktop, "dock-result", "Explorer and Search");
            visible(desktop, "dock-explorer", true);
        }
        "GridLayout" => {
            drag_to(desktop, "grid-layout-activity", "grid-layout-target");
            text(desktop, "grid-layout-result", "Ready");
            act(desktop, "grid-layout-edit");
            drag_to(desktop, "grid-layout-activity", "grid-layout-occupied");
            text(desktop, "grid-layout-result", "Ready");
            drag_to(desktop, "grid-layout-activity", "grid-layout-target");
            text(desktop, "grid-layout-result", "Tile moved");
            act(desktop, "grid-layout-columns");
            let activity = desktop.named_bounds("grid-layout-activity").unwrap();
            let status = desktop.named_bounds("grid-layout-status").unwrap();
            assert!(activity.origin.y > status.origin.y);
            act(desktop, "grid-layout-reset");
            text(desktop, "grid-layout-result", "Ready");
            let activity = desktop.named_bounds("grid-layout-activity").unwrap();
            let status = desktop.named_bounds("grid-layout-status").unwrap();
            assert_eq!(activity.origin.y, status.origin.y);
        }
        "GroupBox" => {
            let tree = desktop.current_accessibility_tree().unwrap();
            for label in ["Email notifications", "New messages", "Weekly summaries"] {
                assert!(tree.contains(label), "{label}");
            }
            act(desktop, "group-box-notices");
            assert_eq!(desktop.checked_flag("group-box-notices"), Some(true));
            act(desktop, "group-box-reset");
            assert_eq!(desktop.checked_flag("group-box-notices"), Some(false));
            assert_eq!(desktop.checked_flag("group-box-summaries"), Some(true));
        }
        "Resizable" => {
            assert_eq!(
                desktop.named_bounds("resizable-left").unwrap().size.width,
                px(220.)
            );
            act(desktop, "resizable-compact");
            text(desktop, "resizable-width", "140");
            assert_eq!(
                desktop.named_bounds("resizable-left").unwrap().size.width,
                px(140.)
            );
            assert!(desktop.focus_named("resizable-divider"));
            desktop.press_key("end");
            text(desktop, "resizable-width", "320");
            act(desktop, "resizable-reset");
            text(desktop, "resizable-width", "220");
        }
        "Separator" => {
            visible(desktop, "separator-contextual", true);
            visible(desktop, "separator-horizontal-sample", true);
            let tree = desktop.current_accessibility_tree().unwrap();
            assert!(tree.contains("Section"));
            assert!(desktop.focus_named("separator-overview"));
            desktop.press_key("tab");
            assert_eq!(desktop.focused_name().as_deref(), Some("separator-docs"));
            act(desktop, "separator-docs");
            text(desktop, "separator-result", "Selected Documentation");
            act(desktop, "separator-reset");
            text(desktop, "separator-result", "Choose an action");
        }
        "Shell" => {
            act(desktop, "shell-events");
            visible(desktop, "shell-events-feed", true);
            visible(desktop, "shell-activity-feed", false);
            act(desktop, "shell-events");
            text(desktop, "shell-changes", "1");
            act(desktop, "shell-reset");
            text(desktop, "shell-changes", "0");
            visible(desktop, "shell-activity-feed", true);
        }
        "Sidebar" => {
            act(desktop, "sidebar-notes");
            text(desktop, "sidebar-current", "Research notes");
            act(desktop, "sidebar-toggle");
            act(desktop, "sidebar-mode");
            visible(desktop, "sidebar-notes", false);
            act(desktop, "sidebar-toggle");
            text(desktop, "sidebar-current", "Research notes");
            visible(desktop, "sidebar-header", true);
            visible(desktop, "sidebar-footer", true);
            act(desktop, "sidebar-reset");
            text(desktop, "sidebar-current", "Home");
        }
        "StatusBar" => {
            let center = desktop.named_bounds("status-bar-document").unwrap();
            act(desktop, "status-bar-end");
            visible(desktop, "status-bar-language", false);
            assert!(
                desktop
                    .named_bounds("status-bar-document")
                    .unwrap()
                    .origin
                    .x
                    > center.origin.x
            );
            act(desktop, "status-bar-reset");
            visible(desktop, "status-bar-language", true);
            assert_eq!(desktop.named_bounds("status-bar-document").unwrap(), center);
        }
        "Tabs" => {
            act(desktop, "tabs-details");
            text(desktop, "tabs-selection-count", "Tab changes: 1");
            desktop.resize(gpui::size(px(640.), px(900.)));
            visible(desktop, "tabs-details", false);
            act(desktop, "tabs-more");
            assert!(!desktop.enter_named("tabs-profile"));
            act(desktop, "tabs-details");
            text(desktop, "tabs-selection-count", "Tab changes: 1");
            act(desktop, "tabs-reset");
            text(desktop, "tabs-selected", "Overview is selected");
            text(desktop, "tabs-selection-count", "Tab changes: 0");
            desktop.resize(gpui::size(px(1320.), px(900.)));
        }
        "Welcome" => {
            act(desktop, "welcome-open");
            act(desktop, "welcome-open");
            assert!(desktop.focus_named("welcome-paragraph-1"));
            let (select, copy) = if cfg!(target_os = "macos") {
                ("cmd-a", "cmd-c")
            } else {
                ("ctrl-a", "ctrl-c")
            };
            desktop.press_key(select);
            let viewport = desktop.named_bounds("welcome-scroll").unwrap();
            let before = desktop
                .named_bounds("welcome-paragraph-12")
                .unwrap()
                .origin
                .y;
            desktop.scroll_event(gpui::ScrollEvent {
                position: viewport.center(),
                delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-90.))),
                ..Default::default()
            });
            assert!(
                desktop
                    .named_bounds("welcome-paragraph-12")
                    .unwrap()
                    .origin
                    .y
                    < before
            );
            desktop.press_key(copy);
            assert!(desktop.clipboard_text().unwrap().contains("Step 1."));
            act(desktop, "welcome-reset");
            visible(desktop, "welcome-scroll", false);
        }
        "RevealTabFocus" => {
            type_into(desktop, "reveal-tab-focus-field-1", "saved");
            assert_eq!(
                desktop.draft_value("reveal-tab-focus-field-1").as_deref(),
                Some("saved")
            );
            act(desktop, "reveal-tab-focus-reset");
            assert_eq!(
                desktop.draft_value("reveal-tab-focus-field-1").as_deref(),
                Some("")
            );
        }
        "Avatar" => {
            act(desktop, "avatar-fail");
            assert_eq!(
                desktop.image_fallback("avatar-jason").as_deref(),
                Some("JL")
            );
            act(desktop, "avatar-overflow");
            text(desktop, "avatar-overflow-count", "+3");
            act(desktop, "avatar-reset");
            visible(desktop, "avatar-overflow-count", false);
            assert_eq!(desktop.image_fallback("avatar-jason"), None);
        }
        "Badge" => {
            text(desktop, "badge-unread", "3");
            act(desktop, "badge-count");
            text(desktop, "badge-unread", "99+");
            text(desktop, "badge-available", "●");
            visible(desktop, "badge-pinned", true);
            act(desktop, "badge-reset");
            text(desktop, "badge-unread", "3");
        }
        "Carousel" => {
            assert!(!desktop.enter_named("carousel-previous"));
            act(desktop, "carousel-next");
            visible(desktop, "carousel-trend", true);
            act(desktop, "carousel-page-three");
            assert!(!desktop.enter_named("carousel-next"));
            act(desktop, "carousel-loop");
            act(desktop, "carousel-next");
            visible(desktop, "carousel-visits", true);
            act(desktop, "carousel-multiple");
            visible(desktop, "carousel-trend", true);
            act(desktop, "carousel-reset");
            visible(desktop, "carousel-visits", true);
            visible(desktop, "carousel-trend", false);
        }
        "Chart" => {
            text(desktop, "chart-tuesday", "Tuesday: 7");
            act(desktop, "chart-update");
            text(desktop, "chart-tuesday", "Tuesday: 9");
            assert!(desktop
                .named_text("chart-radar-summary")
                .unwrap()
                .contains("Tuesday: 9"));
            for name in [
                "chart-line-plot",
                "chart-area-plot",
                "chart-stacked-plot",
                "chart-pie-plot",
                "chart-candles-plot",
                "chart-flows-plot",
            ] {
                visible(desktop, name, true);
            }
            act(desktop, "chart-reset");
            text(desktop, "chart-tuesday", "Tuesday: 7");
        }
        "DescriptionList" => {
            let labels = |desktop: &mut HeadlessDesktop| {
                let tree = desktop.current_accessibility_tree().unwrap();
                for label in ["Owner", "Research group", "3 MB"] {
                    assert!(tree.contains(label), "{label}");
                }
                text(desktop, "description-list-separator", "File details");
                let owner = desktop.named_bounds("description-list-owner").unwrap();
                let separator = desktop.named_bounds("description-list-separator").unwrap();
                let size = desktop.named_bounds("description-list-size").unwrap();
                assert!(owner.origin.y < separator.origin.y && separator.origin.y < size.origin.y);
            };
            labels(desktop);
            act(desktop, "description-list-vertical");
            act(desktop, "description-list-bordered");
            labels(desktop);
            act(desktop, "description-list-reset");
            labels(desktop);
        }
        "Icon" => {
            let plot = "icon-search-glyph";
            let before = desktop.plot_mark_points(plot, "search-lens").unwrap();
            act(desktop, "icon-replace");
            assert_ne!(
                desktop.plot_mark_points(plot, "search-lens").unwrap(),
                before
            );
            act(desktop, "icon-search");
            text(desktop, "icon-result", "Search opened");
            act(desktop, "icon-reset");
            text(desktop, "icon-result", "Ready");
        }
        "Image" => {
            act(desktop, "image-fail");
            assert!(desktop
                .named_text("image-description")
                .unwrap()
                .starts_with("Image unavailable."));
            act(desktop, "image-retry");
            assert_eq!(
                desktop.image_source("image-sample").as_deref(),
                Some("/explorer-media/visits.png")
            );
            act(desktop, "image-reset");
        }
        "Marker" => {
            desktop.set_reduce_motion(true);
            text(desktop, "marker-status", "Project files");
            act(desktop, "marker-spinner");
            visible(desktop, "marker-busy-indicator", true);
            text(desktop, "marker-status", "Project files");
            act(desktop, "marker-shimmer");
            text(desktop, "marker-status", "Project files");
            act(desktop, "marker-reset");
            visible(desktop, "marker-busy-indicator", false);
            text(desktop, "marker-status", "Project files");
        }
        "Tag" => {
            text(desktop, "tag-danger", "Danger");
            act(desktop, "tag-appearance");
            text(desktop, "tag-danger", "Danger");
            act(desktop, "tag-reset");
            text(desktop, "tag-danger", "Danger");
        }
        _ => panic!("Missing component outcome for {key}"),
    }
}

pub(super) fn story(desktop: &mut HeadlessDesktop, case: &str) {
    match case {
        "focused-command" => {
            text(desktop, "file-command", "File");
            assert!(desktop.focus_named("file-command"));
            assert!(desktop.invoke_named("refresh-file-list"));
            text(desktop, "next-file", "Archive");
            assert!(desktop.invoke_named("language-fr"));
            text(desktop, "file-command", "Fichier");
            assert_eq!(desktop.focused_name().as_deref(), Some("file-command"));
            desktop.press_key("enter");
            text(desktop, "file-menu-count", "Ouvertures du menu Fichier : 1");
            assert!(desktop.invoke_named("language-en"));
        }
        "missing-command" => {
            act(desktop, "language-fr");
            text(desktop, "file-command", "File");
            act(desktop, "file-command");
            text(desktop, "file-menu-count", "Ouvertures du menu Fichier : 1");
            act(desktop, "language-en");
        }
        "updated-list" | "concurrent-list" => {
            if case == "updated-list" {
                act(desktop, "language-fr");
            }
            assert!(desktop.focus_named("file-command"));
            assert!(desktop.invoke_named("refresh-file-list"));
            assert!(desktop.invoke_named("language-fr"));
            text(desktop, "next-file", "Archive");
            text(desktop, "file-command", "Fichier");
            assert_eq!(desktop.focused_name().as_deref(), Some("file-command"));
            act(desktop, "language-en");
        }
        "photo-order" => {
            act(desktop, "language-ja");
            text(desktop, "photo-counter", "5枚中2枚目");
            text(desktop, "selected-photo", "選択中の写真：2枚目");
            act(desktop, "language-en");
        }
        "private-name" => {
            act(desktop, "language-fr");
            text(desktop, "private-file-name", "File {draft}");
            act(desktop, "language-en");
        }
        "missing-counter" => {
            act(desktop, "language-fr");
            text(desktop, "photo-counter", "Photo 2 of 5");
            text(desktop, "file-command", "Fichier");
            act(desktop, "language-en");
        }
        "workspace-return" => {
            type_into(desktop, "workspace-notes-draft", "keep this note");
            act(desktop, "workspace-tab-photos");
            visible(desktop, "workspace-notes-draft", false);
            act(desktop, "workspace-tab-notes");
            assert_eq!(
                desktop.draft_value("workspace-notes-draft").as_deref(),
                Some("keep this note")
            );
            assert_eq!(
                desktop.focused_name().as_deref(),
                Some("workspace-tab-notes")
            );
            text(desktop, "workspace-selections", "Tab changes: 2");
        }
        "workspace-overflow" => {
            act(desktop, "workspace-tab-photos");
            act(desktop, "workspace-more");
            act(desktop, "workspace-overflow-notes");
            visible(desktop, "workspace-notes-panel", true);
            visible(desktop, "workspace-menu", false);
            text(desktop, "workspace-selections", "Tab changes: 2");
        }
        "workspace-narrow" => {
            assert_eq!(desktop.selected_flag("workspace-tab-notes"), Some(true));
            visible(desktop, "workspace-notes-panel", true);
        }
        "visual-next-image" | "visual-description" | "visual-recovery" => {
            act(desktop, "visual-next");
            let source = if case == "visual-next-image" {
                "/explorer-media/trend.png"
            } else {
                "/explorer-media/unavailable.png"
            };
            assert_eq!(
                desktop.image_source("visual-image").as_deref(),
                Some(source)
            );
            text(
                desktop,
                "visual-description",
                "A line chart that trends upward across five days.",
            );
            act(desktop, "visual-next");
            text(desktop, "visual-position", "Image 3 of 3");
            assert!(!desktop.enter_named("visual-next"));
            act(desktop, "visual-previous");
            act(desktop, "visual-previous");
            text(desktop, "visual-position", "Image 1 of 3");
            if case == "visual-next-image" {
                act(desktop, "visual-change");
                assert!(desktop
                    .named_text("visual-description")
                    .unwrap()
                    .contains("Tuesday 9"));
            }
        }
        _ => panic!("Missing Story outcome for {case}"),
    }
}
