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
        "Label" => label(desktop),
        "LayoutDirection" => layout_direction(desktop),
        "LiveRegion" => live_region(desktop),
        "ThemeColors" => theme_colors(desktop),
        "Accordion" => accordion(desktop),
        "Breadcrumb" => breadcrumb(desktop),
        "Collapsible" => collapsible(desktop),
        "Dock" => dock(desktop),
        "GridLayout" => grid_layout(desktop),
        "GroupBox" => group_box(desktop),
        "Resizable" => resizable(desktop),
        "Separator" => separator(desktop),
        "Shell" => shell(desktop),
        "Sidebar" => sidebar(desktop),
        "StatusBar" => status_bar(desktop),
        "Tabs" => tabs(desktop),
        "Welcome" => welcome(desktop),
        "RevealTabFocus" => reveal_tab_focus(desktop),
        "Avatar" => avatar(desktop),
        "Badge" => badge(desktop),
        "Carousel" => carousel(desktop),
        "Chart" => chart(desktop),
        "DescriptionList" => description_list(desktop),
        "Icon" => icon(desktop),
        "Image" => image(desktop),
        "Marker" => marker(desktop),
        "Tag" => tag(desktop),
        _ => panic!("Missing component outcome for {key}"),
    }
}

fn label(desktop: &mut HeadlessDesktop) {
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

fn layout_direction(desktop: &mut HeadlessDesktop) {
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

fn live_region(desktop: &mut HeadlessDesktop) {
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

fn theme_colors(desktop: &mut HeadlessDesktop) {
    text(desktop, "theme-colors-current", "Paper");
    act(desktop, "theme-colors-preview");
    text(desktop, "theme-colors-current", "Paper");
    text(desktop, "theme-colors-candidate", "Ink");
    act(desktop, "theme-colors-apply");
    text(desktop, "theme-colors-current", "Ink");
    act(desktop, "theme-colors-reset");
    text(desktop, "theme-colors-current", "Paper");
}

fn accordion(desktop: &mut HeadlessDesktop) {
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

fn breadcrumb(desktop: &mut HeadlessDesktop) {
    act(desktop, "breadcrumb-documents");
    text(desktop, "breadcrumb-result", "Selected: Documents");
    assert!(!desktop.enter_named("breadcrumb-current"));
    act(desktop, "breadcrumb-reset");
    text(desktop, "breadcrumb-result", "Selected: Home");
}

fn collapsible(desktop: &mut HeadlessDesktop) {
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

fn dock(desktop: &mut HeadlessDesktop) {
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

fn grid_layout(desktop: &mut HeadlessDesktop) {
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

fn group_box(desktop: &mut HeadlessDesktop) {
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

fn resizable(desktop: &mut HeadlessDesktop) {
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

fn separator(desktop: &mut HeadlessDesktop) {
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

fn shell(desktop: &mut HeadlessDesktop) {
    act(desktop, "shell-events");
    visible(desktop, "shell-events-feed", true);
    visible(desktop, "shell-activity-feed", false);
    act(desktop, "shell-events");
    text(desktop, "shell-changes", "1");
    act(desktop, "shell-reset");
    text(desktop, "shell-changes", "0");
    visible(desktop, "shell-activity-feed", true);
}

fn sidebar(desktop: &mut HeadlessDesktop) {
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

fn status_bar(desktop: &mut HeadlessDesktop) {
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

fn tabs(desktop: &mut HeadlessDesktop) {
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

fn welcome(desktop: &mut HeadlessDesktop) {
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

fn reveal_tab_focus(desktop: &mut HeadlessDesktop) {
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

fn avatar(desktop: &mut HeadlessDesktop) {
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

fn badge(desktop: &mut HeadlessDesktop) {
    text(desktop, "badge-unread", "3");
    act(desktop, "badge-count");
    text(desktop, "badge-unread", "99+");
    text(desktop, "badge-available", "●");
    visible(desktop, "badge-pinned", true);
    act(desktop, "badge-reset");
    text(desktop, "badge-unread", "3");
}

fn carousel(desktop: &mut HeadlessDesktop) {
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

fn chart(desktop: &mut HeadlessDesktop) {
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

fn description_list(desktop: &mut HeadlessDesktop) {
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

fn icon(desktop: &mut HeadlessDesktop) {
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

fn image(desktop: &mut HeadlessDesktop) {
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

fn marker(desktop: &mut HeadlessDesktop) {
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

fn tag(desktop: &mut HeadlessDesktop) {
    text(desktop, "tag-danger", "Danger");
    act(desktop, "tag-appearance");
    text(desktop, "tag-danger", "Danger");
    act(desktop, "tag-reset");
    text(desktop, "tag-danger", "Danger");
}

pub(super) fn story(desktop: &mut HeadlessDesktop, case: &str) {
    match case {
        "focused-command" => focused_command(desktop),
        "missing-command" => missing_command(desktop),
        "updated-list" | "concurrent-list" => updated_list(desktop, case),
        "photo-order" => photo_order(desktop),
        "private-name" => private_name(desktop),
        "missing-counter" => missing_counter(desktop),
        "workspace-return" => workspace_return(desktop),
        "workspace-overflow" => workspace_overflow(desktop),
        "workspace-narrow" => workspace_narrow(desktop),
        "visual-next-image" | "visual-description" | "visual-recovery" => {
            visual_next_image(desktop, case);
        }
        _ => panic!("Missing Story outcome for {case}"),
    }
}

fn focused_command(desktop: &mut HeadlessDesktop) {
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

fn missing_command(desktop: &mut HeadlessDesktop) {
    act(desktop, "language-fr");
    text(desktop, "file-command", "File");
    act(desktop, "file-command");
    text(desktop, "file-menu-count", "Ouvertures du menu Fichier : 1");
    act(desktop, "language-en");
}

fn updated_list(desktop: &mut HeadlessDesktop, case: &str) {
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

fn photo_order(desktop: &mut HeadlessDesktop) {
    act(desktop, "language-ja");
    text(desktop, "photo-counter", "5枚中2枚目");
    text(desktop, "selected-photo", "選択中の写真：2枚目");
    act(desktop, "language-en");
}

fn private_name(desktop: &mut HeadlessDesktop) {
    act(desktop, "language-fr");
    text(desktop, "private-file-name", "File {draft}");
    act(desktop, "language-en");
}

fn missing_counter(desktop: &mut HeadlessDesktop) {
    act(desktop, "language-fr");
    text(desktop, "photo-counter", "Photo 2 of 5");
    text(desktop, "file-command", "Fichier");
    act(desktop, "language-en");
}

fn workspace_return(desktop: &mut HeadlessDesktop) {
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

fn workspace_overflow(desktop: &mut HeadlessDesktop) {
    act(desktop, "workspace-tab-photos");
    act(desktop, "workspace-more");
    act(desktop, "workspace-overflow-notes");
    visible(desktop, "workspace-notes-panel", true);
    visible(desktop, "workspace-menu", false);
    text(desktop, "workspace-selections", "Tab changes: 2");
}

fn workspace_narrow(desktop: &mut HeadlessDesktop) {
    assert_eq!(desktop.selected_flag("workspace-tab-notes"), Some(true));
    visible(desktop, "workspace-notes-panel", true);
}

fn visual_next_image(desktop: &mut HeadlessDesktop, case: &str) {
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
