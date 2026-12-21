//! Verify sample route wiring, native layout, and media asset mapping.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use crate::{
    explorer,
    sample_workflows::{
        desktop::{observe_sample_step, replay_sample_after_opening, sample_actions},
        protocol::{Action, Target},
    },
    simulated_sample_routes::perform,
    type_into,
};

struct ComponentRoute {
    card: &'static str,
    sequence: &'static str,
    panel: Target,
    control: &'static str,
}

const LANGUAGE: &[ComponentRoute] = &[
    ComponentRoute {
        card: "Label",
        sequence: "LABEL",
        panel: Target::Label,
        control: "label-mask",
    },
    ComponentRoute {
        card: "LayoutDirection",
        sequence: "LAYOUT_DIRECTION",
        panel: Target::LayoutDirection,
        control: "layout-direction-flip",
    },
    ComponentRoute {
        card: "LiveRegion",
        sequence: "LIVE_REGION",
        panel: Target::LiveRegion,
        control: "live-region-save",
    },
    ComponentRoute {
        card: "ThemeColors",
        sequence: "THEME_COLORS",
        panel: Target::ThemeColors,
        control: "theme-colors-preview",
    },
];

const NAVIGATION: &[ComponentRoute] = &[
    ComponentRoute {
        card: "Accordion",
        sequence: "ACCORDION",
        panel: Target::Accordion,
        control: "accordion-accessible",
    },
    ComponentRoute {
        card: "Breadcrumb",
        sequence: "BREADCRUMB",
        panel: Target::Breadcrumb,
        control: "breadcrumb-documents",
    },
    ComponentRoute {
        card: "Collapsible",
        sequence: "COLLAPSIBLE",
        panel: Target::Collapsible,
        control: "collapsible-outer",
    },
    ComponentRoute {
        card: "Dock",
        sequence: "DOCK",
        panel: Target::Dock,
        control: "dock-bottom",
    },
    ComponentRoute {
        card: "GridLayout",
        sequence: "GRID_LAYOUT",
        panel: Target::GridLayout,
        control: "grid-layout-edit",
    },
    ComponentRoute {
        card: "GroupBox",
        sequence: "GROUP_BOX",
        panel: Target::GroupBox,
        control: "group-box-notices",
    },
    ComponentRoute {
        card: "Resizable",
        sequence: "RESIZABLE",
        panel: Target::Resizable,
        control: "resizable-divider",
    },
    ComponentRoute {
        card: "Separator",
        sequence: "SEPARATOR",
        panel: Target::Separator,
        control: "separator-docs",
    },
    ComponentRoute {
        card: "Shell",
        sequence: "SHELL",
        panel: Target::Shell,
        control: "shell-events",
    },
    ComponentRoute {
        card: "Sidebar",
        sequence: "SIDEBAR",
        panel: Target::Sidebar,
        control: "sidebar-notes",
    },
    ComponentRoute {
        card: "StatusBar",
        sequence: "STATUS_BAR",
        panel: Target::StatusBar,
        control: "status-bar-end",
    },
    ComponentRoute {
        card: "Tabs",
        sequence: "TABS",
        panel: Target::Tabs,
        control: "tabs-details",
    },
    ComponentRoute {
        card: "Welcome",
        sequence: "WELCOME",
        panel: Target::Welcome,
        control: "welcome-open",
    },
    ComponentRoute {
        card: "RevealTabFocus",
        sequence: "REVEAL_TAB_FOCUS",
        panel: Target::RevealTabFocus,
        control: "reveal-tab-focus-field-14",
    },
];

