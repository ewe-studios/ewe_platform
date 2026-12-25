//! Verify public Explorer routes through the simulated desktop host.

// Each driver lists the mounted name for every target in its protocol.
macro_rules! target_names {
    ($($target:pat => $name:expr),+ $(,)?) => {
        fn target_name(target: Target) -> &'static str {
            match target {
                $($target => $name,)+
            }
        }
    };
}

#[path = "../acceptance/controls/accordion/mod.rs"]
mod accordion;
#[path = "../acceptance/controls/alert/simulated.rs"]
mod alert;
#[path = "../acceptance/controls/alert_dialog/mod.rs"]
mod alert_dialog;
mod app_menu_bar;
#[path = "../acceptance/controls/attachment/mod.rs"]
mod attachment;
#[path = "../acceptance/controls/avatar/mod.rs"]
mod avatar;
#[path = "../integration/panels/avatar_simulated_desktop.rs"]
mod avatar_integration;
#[path = "../acceptance/controls/badge/mod.rs"]
mod badge;
#[path = "../integration/panels/badge_simulated_desktop.rs"]
mod badge_integration;
#[path = "../acceptance/controls/breadcrumb/mod.rs"]
mod breadcrumb;
#[path = "../integration/panels/breadcrumb_simulated_desktop.rs"]
mod breadcrumb_integration;
#[path = "../acceptance/controls/bubble/mod.rs"]
mod bubble;
mod bucket_b;
#[path = "../acceptance/controls/diff/mod.rs"]
mod diff;
#[path = "../acceptance/controls/native_menu/mod.rs"]
mod native_menu;
#[path = "../acceptance/controls/settings/mod.rs"]
mod settings;
#[path = "../acceptance/controls/table/mod.rs"]
mod table;
#[path = "../integration/panels/bubble_simulated_desktop.rs"]
mod bubble_integration;
#[path = "../acceptance/controls/button/mod.rs"]
mod button;
#[path = "../integration/panels/button_simulated_desktop.rs"]
mod button_integration;
#[path = "../integration/panels/button_variants_simulated_desktop.rs"]
mod button_variants_integration;
#[path = "../acceptance/controls/calendar/mod.rs"]
mod calendar;
#[path = "../integration/panels/calendar_simulated_desktop.rs"]
mod calendar_integration;
#[path = "../acceptance/controls/carousel/mod.rs"]
mod carousel;
#[path = "../acceptance/controls/chart/mod.rs"]
mod chart;
#[path = "../infra/chart_desktop.rs"]
mod chart_desktop;
#[path = "../integration/panels/chart_interactions_simulated_desktop.rs"]
mod chart_integration;
#[path = "../integration/panels/chart_simulated_desktop.rs"]
mod chart_simulated_desktop;
mod checkbox;
mod checkbox_integration;
mod clipboard;
mod collapsible;
#[path = "../integration/panels/collection_viewports_simulated_desktop.rs"]
mod collection_viewports_integration;
#[path = "../acceptance/workflows/collection_viewports/mod.rs"]
mod collection_workflow;
mod color_picker;
mod combobox;
mod command;
#[path = "../acceptance/controls/datatable/mod.rs"]
mod datatable;
#[path = "../integration/panels/datatable_simulated_desktop.rs"]
mod datatable_integration;
#[path = "../acceptance/controls/date_picker/mod.rs"]
mod date_picker;
#[path = "../integration/panels/date_picker_simulated_desktop.rs"]
mod date_picker_integration;
mod description_list;
mod detail_sidebar;
#[path = "../acceptance/controls/dialog/mod.rs"]
mod dialog;
#[path = "../integration/panels/dialog_simulated_desktop.rs"]
mod dialog_integration;
mod dropdown_button;
#[path = "../acceptance/controls/editor/mod.rs"]
mod editor;
#[path = "../acceptance/controls/editor_diff/mod.rs"]
mod editor_diff;
#[path = "../integration/panels/editor_diff_simulated_desktop.rs"]
mod editor_diff_integration;
#[path = "../integration/panels/editor_simulated_desktop.rs"]
mod editor_integration;
#[path = "../acceptance/workflows/gallery_detail/mod.rs"]
mod gallery_detail;
#[path = "../integration/panels/gallery_detail_simulated_desktop.rs"]
mod gallery_detail_integration;
#[path = "../integration/panels/gallery_navigation.rs"]
mod gallery_navigation;
#[path = "../acceptance/controls/grid_layout/mod.rs"]
mod grid_layout;
#[path = "../integration/panels/grid_layout_simulated_desktop.rs"]
mod grid_layout_integration;
#[path = "../acceptance/controls/image/mod.rs"]
mod image;
#[path = "../integration/panels/image_simulated_desktop.rs"]
mod image_integration;
#[path = "../acceptance/controls/input/mod.rs"]
mod input;
#[path = "../integration/panels/input_simulated_desktop.rs"]
mod input_integration;
mod menu;
#[path = "../acceptance/controls/message/mod.rs"]
mod message;
#[path = "../integration/panels/message_samples_simulated_desktop.rs"]
mod message_samples_integration;
#[path = "../acceptance/controls/message_scroller/mod.rs"]
mod message_scroller;
#[path = "../acceptance/controls/number_input/mod.rs"]
mod number_input;
#[path = "../integration/panels/number_input_simulated_desktop.rs"]
mod number_input_integration;
#[path = "../integration/panels/owned_outcomes_simulated_desktop.rs"]
mod owned_outcomes_integration;
#[path = "../acceptance/workflows/owned_outcomes/mod.rs"]
mod owned_workflows;
#[path = "../integration/panels/pagination_simulated_desktop.rs"]
mod pagination_integration;
#[path = "../acceptance/controls/pagination/navigation/mod.rs"]
mod pagination_navigation;
#[path = "../acceptance/controls/popover/mod.rs"]
mod popover;
#[path = "../integration/panels/popover_simulated_desktop.rs"]
mod popover_integration;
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
#[path = "../integration/panels/sample_routes_simulated_desktop.rs"]
mod sample_routes_integration;
#[path = "../acceptance/workflows/sample_routes/mod.rs"]
mod sample_workflows;
#[path = "../integration/panels/settings_forms_simulated_desktop.rs"]
mod settings_forms_integration;
#[path = "../acceptance/workflows/settings_forms/mod.rs"]
mod settings_workflows;
#[path = "../acceptance/controls/sidebar/mod.rs"]
mod sidebar;
#[path = "../integration/panels/sidebar_simulated_desktop.rs"]
mod sidebar_integration;
#[path = "../infra/simulated_alert_dialog.rs"]
mod simulated_alert_dialog;
#[path = "../infra/simulated_badge.rs"]
mod simulated_badge;
#[path = "../infra/simulated_breadcrumb.rs"]
mod simulated_breadcrumb;
#[path = "../infra/simulated_bubble.rs"]
mod simulated_bubble;
#[path = "../infra/simulated_button.rs"]
mod simulated_button;
#[path = "../infra/simulated_button_variants.rs"]
mod simulated_button_variants;
#[path = "../infra/simulated_calendar.rs"]
mod simulated_calendar;
#[path = "../infra/simulated_chart.rs"]
mod simulated_chart;
#[path = "../infra/simulated_collection_viewports.rs"]
mod simulated_collection_viewports;
#[path = "../infra/simulated_datatable.rs"]
mod simulated_datatable;
#[path = "../infra/simulated_date_picker.rs"]
mod simulated_date_picker;
#[path = "../infra/simulated_dialog.rs"]
mod simulated_dialog;
#[path = "../infra/simulated_editor_diff.rs"]
mod simulated_editor_diff;
#[path = "../infra/simulated_gallery_detail.rs"]
mod simulated_gallery_detail;
#[path = "../infra/simulated_grid_layout.rs"]
mod simulated_grid_layout;
#[path = "../infra/simulated_image.rs"]
mod simulated_image;
#[path = "../infra/simulated_input.rs"]
mod simulated_input;
#[path = "../infra/simulated_message_samples.rs"]
mod simulated_message_samples;
#[path = "../infra/simulated_number_input.rs"]
mod simulated_number_input;
#[path = "../infra/simulated_owned_outcomes.rs"]
mod simulated_owned_outcomes;
#[path = "../infra/simulated_pagination.rs"]
mod simulated_pagination;
#[path = "../infra/simulated_popover.rs"]
mod simulated_popover;
#[path = "../infra/simulated_progress.rs"]
mod simulated_progress;
#[path = "../infra/simulated_radio.rs"]
mod simulated_radio;
#[path = "../infra/simulated_rating.rs"]
mod simulated_rating;
#[path = "../infra/simulated_sample_routes.rs"]
mod simulated_sample_routes;
#[path = "../infra/simulated_settings_forms.rs"]
mod simulated_settings_forms;
#[path = "../infra/simulated_sidebar.rs"]
mod simulated_sidebar;
#[path = "../infra/simulated_slider.rs"]
mod simulated_slider;
#[path = "../infra/simulated_stepper.rs"]
mod simulated_stepper;
#[path = "../infra/simulated_tabs.rs"]
mod simulated_tabs;
#[path = "../infra/simulated_toggle.rs"]
mod simulated_toggle;
#[path = "../infra/simulated_tree.rs"]
mod simulated_tree;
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
#[path = "../acceptance/controls/toolbar/mod.rs"]
mod toolbar;
#[path = "../acceptance/controls/tree/mod.rs"]
mod tree;
#[path = "../integration/panels/tree_simulated_desktop.rs"]
mod tree_integration;
mod wave_a1;
mod wave_a2;
mod wave_b1;
mod wave_b2;

use std::sync::Arc;

use component_explorer::desktop_assets::{launch_assets, native_theme};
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
