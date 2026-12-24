//! Executable 4-layer specification-by-example suite for Story 12 mobile capture and streaming.
//!
//! Runs all synchronized in-process capture, lossless PNG invariant, bounded live streaming,
//! opt-in external adapter, and accessibility audit scenarios against the Rust driver.

#![cfg(feature = "inspection")]

mod drivers;
mod dsl;
mod protocol;
mod scenarios;

use crate::drivers::RustMobileCaptureDriver;

#[test]
fn story12_synchronized_in_process_capture_on_ios_and_android_redacts_passwords() {
    let mut driver = RustMobileCaptureDriver::default();
    scenarios::synchronized_in_process_capture_on_ios_and_android_redacts_passwords(&mut driver);
}

#[test]
fn story12_visual_assertion_accepts_lossless_png_and_rejects_lossy_frames() {
    let mut driver = RustMobileCaptureDriver::default();
    scenarios::visual_assertion_accepts_lossless_png_and_rejects_lossy_frames(&mut driver);
}

#[test]
fn story12_live_stream_ring_enforces_frame_count_and_byte_limits_with_drop_counting() {
    let mut driver = RustMobileCaptureDriver::default();
    scenarios::live_stream_ring_enforces_frame_count_and_byte_limits_with_drop_counting(
        &mut driver,
    );
}

#[test]
fn story12_opt_in_external_adapters_enforce_capabilities_and_lossless_boundary() {
    let mut driver = RustMobileCaptureDriver::default();
    scenarios::opt_in_external_adapters_enforce_capabilities_and_lossless_boundary(&mut driver);
}

#[test]
fn story12_optional_accessibility_audit_diagnostics_attach_without_breaking_control_tree() {
    let mut driver = RustMobileCaptureDriver::default();
    scenarios::optional_accessibility_audit_diagnostics_attach_without_breaking_control_tree(
        &mut driver,
    );
}

#[test]
fn story12_in_process_actions_dispatch_on_ios_and_android_with_redacted_receipts() {
    let mut driver = RustMobileCaptureDriver::default();
    scenarios::in_process_actions_dispatch_on_ios_and_android_with_redacted_receipts(&mut driver);
}

#[test]
fn story12_before_action_after_capture_updates_control_tree_and_keeps_password_redacted() {
    let mut driver = RustMobileCaptureDriver::default();
    scenarios::before_action_after_capture_updates_control_tree_and_keeps_password_redacted(
        &mut driver,
    );
}

#[test]
fn story12_action_request_and_receipt_json_round_trip_matches_wire_keys() {
    let mut driver = RustMobileCaptureDriver::default();
    scenarios::action_request_and_receipt_json_round_trip_matches_wire_keys(&mut driver);
}

#[test]
fn story12_empty_and_missing_action_targets_return_typed_capture_errors() {
    let mut driver = RustMobileCaptureDriver::default();
    scenarios::empty_and_missing_action_targets_return_typed_capture_errors(&mut driver);
}

#[test]
fn story12_json_bridge_executes_all_seven_in_process_capabilities_end_to_end() {
    let mut driver = RustMobileCaptureDriver::default();
    scenarios::json_bridge_executes_all_seven_in_process_capabilities_end_to_end(&mut driver);
}

#[test]
fn story12_json_bridge_capture_lossless_png_rejects_invalid_and_oversized_png() {
    let mut driver = RustMobileCaptureDriver::default();
    scenarios::json_bridge_capture_lossless_png_rejects_invalid_and_oversized_png(&mut driver);
}

#[test]
fn story12_in_process_command_json_round_trip_matches_wire_schema() {
    let mut driver = RustMobileCaptureDriver::default();
    scenarios::in_process_command_json_round_trip_matches_wire_schema(&mut driver);
}
