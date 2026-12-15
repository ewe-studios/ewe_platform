//! Check Slider geometry and the raw desktop accessibility tree.

use crate::simulated_slider::{activate, catalog, choose, press_key};
use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

async fn open_detail(server: bool) -> HeadlessDesktop {
    let mut app = catalog(server).await;
    assert!(activate(&mut app, "Slider"), "Open Slider detail");
    assert_eq!(app.surface_error(), None, "Open Slider detail");
    app
}

async fn color_tracks_fit_inside_the_panel(server: bool) {
    let mut app = open_detail(server).await;
    for width in [640., 1320.] {
        app.resize(size(px(width), px(760.)));
        app.redraw();
        let panel = app
            .named_bounds("panel-content")
            .expect("Draw the Slider panel");
        for name in [
            "slider-hue",
            "slider-saturation",
            "slider-lightness",
            "slider-alpha",
        ] {
            let track = app
                .named_bounds(name)
                .unwrap_or_else(|| panic!("Draw {name}"));
            assert!(
                track.size.height > track.size.width,
                "Draw {name} vertically at {width}"
            );
            assert!(
                track.left() >= panel.left(),
                "Keep {name} inside the left edge at {width}"
            );
            assert!(
                track.right() <= panel.right(),
                "Keep {name} inside the right edge at {width}"
            );
        }
    }
}

async fn reset_exposes_each_slider_role_and_label(server: bool) {
    let mut app = open_detail(server).await;
    assert!(
        press_key(&mut app, "slider-volume", "right"),
        "Focus volume"
    );
    assert_eq!(app.surface_error(), None, "Change volume");
    assert!(activate(&mut app, "slider-options"), "Open Options");
    assert!(
        activate(&mut app, "slider-disabled"),
        "Disable the channels"
    );
    for name in [
        "slider-volume",
        "slider-price-lower",
        "slider-price-upper",
        "slider-capacity",
        "slider-duration",
        "slider-temperature",
        "slider-hue",
        "slider-saturation",
        "slider-lightness",
        "slider-alpha",
        "slider-logarithmic",
        "slider-level",
    ] {
        assert!(!app.focus_named(name), "Reject focus on locked {name}");
    }
    choose(&mut app, "slider-volume", 0.1, 0.5);
    assert_eq!(app.surface_error(), None, "Try the locked volume track");
    assert_eq!(
        app.named_text("slider-volume-value").as_deref(),
        Some("90"),
        "Keep the locked volume"
    );
    assert!(activate(&mut app, "slider-reset"), "Activate Reset");

    let tree: serde_json::Value = serde_json::from_str(
        &app.current_accessibility_tree()
            .expect("Read the Slider accessibility tree"),
    )
    .expect("Decode the Slider accessibility tree");
    let nodes = tree["nodes"]
        .as_object()
        .expect("Read the desktop tree nodes");
    for label in [
        "Output volume",
        "Minimum price",
        "Maximum price",
        "Storage remaining",
        "Duration (months)",
        "Color temperature",
        "Hue",
        "Saturation",
        "Lightness",
        "Alpha",
        "Speed",
        "Level",
    ] {
        assert!(
            nodes
                .values()
                .any(|node| node["aria"]["role"] == "Slider" && node["aria"]["label"] == label),
            "Expose the Slider role with label {label}"
        );
    }
}

mod desktop_local {
    use super::*;

    // A narrow or wide panel must keep each vertical color control inside its edges.
    #[valtron_test]
    fn color_tracks_fit_inside_the_panel() {
        block_on_future_scoped(super::color_tracks_fit_inside_the_panel(false));
    }

    // Reset must leave each slider identifiable to assistive technology.
    #[valtron_test]
    fn reset_exposes_each_slider_role_and_label() {
        block_on_future_scoped(super::reset_exposes_each_slider_role_and_label(false));
    }
}

mod desktop_in_process_server {
    use super::*;

    // A narrow or wide panel must keep each vertical color control inside its edges.
    #[valtron_test]
    fn color_tracks_fit_inside_the_panel() {
        block_on_future_scoped(super::color_tracks_fit_inside_the_panel(true));
    }

    // Reset must leave each slider identifiable to assistive technology.
    #[valtron_test]
    fn reset_exposes_each_slider_role_and_label() {
        block_on_future_scoped(super::reset_exposes_each_slider_role_and_label(true));
    }
}
