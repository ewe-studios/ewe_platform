use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size};

use super::{explorer, sample_outcomes, type_into};

const LANGUAGE: &[(&str, &str)] = &[
    ("Label", "label-mask"),
    ("LayoutDirection", "layout-direction-flip"),
    ("LiveRegion", "live-region-save"),
    ("ThemeColors", "theme-colors-preview"),
];

// WHY: The language controls use their named actions in the real gallery.
// WHAT: Open each sample, perform its outcome, reset, and return in both modes.
#[valtron_test]
async fn assigned_language_sample_outcomes() {
    component_outcomes("language", LANGUAGE).await;
}

const NAVIGATION: &[(&str, &str)] = &[
    ("Accordion", "accordion-plain"),
    ("Breadcrumb", "breadcrumb-documents"),
    ("Collapsible", "collapsible-outer"),
    ("Dock", "dock-bottom"),
    ("GridLayout", "grid-layout-edit"),
    ("GroupBox", "group-box-notices"),
    ("Resizable", "resizable-divider"),
    ("Separator", "separator-docs"),
    ("Shell", "shell-events"),
    ("Sidebar", "sidebar-notes"),
    ("StatusBar", "status-bar-end"),
    ("Tabs", "tabs-details"),
    ("Welcome", "welcome-open"),
    ("RevealTabFocus", "reveal-tab-focus-field-14"),
];

// WHY: The navigation controls use their named actions in the real gallery.
// WHAT: Open each sample, perform its outcome, reset, and return in both modes.
#[valtron_test]
async fn assigned_navigation_sample_outcomes() {
    component_outcomes("navigation", NAVIGATION).await;
}

const VISUALS: &[(&str, &str)] = &[
    ("Avatar", "avatar-fail"),
    ("Badge", "badge-count"),
    ("Carousel", "carousel-next"),
    ("Chart", "chart-update"),
    ("DescriptionList", "description-list-sample"),
    ("Icon", "icon-search"),
    ("Image", "image-fail"),
    ("Marker", "marker-sample"),
    ("Tag", "tag-danger"),
];

// WHY: The visual controls use their named actions in the real gallery.
// WHAT: Open each sample, perform its outcome, reset, and return in both modes.
#[valtron_test]
async fn assigned_visual_sample_outcomes() {
    component_outcomes("visuals", VISUALS).await;
}
async fn component_outcomes(category: &str, samples: &[(&str, &str)]) {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.enter_named("catalog-components"));
        assert!(desktop.enter_named("gallery-category"));
        let category = format!("category-{category}");
        assert!(
            desktop.enter_named(&category),
            "{category}, server={server}"
        );
        for &(key, target) in samples {
            let card = format!("gallery-card-{key}");
            assert!(
                desktop.named_bounds(&card).is_some(),
                "{card}, server={server}"
            );
            assert!(desktop.enter_named(key), "{key}, server={server}");
            assert!(
                desktop.named_bounds(target).is_some(),
                "{key} must draw {target}, server={server}"
            );
            sample_outcomes::component(&mut desktop, key);
            assert!(desktop.enter_named("panel-back"), "{key}, server={server}");
            assert_eq!(desktop.focused_name().as_deref(), Some(key));
        }
    }
}

// WHY: Actions in one sample keep sibling and catalog state independent.
// WHAT: Update chart data, browse a carousel, open nested rows and reselect the active feed.
#[valtron_test]
async fn component_sample_actions_change_their_own_native_targets() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.enter_named("catalog-components"));
        assert!(desktop.enter_named("Chart"));
        let prior = desktop.named_text("chart-visit-summary").unwrap();
        assert!(prior.contains("Tuesday: 7"), "{prior}");
        assert!(desktop.enter_named("chart-update"));
        let current = desktop.named_text("chart-visit-summary").unwrap();
        assert!(current.contains("Tuesday: 9"), "{current}");
        assert!(desktop.enter_named("panel-back"));
        assert!(desktop.enter_named("Carousel"));
        assert!(desktop.image_source("carousel-visits").is_some());
        assert!(!desktop.enter_named("carousel-previous"));
        assert!(desktop.enter_named("carousel-next"));
        assert!(desktop.image_source("carousel-trend").is_some());
        assert!(desktop.enter_named("carousel-previous"));
        assert!(desktop.image_source("carousel-visits").is_some());
        assert!(desktop.enter_named("panel-back"));
        assert!(desktop.enter_named("Collapsible"));
        assert!(!desktop.enter_named("collapsible-inner"));
        assert!(desktop.enter_named("collapsible-outer"));
        assert!(desktop.enter_named("collapsible-inner"));
        assert!(desktop.named_bounds("collapsible-inner-content").is_some());
        assert!(desktop.enter_named("collapsible-outer"));
        assert!(!desktop.enter_named("collapsible-inner"));
        assert!(desktop.enter_named("panel-back"));
        assert!(desktop.enter_named("Shell"));
        assert!(desktop.enter_named("shell-events"));
        assert_eq!(desktop.named_text("shell-changes").as_deref(), Some("1"));
        assert!(desktop.enter_named("shell-events"));
        assert_eq!(desktop.named_text("shell-changes").as_deref(), Some("1"));
        assert!(desktop.named_bounds("shell-events-feed").is_some());
        assert!(desktop.named_bounds("shell-activity-feed").is_none());
    }
}

