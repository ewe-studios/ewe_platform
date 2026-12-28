//! Unit tests for `AndroidVisualDriver` and `IosVisualDriver`.

use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use foundation_ui_native::inspect::visual::{AndroidVisualDriver, IosVisualDriver};

#[test]
fn android_visual_driver_defaults_and_builder_overrides() {
    let default_driver = AndroidVisualDriver::default();
    assert_eq!(default_driver.serial, None);
    assert_eq!(default_driver.adb_bin, PathBuf::from("adb"));
    assert_eq!(default_driver.timeout, Duration::from_secs(15));
    assert_eq!(default_driver.devices_args(), vec!["devices"]);
    assert_eq!(
        default_driver.screencap_args(),
        vec!["exec-out", "screencap", "-p"]
    );
    assert_eq!(
        default_driver.tap_args(120, 340),
        vec!["shell", "input", "tap", "120", "340"]
    );

    let custom = AndroidVisualDriver::default()
        .with_serial("emulator-5554")
        .with_adb_bin("/opt/android-sdk/platform-tools/adb")
        .with_timeout(Duration::from_secs(30));
    assert_eq!(custom.serial.as_deref(), Some("emulator-5554"));
    assert_eq!(
        custom.adb_bin,
        PathBuf::from("/opt/android-sdk/platform-tools/adb")
    );
    assert_eq!(custom.timeout, Duration::from_secs(30));
    assert_eq!(
        custom.screencap_args(),
        vec!["-s", "emulator-5554", "exec-out", "screencap", "-p"]
    );
    assert_eq!(
        custom.tap_args(48, 96),
        vec!["-s", "emulator-5554", "shell", "input", "tap", "48", "96"]
    );
}

#[test]
fn ios_visual_driver_defaults_and_builder_overrides() {
    let default_driver = IosVisualDriver::default();
    assert_eq!(default_driver.udid, "booted");
    assert_eq!(default_driver.developer_dir, None);
    assert_eq!(default_driver.timeout, Duration::from_secs(15));
    assert_eq!(
        default_driver.list_booted_args(),
        vec!["simctl", "list", "devices", "booted"]
    );
    assert_eq!(
        default_driver.screenshot_args(Path::new("/tmp/ios-frame.png")),
        vec![
            "simctl",
            "io",
            "booted",
            "screenshot",
            "--type=png",
            "/tmp/ios-frame.png"
        ]
    );

    let custom = IosVisualDriver::default()
        .with_udid("12345678-ABCD-1234-ABCD-1234567890AB")
        .with_developer_dir("/Applications/Xcode.app/Contents/Developer")
        .with_timeout(Duration::from_secs(25));
    assert_eq!(custom.udid, "12345678-ABCD-1234-ABCD-1234567890AB");
    assert_eq!(
        custom.developer_dir,
        Some(PathBuf::from("/Applications/Xcode.app/Contents/Developer"))
    );
    assert_eq!(custom.timeout, Duration::from_secs(25));
    assert_eq!(
        custom.screenshot_args(Path::new("/tmp/custom.png")),
        vec![
            "simctl",
            "io",
            "12345678-ABCD-1234-ABCD-1234567890AB",
            "screenshot",
            "--type=png",
            "/tmp/custom.png"
        ]
    );
}