const VISUALS: &[ComponentRoute] = &[
    ComponentRoute {
        card: "Avatar",
        sequence: "AVATAR",
        panel: Target::Avatar,
        control: "avatar-current-size",
    },
    ComponentRoute {
        card: "Badge",
        sequence: "BADGE",
        panel: Target::Badge,
        control: "badge-current-size",
    },
    ComponentRoute {
        card: "Carousel",
        sequence: "CAROUSEL",
        panel: Target::Carousel,
        control: "carousel-next",
    },
    ComponentRoute {
        card: "Chart",
        sequence: "CHART",
        panel: Target::Chart,
        control: "chart-update",
    },
    ComponentRoute {
        card: "DescriptionList",
        sequence: "DESCRIPTION_LIST",
        panel: Target::DescriptionList,
        control: "description-list-sample",
    },
    ComponentRoute {
        card: "Icon",
        sequence: "ICON",
        panel: Target::Icon,
        control: "icon-search",
    },
    ComponentRoute {
        card: "Image",
        sequence: "IMAGE",
        panel: Target::Image,
        control: "image-fail",
    },
    ComponentRoute {
        card: "Marker",
        sequence: "MARKER",
        panel: Target::Marker,
        control: "marker-sample",
    },
    ComponentRoute {
        card: "Tag",
        sequence: "TAG",
        panel: Target::Tag,
        control: "tag-filled-danger",
    },
];

#[valtron_test]
fn language_component_routes_draw_and_restore_each_card_in_one_session() {
    block_on_future_scoped(async {
        visit_components("language", LANGUAGE).await;
    });
}

#[valtron_test]
fn navigation_component_routes_draw_and_restore_each_card_in_one_session() {
    block_on_future_scoped(async {
        visit_components("navigation", NAVIGATION).await;
    });
}

#[valtron_test]
fn visual_component_routes_draw_and_restore_each_card_in_one_session() {
    block_on_future_scoped(async {
        visit_components("visuals", VISUALS).await;
    });
}

async fn visit_components(category: &str, routes: &[ComponentRoute]) {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.enter_named("catalog-components"));
        assert!(desktop.enter_named("gallery-category"));
        let category = format!("category-{category}");
        assert!(
            desktop.enter_named(&category),
            "{category}, server={server}"
        );
        for route in routes {
            let card = format!("gallery-card-{}", route.card);
            assert!(
                desktop.named_bounds(&card).is_some(),
                "{card}, server={server}"
            );
            assert!(desktop.enter_named(route.card), "{card}, server={server}");
            assert!(
                desktop.named_bounds(route.control).is_some(),
                "{} draws {}, server={server}",
                route.card,
                route.control
            );
            replay_sample_after_opening(&mut desktop, route.sequence, route.panel).await;
            if route.panel == Target::Accordion {
                desktop.set_reduce_motion(false);
            }
            assert_eq!(desktop.focused_name().as_deref(), Some(route.card));
        }
    }
}

struct StoryRoute {
    card: &'static str,
    sequence: &'static str,
    story: Target,
    screen: &'static str,
}

const STORY_ROUTES: &[StoryRoute] = &[
    StoryRoute {
        card: "focused-command",
        sequence: "FOCUSED_COMMAND",
        story: Target::FocusedCommand,
        screen: "language-case",
    },
    StoryRoute {
        card: "missing-command",
        sequence: "MISSING_COMMAND",
        story: Target::MissingCommand,
        screen: "language-case",
    },
    StoryRoute {
        card: "updated-list",
        sequence: "UPDATED_LIST",
        story: Target::UpdatedList,
        screen: "language-case",
    },
    StoryRoute {
        card: "concurrent-list",
        sequence: "CONCURRENT_LIST",
        story: Target::ConcurrentList,
        screen: "language-case",
    },
    StoryRoute {
        card: "photo-order",
        sequence: "PHOTO_ORDER",
        story: Target::PhotoOrder,
        screen: "language-case",
    },
    StoryRoute {
        card: "private-name",
        sequence: "PRIVATE_NAME",
        story: Target::PrivateName,
        screen: "language-case",
    },
    StoryRoute {
        card: "missing-counter",
        sequence: "MISSING_COUNTER",
        story: Target::MissingCounter,
        screen: "language-case",
    },
    StoryRoute {
        card: "workspace-return",
        sequence: "WORKSPACE_RETURN",
        story: Target::WorkspaceReturn,
        screen: "workspace-case",
    },
    StoryRoute {
        card: "workspace-overflow",
        sequence: "WORKSPACE_OVERFLOW",
        story: Target::WorkspaceOverflow,
        screen: "workspace-case",
    },
    StoryRoute {
        card: "workspace-narrow",
        sequence: "WORKSPACE_NARROW",
        story: Target::WorkspaceNarrow,
        screen: "workspace-case",
    },
    StoryRoute {
        card: "visual-next-image",
        sequence: "VISUAL_NEXT_IMAGE",
        story: Target::VisualNextImage,
        screen: "visual-case",
    },
    StoryRoute {
        card: "visual-description",
        sequence: "VISUAL_DESCRIPTION",
        story: Target::VisualDescription,
        screen: "visual-case",
    },
    StoryRoute {
        card: "visual-recovery",
        sequence: "VISUAL_RECOVERY",
        story: Target::VisualRecovery,
        screen: "visual-case",
    },
];

