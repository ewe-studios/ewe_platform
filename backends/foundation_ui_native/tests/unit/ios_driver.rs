//! Unit tests for `IosDriverConfig` and `IosCommand` wire encoding.

use std::{path::PathBuf, time::Duration};

use foundation_ui_native::{
    infrastructure::testing::ios::{IosCommand, IosCommandResponse, IosDriverConfig},
    inspect::visual::VisualRenderMode,
};

#[test]
fn ios_driver_config_defaults_and_builders() {
    let defaults = IosDriverConfig::default();
    assert_eq!(defaults.udid, "booted");
    assert_eq!(defaults.developer_dir, None);
    assert_eq!(defaults.render_mode, VisualRenderMode::ServerRendered);
    assert_eq!(defaults.index_path, "/catalog/frame");
    assert_eq!(defaults.poll_interval, Duration::from_millis(100));
    assert_eq!(defaults.command_timeout, Duration::from_secs(15));
    assert_eq!(defaults.settle_timeout, Duration::from_secs(10));
    assert_eq!(defaults.settle_delay, Duration::from_millis(250));
    assert_eq!(defaults.launch_timeout, Duration::from_secs(30));
    assert_eq!(defaults.max_scroll_attempts, 6);
    assert_eq!(defaults.max_response_bytes, 1024 * 1024);
    assert_eq!(defaults.xcode_destination(), "platform=iOS Simulator");

    let custom = IosDriverConfig::default()
        .with_udid("3EB9B00E-CB1F-43CE-9112-87F089994590")
        .with_developer_dir("/Applications/Xcode.app/Contents/Developer")
        .with_render_mode(VisualRenderMode::OnDevice)
        .with_local_bundle_id("io.ewe.examples.componentexplorer.local")
        .with_poll_interval(Duration::from_millis(50))
        .with_command_timeout(Duration::from_secs(20))
        .with_settle_timeout(Duration::from_secs(12))
        .with_settle_delay(Duration::from_millis(150))
        .with_launch_timeout(Duration::from_secs(45))
        .with_max_scroll_attempts(8)
        .with_max_response_bytes(2 * 1024 * 1024)
        .with_derived_data_dir("/tmp/derived")
        .with_result_bundle_dir("/tmp/results")
        .with_screenshot_dir("/tmp/shots");

    assert_eq!(
        custom.xcode_destination(),
        "platform=iOS Simulator,id=3EB9B00E-CB1F-43CE-9112-87F089994590"
    );
    assert_eq!(custom.render_mode, VisualRenderMode::OnDevice);
    assert_eq!(
        custom.local_bundle_id.as_deref(),
        Some("io.ewe.examples.componentexplorer.local")
    );
    assert_eq!(custom.derived_data_dir, Some(PathBuf::from("/tmp/derived")));
    assert_eq!(custom.max_scroll_attempts, 8);
    assert_eq!(custom.max_response_bytes, 2 * 1024 * 1024);
}

#[test]
fn ios_command_encodes_wire_format_and_parses_response() {
    assert_eq!(IosCommand::Launch.encode(), "launch");
    assert_eq!(IosCommand::GoBack.encode(), "back");
    assert_eq!(
        IosCommand::OpenPanel {
            title: "Combobox".to_owned(),
        }
        .encode(),
        "open:Q29tYm9ib3g="
    );
    assert_eq!(
        IosCommand::Tap {
            id: "combobox-default-trigger".to_owned(),
        }
        .encode(),
        "tap:Y29tYm9ib3gtZGVmYXVsdC10cmlnZ2Vy"
    );
    assert_eq!(
        IosCommand::TypeText {
            id: "combobox-default-query".to_owned(),
            text: "sVeLtE".to_owned(),
        }
        .encode(),
        "type:Y29tYm9ib3gtZGVmYXVsdC1xdWVyeQ==:c1ZlTHRF"
    );
    assert_eq!(
        IosCommand::WaitSettled { delay_ms: 250 }.encode(),
        "settle:250"
    );

    let json = r#"{
        "ok": true,
        "error": null,
        "elements": [{
            "id": "combobox-default-label",
            "exists": true,
            "label": "SvelteKit",
            "value": null,
            "selected": false,
            "enabled": true,
            "hittable": true,
            "frame": { "x": 16.0, "y": 120.0, "width": 200.0, "height": 44.0 }
        }],
        "screenshotPath": null
    }"#;
    let parsed: IosCommandResponse = serde_json::from_str(json).expect("parse IosCommandResponse");
    assert!(parsed.ok);
    assert_eq!(parsed.elements.len(), 1);
    assert_eq!(parsed.elements[0].id, "combobox-default-label");
    assert_eq!(parsed.elements[0].label, "SvelteKit");
    assert!(parsed.elements[0].exists);
    assert!(parsed.elements[0].enabled);
}
