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
