#![cfg(feature = "inspection")]

use foundation_inspect::window::{Bounds, CoordinateSpace};
use foundation_mobile::inspection::{
    classify_border_color, classify_color, sample_left_border, sample_png_pixel, Device,
    MobileActionKind, MobileActionResult, MobileControlTree,
};
use image::{ImageFormat, Rgb, RgbImage};
use std::io::Cursor;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Border {
    Error,
    Neutral,
}

#[test]
fn samples_a_pixel_from_a_png_capture() {
    let mut image = RgbImage::new(4, 4);
    image.put_pixel(1, 2, Rgb([10, 20, 30]));
    let mut bytes = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .expect("encode the test capture");
    assert_eq!(
        sample_png_pixel(&bytes, 1, 2).expect("sample the pixel"),
        [10, 20, 30]
    );
    assert_eq!(
        sample_left_border(&bytes, [0, 0, 4, 4], 1).unwrap(),
        [10, 20, 30]
    );
    for (bounds, inset) in [
        ([0, 0, 4, 4], 4),
        ([-5, 0, 4, 4], 0),
        ([0, 2, 4, 2], 0),
        ([0, 0, 4, 4], u32::MAX),
    ] {
        assert!(sample_left_border(&bytes, bounds, inset).is_err());
    }
    assert!(sample_png_pixel(&bytes, 4, 2).is_err());
}

#[test]
fn classifies_colors_with_the_supplied_tolerance() {
    let expected = [
        (Border::Error, [186, 26, 26]),
        (Border::Neutral, [119, 105, 133]),
    ];
    assert_eq!(
        classify_color([190, 20, 30], &expected, 32),
        Some(Border::Error)
    );
    assert_eq!(
        classify_color([130, 100, 130], &expected, 32),
        Some(Border::Neutral)
    );
    assert_eq!(classify_color([0, 0, 0], &expected, 32), None);
}

#[test]
fn default_border_tolerance_includes_32_levels_in_each_channel() {
    let choices = [(Border::Neutral, [128, 128, 128])];
    for sample in u8::MIN..=u8::MAX {
        let expected = (sample.abs_diff(128) <= 32).then_some(Border::Neutral);
        for pixel in [[sample, 128, 128], [128, sample, 128], [128, 128, sample]] {
            assert_eq!(classify_border_color(pixel, &choices), expected);
        }
    }
}

#[test]
fn parses_and_round_trips_ios_mobile_control_tree_report() {
    let raw = r#"{
        "device": "ios",
        "window": "ios-scene-main",
        "scale_factor": 3.0,
        "nodes": [
            {
                "id": "root",
                "author_id": "settings-root",
                "accessible_label": "Settings",
                "role": "XCUIElementTypeWindow",
                "enabled": true,
                "bounds": { "x": 0.0, "y": 0.0, "width": 390.0, "height": 844.0 }
            },
            {
                "id": "save-btn",
                "parent_id": "root",
                "author_id": "save-button",
                "accessible_label": "Save",
                "role": "XCUIElementTypeButton",
                "enabled": true,
                "selected": false,
                "focused": true,
                "bounds": { "x": 16.0, "y": 120.0, "width": 120.0, "height": 44.0 },
                "supported_actions": ["click", "activate"]
            }
        ],
        "focus_order": ["save-btn"]
    }"#;

    let tree = MobileControlTree::from_json_str(raw).expect("parse iOS control tree");
    assert_eq!(tree.device, Device::Ios);
    assert_eq!(tree.coordinate_space(), CoordinateSpace::WindowPoints);
    assert_eq!(tree.window, "ios-scene-main");
    assert!((tree.scale_factor - 3.0).abs() < f64::EPSILON);
    assert_eq!(tree.nodes.len(), 2);
    assert_eq!(tree.nodes[1].parent_id.as_deref(), Some("root"));
    assert_eq!(tree.nodes[1].author_id.as_deref(), Some("save-button"));
    assert_eq!(
        tree.nodes[1].supported_actions,
        vec![MobileActionKind::Click, MobileActionKind::Activate]
    );
    assert_eq!(
        tree.nodes[1].bounds,
        Some(Bounds {
            x: 16.0,
            y: 120.0,
            width: 120.0,
            height: 44.0,
        })
    );

    let encoded = tree.to_json_string().expect("encode iOS control tree");
    let reparsed = MobileControlTree::from_json_str(&encoded).expect("reparse iOS control tree");
    assert_eq!(reparsed, tree);

    let report = tree.to_window_report();
    assert_eq!(report.window, "ios-scene-main");
    assert_eq!(report.elements["save-button"].text, "Save");
}