// WHY: A Stories card keeps the reader's place when its workflow closes.
// WHAT: Open and return from all assigned cases and compare one scrolled card's position.
#[valtron_test]
async fn assigned_story_routes_keep_the_catalog_focus_and_scrolled_position() {
    let routes = [
        ("focused-command", "language-case"),
        ("missing-command", "language-case"),
        ("updated-list", "language-case"),
        ("concurrent-list", "language-case"),
        ("photo-order", "language-case"),
        ("private-name", "language-case"),
        ("missing-counter", "language-case"),
        ("workspace-return", "workspace-case"),
        ("workspace-overflow", "workspace-case"),
        ("workspace-narrow", "workspace-case"),
        ("visual-next-image", "visual-case"),
        ("visual-description", "visual-case"),
        ("visual-recovery", "visual-case"),
    ];
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.enter_named("catalog-stories"));
        for (key, screen) in routes {
            assert!(desktop.enter_named(key), "{key}, server={server}");
            assert!(
                desktop.named_bounds(screen).is_some(),
                "{key}, server={server}"
            );
            sample_outcomes::story(&mut desktop, key);
            assert!(
                desktop.enter_named("show-catalog"),
                "{key}, server={server}"
            );
            assert_eq!(desktop.focused_name().as_deref(), Some(key));
        }

        desktop.resize(size(px(1320.), px(530.)));
        type_into(&mut desktop, "story-search", "a");
        let key = "visual-recovery";
        let viewport = desktop.named_bounds("story-results-scroll").unwrap();
        let old = desktop.named_bounds(key).unwrap();
        let offset = viewport.center().y - old.center().y;
        assert!(offset < px(0.));
        desktop.scroll_to_offset("story-results-scroll", offset);
        let card = desktop.named_bounds(key).unwrap();
        let point = card.center();
        assert!(
            viewport.contains(&point),
            "{key}, server={server}, viewport={viewport:?}, card={card:?}"
        );
        desktop.pointer_press(point);
        desktop.pointer_release(point);
        assert!(
            desktop.named_bounds("visual-case").is_some(),
            "{key}, server={server}, viewport={viewport:?}, card={card:?}, error={:?}",
            desktop.surface_error()
        );
        assert!(desktop.enter_named("show-catalog"));
        assert_eq!(desktop.named_value("story-search").as_deref(), Some("a"));
        assert_eq!(desktop.focused_name().as_deref(), Some(key));
        assert_eq!(desktop.named_bounds(key).unwrap().origin.y, card.origin.y);
    }
}

// WHY: The fourteenth field must follow the keyboard into view.
// WHAT: Traverse to the end and back within the real Reveal Tab Focus panel.
#[valtron_test]
async fn reveal_tab_focus_scrolls_fourteen_named_fields_in_both_directions() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.enter_named("catalog-components"));
        assert!(desktop.enter_named("RevealTabFocus"));
        assert!(!desktop.focus_row_is_visible("reveal-tab-focus-field-14"));
        assert!(desktop.focus_named("reveal-tab-focus-field-1"));
        for index in 2..=14 {
            desktop.press_key("tab");
            let name = format!("reveal-tab-focus-field-{index}");
            assert_eq!(desktop.focused_name().as_deref(), Some(name.as_str()));
            assert!(
                desktop.focus_row_is_visible(&name),
                "{name}, server={server}"
            );
        }
        for index in (1..14).rev() {
            desktop.press_key("shift-tab");
            let name = format!("reveal-tab-focus-field-{index}");
            assert_eq!(desktop.focused_name().as_deref(), Some(name.as_str()));
            assert!(
                desktop.focus_row_is_visible(&name),
                "{name}, server={server}"
            );
        }
    }
}

