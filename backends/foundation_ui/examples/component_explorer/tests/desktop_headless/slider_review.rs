//! Check slider mappings, keyboard movement and committed values in both modes.

use super::{explorer, type_into};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

async fn detail(server: bool) -> HeadlessDesktop {
    let mut host = explorer(server).await;
    assert!(host.enter_named("catalog-components"));
    assert!(host.enter_named("Slider"));
    host.redraw();
    assert_eq!(host.surface_error(), None);
    host
}

fn text(host: &mut HeadlessDesktop, name: &str, expected: &str) {
    assert_eq!(host.named_text(name).as_deref(), Some(expected), "{name}");
}

fn key(host: &mut HeadlessDesktop, name: &str, stroke: &str) {
    assert!(host.focus_named(name), "Focus {name}");
    host.press_key(stroke);
    host.redraw();
    assert_eq!(host.surface_error(), None, "{name}");
}

fn choose(host: &mut HeadlessDesktop, name: &str, x: f32, y: f32) {
    let viewport = host.named_bounds("panel-detail-scroll").unwrap();
    let item = host
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Find {name}"));
    if item.top() < viewport.top() || item.bottom() > viewport.bottom() {
        host.scroll_event(ScrollEvent {
            position: viewport.center(),
            delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - item.center().y)),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        host.redraw();
    }
    let bounds = host.named_bounds(name).unwrap();
    let pos = point(
        bounds.left() + bounds.size.width * x,
        bounds.top() + bounds.size.height * y,
    );
    assert!(viewport.contains(&pos), "Reach {name}");
    host.pointer_press(pos);
    host.pointer_release(pos);
    host.redraw();
    assert_eq!(host.surface_error(), None, "{name}");
}

#[valtron_test]
async fn default_and_range_respect_steps_and_coincident_endpoints() {
    for server in [false, true] {
        let mut host = detail(server).await;
        text(&mut host, "slider-volume-value", "75");
        for (stroke, value) in [
            ("right", "90"),
            ("home", "-255"),
            ("left", "-255"),
            ("end", "255"),
        ] {
            key(&mut host, "slider-volume", stroke);
            text(&mut host, "slider-volume-value", value);
        }
        choose(&mut host, "slider-volume", 0.5, 0.5);
        text(&mut host, "slider-volume-value", "0");
        text(&mut host, "slider-price-value", "$12 – $45");
        for (end, stroke, value) in [
            ("lower", "end", "$45 – $45"),
            ("upper", "left", "$45 – $45"),
            ("upper", "end", "$45 – $100"),
            ("lower", "right", "$46 – $100"),
        ] {
            key(&mut host, &format!("slider-price-{end}"), stroke);
            text(&mut host, "slider-price-value", value);
        }
    }
}

#[valtron_test]
async fn reversed_capacity_duration_and_temperature_keep_separate_values() {
    for server in [false, true] {
        let mut host = detail(server).await;
        text(&mut host, "slider-capacity-value", "5 GB");
        key(&mut host, "slider-capacity", "right");
        text(&mut host, "slider-capacity-value", "6 GB");
        choose(&mut host, "slider-capacity", 0.2, 0.5);
        text(&mut host, "slider-capacity-value", "2 GB");
        for month in (0..=12).step_by(2) {
            text(
                &mut host,
                &format!("slider-month-{month}"),
                &month.to_string(),
            );
        }
        text(&mut host, "slider-duration-value", "5");
        key(&mut host, "slider-duration", "end");
        text(&mut host, "slider-duration-value", "12");
        text(&mut host, "slider-temperature-value", "3600 K");
        for (stroke, value) in [("up", "3700 K"), ("home", "2000 K"), ("end", "6500 K")] {
            key(&mut host, "slider-temperature", stroke);
            text(&mut host, "slider-temperature-value", value);
        }
        text(&mut host, "slider-duration-value", "12");
    }
}