fn actions_after_opening(sequence: &str, opener: Target) -> impl Iterator<Item = Action> {
    let mut actions = sample_actions(sequence);
    assert_eq!(
        actions.find(|action| *action == Action::Enter(opener)),
        Some(Action::Enter(opener)),
        "{sequence} opens {opener:?}"
    );
    actions
}

#[valtron_test]
fn story_routes_restore_catalog_and_scrolled_position_in_one_session() {
    block_on_future_scoped(async {
        for server in [false, true] {
            let mut desktop = explorer(server).await;
            assert!(desktop.enter_named("catalog-stories"));
            for route in STORY_ROUTES {
                assert!(
                    desktop.enter_named(route.card),
                    "{}, server={server}",
                    route.card
                );
                assert!(
                    desktop.named_bounds(route.screen).is_some(),
                    "{}, server={server}",
                    route.card
                );
                replay_sample_after_opening(&mut desktop, route.sequence, route.story).await;
                assert_eq!(desktop.focused_name().as_deref(), Some(route.card));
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
    });
}

#[valtron_test]
fn sibling_sample_controls_keep_their_native_targets() {
    block_on_future_scoped(async {
        for server in [false, true] {
            let mut desktop = explorer(server).await;
            assert!(desktop.enter_named("catalog-components"));

            assert!(desktop.enter_named("Chart"));
            observe_sample_step(
                &mut desktop,
                "CHART",
                "chart_starts_with_seven_visits_on_tuesday",
            )
            .await;
            assert!(desktop.enter_named("chart-update"));
            observe_sample_step(
                &mut desktop,
                "CHART",
                "updating_chart_shows_nine_visits_in_its_value_and_summaries",
            )
            .await;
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
            observe_sample_step(&mut desktop, "SHELL", "choosing_events_replaces_activity").await;
            assert!(desktop.enter_named("shell-events"));
            observe_sample_step(
                &mut desktop,
                "SHELL",
                "reselecting_events_keeps_one_feed_change",
            )
            .await;
            assert!(desktop.named_bounds("shell-events-feed").is_some());
            assert!(desktop.named_bounds("shell-activity-feed").is_none());
        }
    });
}

#[valtron_test]
async fn workspace_resizes_between_native_tab_strip_and_more() {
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

#[valtron_test]
async fn components_back_restores_the_native_image_arrow_position() {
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

#[valtron_test]
async fn image_detail_maps_the_available_and_failed_assets() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.enter_named("catalog-components"));
        assert!(desktop.enter_named("Image"));
        for (action, source) in [
            ("image-next", "/explorer-media/trend.png"),
            ("image-fail", "/explorer-media/unavailable.png"),
            ("image-next", "/explorer-media/shares.png"),
            ("image-previous", "/explorer-media/unavailable.png"),
            ("image-previous", "/explorer-media/visits.png"),
        ] {
            assert!(desktop.enter_named(action));
            assert_eq!(
                desktop.image_source("image-sample").as_deref(),
                Some(source),
                "{action}"
            );
        }
        assert!(desktop.enter_named("image-fail"));
        assert!(desktop
            .named_text("image-description")
            .unwrap()
            .starts_with("Image unavailable."));
        assert!(desktop.enter_named("image-retry"));
        assert_eq!(
            desktop.image_source("image-sample").as_deref(),
            Some("/explorer-media/visits.png")
        );
    }
}

#[valtron_test]
async fn visual_story_routes_map_their_second_image_assets() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.enter_named("catalog-stories"));
        for (story, source) in [
            ("visual-next-image", "/explorer-media/trend.png"),
            ("visual-description", "/explorer-media/unavailable.png"),
            ("visual-recovery", "/explorer-media/unavailable.png"),
        ] {
            assert!(desktop.enter_named(story));
            assert!(desktop.enter_named("visual-next"));
            assert_eq!(
                desktop.image_source("visual-image").as_deref(),
                Some(source),
                "{story}"
            );
            assert!(desktop.enter_named("show-catalog"));
        }
    }
}

