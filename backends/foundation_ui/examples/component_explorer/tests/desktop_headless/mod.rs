//! Verify public Explorer routes through the simulated desktop host.

#[path = "../acceptance/controls/avatar/mod.rs"]
mod avatar;
#[path = "../integration/panels/avatar_simulated_desktop.rs"]
mod avatar_integration;
#[path = "../acceptance/controls/badge/mod.rs"]
mod badge;
#[path = "../integration/panels/badge_simulated_desktop.rs"]
mod badge_integration;
mod button_variants;
#[path = "../infra/chart_desktop.rs"]
mod chart_desktop;
mod chart_review;
#[path = "../integration/panels/chart_simulated_desktop.rs"]
mod chart_simulated_desktop;
#[path = "../acceptance/controls/checkbox/mod.rs"]
mod checkbox;
#[path = "../integration/panels/checkbox_simulated_desktop.rs"]
mod checkbox_integration;
mod collection_viewports;
mod datatable_review;
mod datepicker_review;
mod desktop_review_details;
mod detail_shell;
mod dialog_review;
#[path = "../acceptance/controls/grid_layout/mod.rs"]
mod grid_layout;
#[path = "../integration/panels/grid_layout_simulated_desktop.rs"]
mod grid_layout_integration;
mod image_review;
mod input_examples;
mod input_review;
mod input_sizes;
mod message_samples;
mod number_input_review;
mod owned_outcomes;
#[path = "../integration/panels/pagination_simulated_desktop.rs"]
mod pagination_integration;
#[path = "../acceptance/controls/pagination/navigation/mod.rs"]
mod pagination_navigation;
mod popover_review;
#[path = "../acceptance/controls/progress/mod.rs"]
mod progress;
#[path = "../integration/panels/progress_simulated_desktop.rs"]
mod progress_integration;
#[path = "../acceptance/controls/radio/mod.rs"]
mod radio;
#[path = "../integration/panels/radio_simulated_desktop.rs"]
mod radio_integration;
#[path = "../integration/panels/rating_simulated_desktop.rs"]
mod rating_integration;
#[path = "../acceptance/controls/rating/navigation/mod.rs"]
mod rating_navigation;
mod sample_outcomes;
mod sample_routes;
mod settings_forms;
mod sidebar_review;
#[path = "../infra/simulated_avatar.rs"]
mod simulated_avatar;
#[path = "../infra/simulated_badge.rs"]
mod simulated_badge;
#[path = "../infra/simulated_checkbox.rs"]
mod simulated_checkbox;
#[path = "../infra/simulated_grid_layout.rs"]
mod simulated_grid_layout;
#[path = "../infra/simulated_pagination.rs"]
mod simulated_pagination;
#[path = "../infra/simulated_progress.rs"]
mod simulated_progress;
#[path = "../infra/simulated_radio.rs"]
mod simulated_radio;
#[path = "../infra/simulated_rating.rs"]
mod simulated_rating;
#[path = "../infra/simulated_slider.rs"]
mod simulated_slider;
#[path = "../infra/simulated_stepper.rs"]
mod simulated_stepper;
#[path = "../infra/simulated_tabs.rs"]
mod simulated_tabs;
#[path = "../infra/simulated_toggle.rs"]
mod simulated_toggle;
#[path = "../acceptance/controls/slider/mod.rs"]
mod slider;
#[path = "../integration/panels/slider_simulated_desktop.rs"]
mod slider_integration;
#[path = "../acceptance/controls/stepper/mod.rs"]
mod stepper;
#[path = "../integration/panels/stepper_simulated_desktop.rs"]
mod stepper_integration;
#[path = "../acceptance/controls/switch/mod.rs"]
mod switch;
#[path = "../integration/panels/switch_simulated_desktop.rs"]
mod switch_integration;
#[path = "../integration/table_export.rs"]
mod table_export;
#[path = "../acceptance/controls/tabs/mod.rs"]
mod tabs;
#[path = "../integration/panels/tabs_simulated_desktop.rs"]
mod tabs_integration;
#[path = "../acceptance/controls/toggle/mod.rs"]
mod toggle;
#[path = "../integration/panels/toggle_simulated_desktop.rs"]
mod toggle_integration;
mod tree_review;