#[valtron_test]
async fn speed_and_output_map_track_positions_and_boundaries() {
    for server in [false, true] {
        let mut host = detail(server).await;
        text(&mut host, "slider-speed-value", "1.00×");
        key(&mut host, "slider-logarithmic", "right");
        text(&mut host, "slider-speed-value", "1.05×");
        for (x, value) in [(0.25, "0.50×"), (0.5, "1.00×"), (0.75, "2.00×")] {
            choose(&mut host, "slider-logarithmic", x, 0.5);
            text(&mut host, "slider-speed-value", value);
        }
        for (stroke, value) in [("home", "0.25×"), ("end", "4.00×")] {
            key(&mut host, "slider-logarithmic", stroke);
            text(&mut host, "slider-speed-value", value);
        }
        text(&mut host, "slider-level-value", "0.0 dB");
        for (x, value) in [(0.4, "-15.0 dB"), (0.8, "0.0 dB"), (0.9, "3.0 dB")] {
            choose(&mut host, "slider-level", x, 0.5);
            text(&mut host, "slider-level-value", value);
        }
        key(&mut host, "slider-level", "home");
        text(&mut host, "slider-level-value", "-∞ dB");
        key(&mut host, "slider-level", "end");
        text(&mut host, "slider-level-value", "6.0 dB");
    }
}

#[valtron_test]
async fn color_channels_are_vertical_and_copy_the_latest_color() {
    for server in [false, true] {
        let mut host = detail(server).await;
        for width in [640., 1320.] {
            host.resize(size(px(width), px(760.)));
            host.redraw();
            let panel = host.named_bounds("panel-content").unwrap();
            for name in [
                "slider-hue",
                "slider-saturation",
                "slider-lightness",
                "slider-alpha",
            ] {
                let b = host
                    .named_bounds(name)
                    .unwrap_or_else(|| panic!("Find {name}"));
                assert!(
                    b.size.height > b.size.width
                        && b.left() >= panel.left()
                        && b.right() <= panel.right()
                );
            }
        }
        text(&mut host, "slider-hue-value", "137");
        choose(&mut host, "slider-hue", 0.5, 0.75);
        text(&mut host, "slider-hue-value", "90");
        key(&mut host, "slider-alpha", "end");
        key(&mut host, "slider-lightness", "end");
        text(&mut host, "slider-hex", "#FFFFFF");
        assert!(host.enter_named("slider-copy"));
        host.redraw();
        assert_eq!(host.clipboard_text().as_deref(), Some("#FFFFFF"));
        text(&mut host, "slider-copied", "Color copied to clipboard.");
    }
}

#[valtron_test]
async fn options_lock_all_channels_without_changing_their_values() {
    for server in [false, true] {
        let mut host = detail(server).await;
        key(&mut host, "slider-volume", "right");
        for name in ["slider-options", "slider-disabled"] {
            assert!(host.enter_named(name), "{name}");
            host.redraw();
        }
        for name in [
            "volume",
            "price-lower",
            "price-upper",
            "capacity",
            "duration",
            "temperature",
            "hue",
            "saturation",
            "lightness",
            "alpha",
            "logarithmic",
            "level",
        ] {
            let id = format!("slider-{name}");
            assert!(!host.focus_named(&id), "Locked {id}");
        }
        choose(&mut host, "slider-volume", 0.1, 0.5);
        text(&mut host, "slider-volume-value", "90");
        assert!(host.enter_named("slider-reset"));
        host.redraw();
        text(&mut host, "slider-volume-value", "75");
        let tree: serde_json::Value =
            serde_json::from_str(&host.current_accessibility_tree().unwrap()).unwrap();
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
                tree["nodes"]
                    .as_object()
                    .unwrap()
                    .values()
                    .any(|n| n["aria"]["role"] == "Slider" && n["aria"]["label"] == label),
                "{label}"
            );
        }
    }
}

#[valtron_test]
async fn speed_preview_and_detail_share_the_same_value() {
    for server in [false, true] {
        let mut host = explorer(server).await;
        assert!(host.enter_named("catalog-components"));
        type_into(&mut host, "component-search", "slider");
        key(&mut host, "gallery-slider-logarithmic", "right");
        assert!(host.enter_named("Slider"));
        text(&mut host, "slider-speed-value", "1.05×");
        key(&mut host, "slider-logarithmic", "right");
        assert!(host.enter_named("panel-back"));
        host.redraw();
        text(&mut host, "gallery-slider-speed-value", "1.10×");
        assert_eq!(host.focused_name().as_deref(), Some("Slider"));
    }
}
