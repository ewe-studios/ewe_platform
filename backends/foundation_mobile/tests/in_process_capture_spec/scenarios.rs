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

/// In-process actions dispatch on iOS and Android and return redacted receipts with revisions.
pub(crate) fn in_process_actions_dispatch_on_ios_and_android_with_redacted_receipts<
    P: MobileCaptureProtocol,
>(
    driver: &mut P,
) {
    let mut dsl = MobileCaptureDsl::new(driver);
    dsl.given_interactive_ios_and_android_apps();
    dsl.when_i_dispatch_click_type_text_and_toggle_actions_in_process();
    dsl.then_receipts_increment_revision_and_contain_no_secret_plaintext();
}

/// Synchronized captures before and after in-process actions reflect updated state and redaction.
pub(crate) fn before_action_after_capture_updates_control_tree_and_keeps_password_redacted<
    P: MobileCaptureProtocol,
>(
    driver: &mut P,
) {
    let mut dsl = MobileCaptureDsl::new(driver);
    dsl.given_interactive_ios_and_android_apps();
    dsl.when_i_capture_before_perform_actions_and_capture_after();
    dsl.then_after_capture_shows_updated_controls_with_password_redacted();
}

/// Action request and receipt JSON round-trips match the exact Swift and Kotlin wire keys.
pub(crate) fn action_request_and_receipt_json_round_trip_matches_wire_keys<
    P: MobileCaptureProtocol,
>(
    driver: &mut P,
) {
    let mut dsl = MobileCaptureDsl::new(driver);
    dsl.given_sample_action_requests_and_receipts();
    dsl.when_i_round_trip_action_requests_and_receipts_as_json();
    dsl.then_wire_json_keys_and_values_match_exact_schema();
}

/// Empty, missing, invalid, and unsupported action targets return typed capture errors.
pub(crate) fn empty_and_missing_action_targets_return_typed_capture_errors<
    P: MobileCaptureProtocol,
>(
    driver: &mut P,
) {
    let mut dsl = MobileCaptureDsl::new(driver);
    dsl.given_interactive_ios_and_android_apps();
    dsl.when_i_dispatch_invalid_and_missing_action_requests();
    dsl.then_typed_mobile_capture_errors_are_returned();
}

/// All seven in-process capabilities execute end-to-end over the JSON command bridge.
pub(crate) fn json_bridge_executes_all_seven_in_process_capabilities_end_to_end<
    P: MobileCaptureProtocol,
>(
    driver: &mut P,
) {
    let mut dsl = MobileCaptureDsl::new(driver);
    dsl.given_json_in_process_ios_and_android_hosts();
    dsl.when_i_exercise_all_seven_capabilities_through_json_bridge();
    dsl.then_all_seven_capabilities_succeed_with_invariants_enforced();
}

/// Standalone lossless PNG capture over the JSON bridge rejects invalid and oversized PNGs.
pub(crate) fn json_bridge_capture_lossless_png_rejects_invalid_and_oversized_png<
    P: MobileCaptureProtocol,
>(
    driver: &mut P,
) {
    let mut dsl = MobileCaptureDsl::new(driver);
    dsl.given_json_hosts_with_invalid_and_oversized_png_payloads();
    dsl.when_i_capture_invalid_and_oversized_lossless_pngs();
    dsl.then_invalid_and_oversized_pngs_are_rejected();
}

/// All seven in-process wire commands round-trip through JSON with exact Swift and Kotlin keys.
pub(crate) fn in_process_command_json_round_trip_matches_wire_schema<P: MobileCaptureProtocol>(
    driver: &mut P,
) {
    let mut dsl = MobileCaptureDsl::new(driver);
    dsl.given_all_seven_in_process_wire_commands();
    dsl.when_i_round_trip_all_in_process_commands_as_json();
    dsl.then_in_process_command_wire_json_matches_swift_and_kotlin_schema();
}