// WHY: Window width must not change the selected workspace tab.
// WHAT: Move Notes through native More, reselect it, and widen the view again.
#[valtron_test]
async fn workspace_narrow_moves_the_same_named_tab_without_an_extra_selection() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.enter_named("catalog-stories"));
        assert!(desktop.enter_named("workspace-narrow"));
        assert!(desktop.focus_named("workspace-tab-notes"));
        assert!(desktop.named_bounds("workspace-more").is_none());
        assert!(desktop.named_bounds("workspace-notes-panel").is_some());
        desktop.resize(size(px(640.), px(760.)));
        assert_eq!(desktop.focused_name().as_deref(), Some("workspace-more"));
        assert!(desktop.enter_named("workspace-more"));
        assert!(desktop.enter_named("workspace-tab-notes"));
        assert!(desktop.named_bounds("workspace-notes-panel").is_some());
        assert_eq!(
            desktop.named_text("workspace-selections").as_deref(),
            Some("Tab changes: 0")
        );
        desktop.resize(size(px(1320.), px(900.)));
        assert!(desktop.focus_named("workspace-tab-notes"));
        assert!(desktop.named_bounds("workspace-more").is_none());
    }
}

// WHY: A preview prefixes both the plot and its named accessible values.
// WHAT: Open the Chart preview and move the native guide to a named plotted value.
#[valtron_test]
async fn chart_preview_keeps_its_accessible_guides_after_namespacing() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.enter_named("catalog-components"));
        type_into(&mut desktop, "component-search", "chart");
        let plot = "gallery-chart-signed-plot";
        assert!(desktop.focus_named(plot));
        desktop.press_key("right");
        assert!(
            desktop.plot_guide_label(plot).is_some(),
            "Select a named value, server={server}"
        );
    }
}

// WHY: Back restores a filtered Components viewport and its arrow focus.
// WHAT: Select Visuals, scroll to Image, use its arrow, and return to the same place.
#[valtron_test]
async fn components_back_restores_the_scrolled_image_arrow_and_filter() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        desktop.resize(size(px(1320.), px(590.)));
        assert!(desktop.enter_named("catalog-components"));
        assert!(desktop.enter_named("gallery-category"));
        assert!(desktop.enter_named("category-visuals"));
        type_into(&mut desktop, "component-search", "a");
        assert!(desktop.named_bounds("gallery-card-Accordion").is_none());
        let viewport = desktop.named_bounds("component-results-scroll").unwrap();
        let initial = desktop.named_bounds("Image").unwrap();
        let offset = viewport.center().y - initial.center().y;
        assert!(offset < px(0.), "{viewport:?} {initial:?}");
        desktop.scroll_to_offset("component-results-scroll", offset);
        let image = desktop.named_bounds("Image").unwrap();
        let point = image.center();
        assert!(viewport.contains(&point), "{viewport:?} {image:?}");
        desktop.pointer_press(point);
        desktop.pointer_release(point);
        assert!(
            desktop.named_bounds("image-demo").is_some(),
            "server={server}, viewport={viewport:?}, chevron={image:?}, error={:?}",
            desktop.surface_error()
        );
        assert!(desktop.enter_named("panel-back"));
        assert_eq!(
            desktop.named_value("component-search").as_deref(),
            Some("a")
        );
        assert_eq!(desktop.focused_name().as_deref(), Some("Image"));
        assert_eq!(
            desktop.named_bounds("Image").unwrap().origin.y,
            image.origin.y
        );
        assert!(desktop.named_bounds("gallery-card-Accordion").is_none());
    }
}

// WHY: An unreadable chart must not block browsing the other images.
// WHAT: Fail the second detail image, read its description, and return to the first.
#[valtron_test]
async fn image_detail_browses_past_an_unavailable_second_image() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.enter_named("catalog-components"));
        assert!(desktop.enter_named("Image"));
        assert!(desktop.enter_named("image-next"));
        assert_eq!(
            desktop.image_source("image-sample").as_deref(),
            Some("/explorer-media/trend.png")
        );
        assert!(desktop.enter_named("image-fail"));
        assert!(desktop
            .named_text("image-description")
            .unwrap()
            .starts_with("Image unavailable."));
        assert!(desktop.enter_named("image-next"));
        assert_eq!(
            desktop.image_source("image-sample").as_deref(),
            Some("/explorer-media/shares.png")
        );
        assert!(desktop.enter_named("image-previous"));
        assert_eq!(
            desktop.image_source("image-sample").as_deref(),
            Some("/explorer-media/unavailable.png")
        );
        assert!(desktop.enter_named("image-previous"));
        assert_eq!(
            desktop.image_source("image-sample").as_deref(),
            Some("/explorer-media/visits.png")
        );
    }
}

