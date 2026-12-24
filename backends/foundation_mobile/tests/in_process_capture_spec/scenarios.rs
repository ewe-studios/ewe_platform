//! Executable specification-by-example scenarios for Story 12 mobile capture and streaming.
//!
//! Each scenario calls named domain steps in Given, When, Then order without
//! constructing drivers or executing assertions directly.

use crate::dsl::MobileCaptureDsl;
use crate::protocol::MobileCaptureProtocol;

/// Synchronized in-process capture on iOS and Android yields lossless PNG and redacted trees.
pub(crate) fn synchronized_in_process_capture_on_ios_and_android_redacts_passwords<
    P: MobileCaptureProtocol,
>(
    driver: &mut P,
) {
    let mut dsl = MobileCaptureDsl::new(driver);
    dsl.given_running_ios_and_android_apps_with_password_fields();
    dsl.when_i_capture_synchronized_frames_in_process();
    dsl.then_both_platforms_return_lossless_png_and_redacted_trees();
}

/// Visual assertions accept lossless PNG frames and reject lossy observation stream frames.
pub(crate) fn visual_assertion_accepts_lossless_png_and_rejects_lossy_frames<
    P: MobileCaptureProtocol,
>(
    driver: &mut P,
) {
    let mut dsl = MobileCaptureDsl::new(driver);
    dsl.given_a_lossless_and_a_lossy_mobile_frame();
    dsl.when_i_validate_frames_for_visual_assertions();
    dsl.then_lossless_png_is_accepted_and_lossy_stream_is_rejected();
}

/// Bounded live stream ring enforces frame count and byte limits with drop counting.
pub(crate) fn live_stream_ring_enforces_frame_count_and_byte_limits_with_drop_counting<
    P: MobileCaptureProtocol,
>(
    driver: &mut P,
) {
    let mut dsl = MobileCaptureDsl::new(driver);
    dsl.given_a_bounded_live_stream_ring(2, 64);
    dsl.when_four_frames_and_one_oversized_frame_arrive();
    dsl.then_ring_keeps_newest_frames_counts_drops_and_rejects_oversized();
}

/// Opt-in external adapters expose accurate capabilities and reject lossy visual assertions.
pub(crate) fn opt_in_external_adapters_enforce_capabilities_and_lossless_boundary<
    P: MobileCaptureProtocol,
>(
    driver: &mut P,
) {
    let mut dsl = MobileCaptureDsl::new(driver);
    dsl.given_opted_in_external_mobile_adapters();
    dsl.when_i_invoke_external_adapters_for_assertions_and_streaming();
    dsl.then_lossless_adapters_succeed_and_scrcpy_is_observation_only();
}

/// Optional iOS 17+ and Android ATF audit diagnostics attach cleanly without breaking the tree.
pub(crate) fn optional_accessibility_audit_diagnostics_attach_without_breaking_control_tree<
    P: MobileCaptureProtocol,
>(
    driver: &mut P,
) {
    let mut dsl = MobileCaptureDsl::new(driver);
    dsl.given_ios_and_android_hosts_with_accessibility_audit_diagnostics();
    dsl.when_i_capture_with_accessibility_audit_enabled();
    dsl.then_audit_diagnostics_attach_cleanly_and_control_trees_stay_valid();
}