use std::sync::Arc;

use component_explorer::desktop_assets::{launch_assets, native_theme};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::{
    desktop::{px, size, DesktopView, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::action::ActionRegistry;

async fn catalog(server: bool) -> (DesktopView, Arc<NativeCore>) {
    catalog_with_context(server, foundation_core::env::host()).await
}

async fn catalog_with_context(
    server: bool,
    ctx: foundation_context::Ctx,
) -> (DesktopView, Arc<NativeCore>) {
    let core = if server {
        component_explorer::server::app(ctx.clone()).expect("Install the Explorer server");
        NativeCore::builder(
            NativePlatform::Desktop,
            foundation_core::env::host(),
            ActionRegistry::new(),
        )
        .build_with_local_service(ctx, component_explorer::registry::<true>().unwrap())
        .expect("Negotiate the desktop server connection")
    } else {
        component_explorer::install(&ctx);
        NativeCore::builder(
            NativePlatform::Desktop,
            ctx,
            component_explorer::registry::<false>().unwrap(),
        )
        .build()
    };
    let origin = if server { "server" } else { "host" };
    let view = DesktopView::from_action(&core, format!("{origin}:component_catalog"))
        .await
        .expect("Open the registered catalog");
    (view, core)
}

async fn explorer(server: bool) -> HeadlessDesktop {
    let (view, core) = catalog(server).await;
    HeadlessDesktop::open_with_launch(
        view,
        Some(core),
        size(px(1320.), px(900.)),
        native_theme().expect("Read the Explorer native styles"),
        &launch_assets(),
        !server,
    )
}

fn type_into(explorer: &mut HeadlessDesktop, name: &str, keys: &str) {
    assert!(explorer.focus_named(name), "Focus {name}");
    for key in keys.chars() {
        if key == ' ' {
            explorer.press_key("space");
        } else {
            explorer.press_key(&key.to_string());
        }
    }
    explorer.press_key("enter");
}

// WHY: An Image preview and its detail share one state.
// WHAT: Filter, fail the preview picture, open its detail, retry, reset and return.
#[valtron_test]
async fn named_image_preview_carries_its_state_through_detail_and_back() {
    for server in [false, true] {
        let mut explorer = explorer(server).await;
        assert!(explorer.enter_named("catalog-components"));
        assert!(explorer.named_bounds("gallery-card-Button").is_some());
        type_into(&mut explorer, "component-search", "image");
        assert!(explorer.named_bounds("gallery-card-Button").is_none());
        assert!(
            explorer.named_bounds("gallery-card-Image").is_some(),
            "Image card, server = {server}"
        );
        let path = explorer
            .resolved_image_path("gallery-image-sample")
            .expect("Resolve the exact registered image key in either mode");
        assert!(path.ends_with("desktop-media/visits.png"));
        assert!(explorer.enter_named("gallery-image-fail"));
        assert!(explorer
            .resolved_image_path("gallery-image-sample")
            .is_none());
        assert_eq!(
            explorer.image_source("gallery-image-sample").as_deref(),
            Some("/explorer-media/unavailable.png")
        );
        let chevron = explorer.named_bounds("Image").expect("Draw Image chevron");
        let point = chevron.center();
        explorer.pointer_press(point);
        explorer.pointer_release(point);
        assert_eq!(
            explorer.image_source("image-sample").as_deref(),
            Some("/explorer-media/unavailable.png")
        );
        assert!(explorer.enter_named("image-retry"));
        assert_eq!(
            explorer.image_source("image-sample").as_deref(),
            Some("/explorer-media/visits.png")
        );
        assert!(explorer.enter_named("image-fail"));
        assert!(explorer.enter_named("image-reset"));
        assert_eq!(
            explorer.image_source("image-sample").as_deref(),
            Some("/explorer-media/visits.png")
        );
        assert!(explorer.enter_named("panel-back"));
        assert_eq!(
            explorer.named_value("component-search").as_deref(),
            Some("image")
        );
        assert_eq!(explorer.focused_name().as_deref(), Some("Image"));
        assert_eq!(
            explorer.image_source("gallery-image-sample").as_deref(),
            Some("/explorer-media/visits.png")
        );
    }
}