#[test]
fn parses_android_control_tree_with_test_tag_and_action_result() {
    let raw = r#"{
        "device": "android",
        "window": "MainActivity",
        "scale_factor": 2.75,
        "nodes": [
            {
                "id": "root",
                "test_tag": "main-root",
                "accessible_label": "Home",
                "role": "android.view.Window",
                "enabled": true
            },
            {
                "id": "sync-toggle",
                "parent_id": "root",
                "test_tag": "sync-switch",
                "accessible_label": "Sync",
                "role": "android.widget.Switch",
                "enabled": true,
                "checked": true,
                "expanded": false,
                "bounds": { "x": 40.0, "y": 240.0, "width": 160.0, "height": 96.0 },
                "supported_actions": ["click", "toggle"]
            }
        ],
        "focus_order": ["sync-toggle"]
    }"#;

    let tree = MobileControlTree::from_json_str(raw).expect("parse Android control tree");
    assert_eq!(tree.device, Device::Android);
    assert_eq!(tree.coordinate_space(), CoordinateSpace::WindowPixels);
    assert_eq!(tree.nodes[1].author_id.as_deref(), Some("sync-switch"));
    assert_eq!(tree.nodes[1].checked, Some(true));
    assert_eq!(tree.nodes[1].expanded, Some(false));

    let action_json = r#"{
        "action": "toggle",
        "target_id": "sync-switch",
        "delivered_event_count": 1,
        "observed_change": "checked=false",
        "foreground_preserved": true
    }"#;
    let result = MobileActionResult::from_json_str(action_json).expect("parse action result");
    assert_eq!(result.action, MobileActionKind::Toggle);
    assert_eq!(result.target_id, "sync-switch");
    assert_eq!(result.delivered_event_count, 1);
    assert!(result.foreground_preserved);

    let reencoded = result.to_json_string().expect("serialize action result");
    assert_eq!(
        MobileActionResult::from_json_str(&reencoded).expect("reparse action result"),
        result
    );
}

#[test]
fn redacts_sensitive_fields_during_parse_and_serialization() {
    let raw = r#"{
        "device": "ios",
        "window": "LoginWindow",
        "nodes": [
            {
                "id": "pin-field",
                "author_id": "pin-input",
                "accessible_label": "PIN",
                "role": "XCUIElementTypeSecureTextField",
                "value": "987654",
                "enabled": true
            },
            {
                "id": "token-field",
                "author_id": "api-token",
                "accessible_label": "API Token",
                "role": "text-input",
                "sensitive": true,
                "value": "super-secret-token",
                "enabled": true
            }
        ]
    }"#;

    let tree = MobileControlTree::from_json_str(raw).expect("parse sensitive control tree");
    for node in &tree.nodes {
        assert!(node.sensitive);
        assert!(node.redacted_value);
        assert_eq!(node.value, None);
    }

    let serialized = tree.to_json_string().expect("serialize redacted tree");
    assert!(!serialized.contains("987654"));
    assert!(!serialized.contains("super-secret-token"));
}

#[test]
fn rejects_malformed_mobile_control_tree_reports() {
    let malformed_cases = [
        // Missing window identity.
        r#"{ "device": "ios", "window": "   ", "nodes": [] }"#,
        // Unknown platform.
        r#"{ "device": "desktop", "window": "main", "nodes": [] }"#,
        // Non-positive scale factor.
        r#"{ "device": "android", "window": "main", "scale_factor": 0.0, "nodes": [] }"#,
        // Duplicate node IDs.
        r#"{
            "device": "ios",
            "window": "main",
            "nodes": [
                { "id": "dup", "role": "button" },
                { "id": "dup", "role": "text" }
            ]
        }"#,
        // Self-parent node.
        r#"{
            "device": "ios",
            "window": "main",
            "nodes": [
                { "id": "n1", "parent_id": "n1", "role": "button" }
            ]
        }"#,
        // Missing parent reference.
        r#"{
            "device": "android",
            "window": "main",
            "nodes": [
                { "id": "child", "parent_id": "ghost", "role": "button" }
            ]
        }"#,
        // Parent cycle.
        r#"{
            "device": "android",
            "window": "main",
            "nodes": [
                { "id": "a", "parent_id": "b", "role": "group" },
                { "id": "b", "parent_id": "a", "role": "group" }
            ]
        }"#,
        // Negative bounds dimensions.
        r#"{
            "device": "ios",
            "window": "main",
            "nodes": [
                {
                    "id": "bad-box",
                    "role": "button",
                    "bounds": { "x": 0.0, "y": 0.0, "width": -10.0, "height": 20.0 }
                }
            ]
        }"#,
        // Unknown action kind.
        r#"{
            "device": "ios",
            "window": "main",
            "nodes": [
                { "id": "n1", "role": "button", "supported_actions": ["teleport"] }
            ]
        }"#,
        // Focus order referencing unknown control.
        r#"{
            "device": "android",
            "window": "main",
            "nodes": [
                { "id": "n1", "role": "button" }
            ],
            "focus_order": ["missing"]
        }"#,
    ];

    for (index, payload) in malformed_cases.iter().enumerate() {
        assert!(
            MobileControlTree::from_json_str(payload).is_err(),
            "malformed case {index} should be rejected"
        );
    }
}