#[valtron_test]
async fn tabs_preview_fits_two_native_targets_in_one_row() {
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

#[valtron_test]
async fn sample_media_fits_the_native_view_and_resolves_assets() {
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

#[valtron_test]
async fn language_direction_mirrors_native_controls_and_restores_position() {
    for server in [false, true] {
        let mut desktop = open_component(server, "language", "LayoutDirection").await;
        let before = desktop
            .named_bounds("layout-direction-save")
            .unwrap()
            .origin
            .x;
        assert!(desktop.enter_named("layout-direction-flip"));
        let save = desktop.named_bounds("layout-direction-save").unwrap();
        let cancel = desktop.named_bounds("layout-direction-cancel").unwrap();
        assert!(save.origin.x > cancel.origin.x);
        assert!(desktop.enter_named("layout-direction-details"));
        assert!(desktop.enter_named("layout-direction-save"));
        assert!(desktop.enter_named("layout-direction-reset"));
        assert_eq!(
            desktop
                .named_bounds("layout-direction-save")
                .unwrap()
                .origin
                .x,
            before
        );
    }
}

#[valtron_test]
async fn grid_tile_rows_reflow_and_reset_to_the_initial_alignment() {
    for server in [false, true] {
        let mut desktop = open_component(server, "navigation", "GridLayout").await;
        for action in actions_after_opening("GRID_LAYOUT", Target::GridLayout) {
            assert!(perform(&mut desktop, action), "{action:?}");
            if action == Action::Enter(Target::GridLayoutColumns) {
                let activity = desktop.named_bounds("grid-layout-activity").unwrap();
                let status = desktop.named_bounds("grid-layout-status").unwrap();
                assert!(activity.origin.y > status.origin.y);
            }
            if action == Action::Enter(Target::GridLayoutReset) {
                let activity = desktop.named_bounds("grid-layout-activity").unwrap();
                let status = desktop.named_bounds("grid-layout-status").unwrap();
                assert_eq!(activity.origin.y, status.origin.y);
            }
        }
    }
}

#[valtron_test]
async fn resizable_left_pane_draws_at_the_initial_and_compact_widths() {
    for server in [false, true] {
        let mut desktop = open_component(server, "navigation", "Resizable").await;
        assert_eq!(
            desktop.named_bounds("resizable-left").unwrap().size.width,
            px(220.)
        );
        assert!(desktop.enter_named("resizable-compact"));
        assert_eq!(
            desktop.named_bounds("resizable-left").unwrap().size.width,
            px(140.)
        );
    }
}

#[valtron_test]
async fn status_bar_end_moves_document_and_reset_restores_its_bounds() {
    for server in [false, true] {
        let mut desktop = open_component(server, "navigation", "StatusBar").await;
        let center = desktop.named_bounds("status-bar-document").unwrap();
        assert!(desktop.enter_named("status-bar-end"));
        assert!(
            desktop
                .named_bounds("status-bar-document")
                .unwrap()
                .origin
                .x
                > center.origin.x
        );
        assert!(desktop.enter_named("status-bar-reset"));
        assert_eq!(desktop.named_bounds("status-bar-document").unwrap(), center);
    }
}

#[valtron_test]
async fn welcome_scroll_moves_the_last_paragraph_after_reopening() {
    for server in [false, true] {
        let mut desktop = open_component(server, "navigation", "Welcome").await;
        for action in actions_after_opening("WELCOME", Target::Welcome) {
            if action == Action::ScrollIntroduction {
                let before = desktop
                    .named_bounds("welcome-paragraph-12")
                    .unwrap()
                    .origin
                    .y;
                assert!(perform(&mut desktop, action));
                assert!(
                    desktop
                        .named_bounds("welcome-paragraph-12")
                        .unwrap()
                        .origin
                        .y
                        < before
                );
            } else {
                assert!(perform(&mut desktop, action));
            }
        }
    }
}

#[valtron_test]
async fn description_list_orders_owner_separator_and_size_in_each_layout() {
    for server in [false, true] {
        let mut desktop = open_component(server, "visuals", "DescriptionList").await;
        assert_description_order(&desktop);
        assert!(desktop.enter_named("description-list-vertical"));
        assert!(desktop.enter_named("description-list-bordered"));
        assert_description_order(&desktop);
        assert!(desktop.enter_named("description-list-reset"));
        assert_description_order(&desktop);
    }
}

fn assert_description_order(desktop: &HeadlessDesktop) {
    let owner = desktop.named_bounds("description-list-owner").unwrap();
    let separator = desktop.named_bounds("description-list-separator").unwrap();
    let size = desktop.named_bounds("description-list-size").unwrap();
    assert!(owner.origin.y < separator.origin.y && separator.origin.y < size.origin.y);
}

#[valtron_test]
async fn replacing_the_search_icon_changes_its_drawn_outline() {
    for server in [false, true] {
        let mut desktop = open_component(server, "visuals", "Icon").await;
        let plot = "icon-search-glyph";
        let before = desktop.plot_mark_points(plot, "search-lens").unwrap();
        assert!(desktop.enter_named("icon-replace"));
        assert_ne!(
            desktop.plot_mark_points(plot, "search-lens").unwrap(),
            before
        );
    }
}

#[valtron_test]
fn quantity_stories_open_their_form_and_restore_card_focus_in_one_session() {
    block_on_future_scoped(async {
        for server in [false, true] {
            let mut desktop = explorer(server).await;
            assert!(desktop.enter_named("catalog-stories"));
            for (card, opener, sequence, preview) in [
                (
                    "quantity-range",
                    Target::QuantityRange,
                    "QUANTITY_RANGE",
                    "showing_stories_displays_the_quantity_range_hint",
                ),
                (
                    "quantity-correction",
                    Target::QuantityCorrection,
                    "QUANTITY_CORRECTION",
                    "showing_stories_displays_the_quantity_correction_hint",
                ),
                (
                    "quantity-trailing-text",
                    Target::QuantityTrailingText,
                    "QUANTITY_TRAILING_TEXT",
                    "showing_stories_displays_the_quantity_trailing_text_hint",
                ),
            ] {
                observe_sample_step(&mut desktop, sequence, preview).await;
                assert!(desktop.enter_named(card));
                replay_sample_after_opening(&mut desktop, sequence, opener).await;
                assert_eq!(desktop.focused_name().as_deref(), Some(card));
            }
        }
    });
}

async fn open_component(server: bool, category: &str, panel: &str) -> HeadlessDesktop {
    let mut desktop = explorer(server).await;
    assert!(desktop.enter_named("catalog-components"));
    assert!(desktop.enter_named("gallery-category"));
    assert!(desktop.enter_named(&format!("category-{category}")));
    assert!(desktop.enter_named(panel));
    desktop
}