// WHY: The Tabs preview must fit alongside the other gallery samples.
// WHAT: Keep two working tabs on one line and leave More and Profile in the detail.
#[valtron_test]
async fn tabs_preview_shows_two_interactive_choices_in_one_row() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.enter_named("catalog-components"));
        let overview = desktop.named_bounds("gallery-tabs-overview").unwrap();
        let details = desktop.named_bounds("gallery-tabs-details").unwrap();
        assert_eq!(overview.origin.y, details.origin.y);
        assert!(details.left() >= overview.right() + px(8.));
        assert!(desktop.named_bounds("gallery-tabs-more").is_none());
        assert!(desktop.named_bounds("gallery-tabs-profile").is_none());
        assert!(desktop.enter_named("gallery-tabs-details"));
        assert_eq!(
            desktop.named_text("gallery-tabs-selected").as_deref(),
            Some("Details is selected")
        );
        assert!(desktop.enter_named("Tabs"));
        assert!(desktop.named_bounds("tabs-profile").is_some());
    }
}

// WHY: The language cards preview different results from the same command.
// WHAT: Read the translated value, fallback value, and refreshed list row on their own cards.
#[valtron_test]
async fn language_story_previews_show_the_outcome_specific_examples() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.enter_named("catalog-stories"));
        for (name, value) in [
            ("story-preview-focused-command-secondary", "Fichier"),
            ("story-preview-missing-command-fallback", "File"),
            ("story-preview-updated-list-update", "Archive"),
            ("story-preview-concurrent-list-update", "Archive"),
            ("story-preview-photo-order-secondary", "5枚中2枚目"),
            ("story-preview-private-name-value", "File {draft}"),
            ("story-preview-missing-counter-fallback", "Photo 2 of 5"),
        ] {
            assert_eq!(desktop.named_text(name).as_deref(), Some(value), "{name}");
        }
    }
}

// WHY: The named glyph and portrait are controls with small media samples.
// WHAT: Constrain both images and give the chart Story a readable image area.
#[valtron_test]
async fn media_samples_fit_their_native_roles_and_story_layout() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.enter_named("catalog-components"));
        assert!(desktop.enter_named("Avatar"));
        let avatar = desktop.named_bounds("avatar-jason").unwrap();
        assert!(
            avatar.size.width <= px(64.) && avatar.size.height <= px(64.),
            "{avatar:?}"
        );
        assert!(desktop
            .resolved_image_path("avatar-jason")
            .unwrap()
            .ends_with("avatar-jason.png"));
        assert!(desktop.enter_named("panel-back"));
        assert!(desktop.enter_named("Icon"));
        let glyph = desktop.named_bounds("icon-named-search").unwrap();
        assert!(
            glyph.size.width <= px(40.) && glyph.size.height <= px(40.),
            "{glyph:?}"
        );
        assert!(desktop.enter_named("panel-back"));
        assert!(desktop.enter_named("catalog-stories"));
        assert!(desktop.enter_named("visual-next-image"));
        let chart = desktop.named_bounds("visual-image").unwrap();
        assert!(
            chart.size.width >= px(180.) && chart.size.height >= px(100.),
            "{chart:?}"
        );
        assert!(desktop.resolved_image_path("visual-image").is_some());
    }
}

// A buyer sees the same allowed range before and after opening the form.
#[valtron_test]
async fn story_review_quantity_cards_match_the_form_and_accepted_limits() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.enter_named("catalog-stories"));
        for (key, quantity) in [
            ("quantity-range", "2000"),
            ("quantity-correction", "1"),
            ("quantity-trailing-text", "11"),
        ] {
            let hint = desktop.named_text(&format!("story-quantity-hint-{key}"));
            assert_eq!(
                hint.as_deref(),
                Some("Enter a quantity from 1 to 2000."),
                "{key}"
            );
            assert!(desktop.enter_named(key));
            assert_eq!(desktop.named_text("quantity-feedback"), hint);
            type_into(&mut desktop, "order-quantity", quantity);
            assert_eq!(
                desktop.named_text("order-receipt"),
                Some(format!("Order quantity: {quantity}"))
            );
            assert!(desktop.enter_named("show-catalog"));
            assert_eq!(desktop.focused_name().as_deref(), Some(key));
        }
    }
}

// A language change updates the return label without changing its destination.
#[valtron_test]
async fn story_review_return_label_tracks_the_language_and_restores_focus() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.enter_named("catalog-stories"));
        assert!(desktop.enter_named("focused-command"));
        for (locale, label) in [
            ("language-fr", "Retour aux scénarios"),
            ("language-ja", "シナリオに戻る"),
            ("language-ar", "العودة إلى القصص"),
            ("language-en", "Back to stories"),
        ] {
            assert!(desktop.invoke_named(locale));
            assert_eq!(
                desktop.named_text("show-catalog").as_deref(),
                Some(label),
                "{locale}"
            );
        }
        assert!(desktop.enter_named("show-catalog"));
        assert_eq!(desktop.focused_name().as_deref(), Some("focused-command"));
        assert!(desktop.named_bounds("story-search").is_some());
    }
}
