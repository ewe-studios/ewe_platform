//! Executable scenarios for Story 03 and Story 10 Feature 01.
//!
//! Each scenario calls only named Domain-Specific Language (DSL) steps in
//! Given, When, Then order. The macro instantiates every scenario for each
//! configured protocol driver without duplicating scenario logic.

use crate::dsl::BrowserExtractionDsl;
use crate::protocol::BrowserExtractionProtocol;

/// Fixture that owns one protocol driver instance for a single scenario.
pub(crate) struct BrowserExtractionFixture<D> {
    driver: D,
}

impl<D: Default + BrowserExtractionProtocol> BrowserExtractionFixture<D> {
    /// Create a fresh fixture with a new protocol driver.
    pub(crate) fn setup() -> Self {
        Self {
            driver: D::default(),
        }
    }

    /// Borrow a Domain-Specific Language (DSL) facade over the active driver.
    pub(crate) fn dsl(&mut self) -> BrowserExtractionDsl<'_, D> {
        BrowserExtractionDsl::new(&mut self.driver)
    }
}

/// Instantiate every domain scenario under one module for a concrete protocol driver.
macro_rules! browser_extraction_cases {
    ($mod_name:ident, $driver:ident) => {
        mod $mod_name {
            use super::$driver;
            use crate::scenarios::BrowserExtractionFixture;

            // Story 03 Feature 01: Content Security Policy (CSP)-safe snapshot extraction

            #[test]
            fn csp_safe_snapshot_extracts_with_overwritten_globals() {
                let mut fixture = BrowserExtractionFixture::<$driver>::setup();
                let mut dsl = fixture.dsl();
                dsl.given_a_strict_csp_page_with_overwritten_globals();
                dsl.when_i_extract_a_passive_snapshot();
                dsl.then_snapshot_captures_styles_text_and_shadow_order_without_csp_bypass();
            }

            #[test]
            fn snapshot_reports_explicit_truncation_when_caps_are_exceeded() {
                let mut fixture = BrowserExtractionFixture::<$driver>::setup();
                let mut dsl = fixture.dsl();
                dsl.given_a_strict_csp_page_with_overwritten_globals();
                dsl.when_i_extract_with_tight_element_and_byte_caps();
                dsl.then_truncation_and_byte_caps_report_explicitly_without_silent_pass();
            }

            // Story 03 Feature 02: Live Document Object Model (DOM) hit-test probe

            #[test]
            fn live_dom_hit_test_probe_resolves_target_without_mutating_page_state() {
                let mut fixture = BrowserExtractionFixture::<$driver>::setup();
                let mut dsl = fixture.dsl();
                dsl.given_a_strict_csp_page_with_overwritten_globals();
                dsl.when_i_run_a_live_dom_hit_test_probe();
                dsl.then_hit_test_resolves_target_without_mutating_page_state();
            }

            // Story 03 Feature 03: Presentation overlay isolation and cleanup

            #[test]
            fn presentation_overlay_stays_excluded_from_snapshot_and_clears_cleanly() {
                let mut fixture = BrowserExtractionFixture::<$driver>::setup();
                let mut dsl = fixture.dsl();
                dsl.given_presentation_overlay_markers_and_config();
                dsl.when_i_mount_capture_and_clear_the_presentation_overlay();
                dsl.then_overlay_stays_excluded_from_snapshot_and_clears_all_markers();
            }

            // Story 03 Feature 04: Bounded offscreen session and immutable variant loop

            #[test]
            fn offscreen_session_rejects_oversized_payloads_and_cleans_up_on_disconnect() {
                let mut fixture = BrowserExtractionFixture::<$driver>::setup();
                let mut dsl = fixture.dsl();
                dsl.given_a_bounded_offscreen_session_configuration();
                dsl.when_i_submit_oversized_payloads_and_disconnect_the_session_tab();
                dsl.then_oversized_payloads_fail_and_disconnect_cleans_up_session_state();
            }

            #[test]
            fn variant_loop_preserves_immutable_baseline_snapshot_across_edits() {
                let mut fixture = BrowserExtractionFixture::<$driver>::setup();
                let mut dsl = fixture.dsl();
                dsl.given_a_baseline_snapshot_for_live_variant_edits();
                dsl.when_i_step_diff_and_accept_variants();
                dsl.then_variant_loop_enforces_bounds_and_preserves_immutable_baseline();
            }

            // Story 10 Feature 01: Browser screenshot capture modes and PNG validation

            #[test]
            fn screenshot_modes_decode_valid_png_dimensions_and_reject_corrupt_bytes() {
                let mut fixture = BrowserExtractionFixture::<$driver>::setup();
                let mut dsl = fixture.dsl();
                dsl.given_valid_screenshot_capture_limits();
                dsl.when_i_capture_all_screenshot_modes_and_probe_corrupt_png_bytes();
                dsl.then_all_screenshot_modes_decode_valid_png_and_reject_corrupt_bytes();
            }
        }
    };
}

pub(crate) use browser_extraction_cases;
