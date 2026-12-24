//! Domain-Specific Language (DSL) for browser extraction and screenshot scenarios.
//!
//! This module translates business steps into protocol calls and owns every
//! business assertion with caller-location tracking.

use foundation_browser::{
    decode_png_dimensions, BrowserError, OffscreenSessionConfig, OffscreenSessionState,
    OverlayConfig, OverlayFindingMarker, Rect, ScreenshotCapture, ScreenshotLimits,
    VariantLoopStatus, OVERLAY_DATA_ATTRIBUTE,
};

use crate::protocol::{
    BrowserExtractionProtocol, CspSnapshotObservation, HitTestObservation,
    OffscreenSessionObservation, OverlayObservation, ScreenshotSuiteObservation,
    TruncationObservation, VariantLoopObservation,
};

const EXPECTED_VIEWPORT_WIDTH: u32 = 640;
const EXPECTED_VIEWPORT_HEIGHT: u32 = 400;
const EXPECTED_CLIP_RECT: Rect = Rect {
    x: 20.0,
    y: 20.0,
    width: 240.0,
    height: 160.0,
};
const EXPECTED_ELEMENT_SELECTOR: &str = "#hero";
const MISSING_ELEMENT_SELECTOR: &str = "#does-not-exist";

/// Domain-specific language bound to one browser extraction protocol driver.
pub(crate) struct BrowserExtractionDsl<'a, D> {
    driver: &'a mut D,
    csp_observation: Option<CspSnapshotObservation>,
    truncation_observation: Option<TruncationObservation>,
    hit_test_observation: Option<HitTestObservation>,
    overlay_markers: Vec<OverlayFindingMarker>,
    overlay_config: OverlayConfig,
    overlay_observation: Option<OverlayObservation>,
    offscreen_config: OffscreenSessionConfig,
    offscreen_session_id: String,
    offscreen_tab_id: u64,
    offscreen_observation: Option<OffscreenSessionObservation>,
    expected_variants: usize,
    variant_observation: Option<VariantLoopObservation>,
    screenshot_limits: ScreenshotLimits,
    screenshot_observation: Option<ScreenshotSuiteObservation>,
}

impl<'a, D: BrowserExtractionProtocol> BrowserExtractionDsl<'a, D> {
    /// Create a fresh DSL instance bound to one protocol driver.
    pub(crate) fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            csp_observation: None,
            truncation_observation: None,
            hit_test_observation: None,
            overlay_markers: Vec::new(),
            overlay_config: OverlayConfig::default(),
            overlay_observation: None,
            offscreen_config: OffscreenSessionConfig::default(),
            offscreen_session_id: "sess-1".to_owned(),
            offscreen_tab_id: 7,
            offscreen_observation: None,
            expected_variants: 3,
            variant_observation: None,
            screenshot_limits: ScreenshotLimits::default(),
            screenshot_observation: None,
        }
    }

    // -------------------------------------------------------------------------
    // Story 03 Feature 01: Content Security Policy (CSP)-safe snapshot extraction
    // -------------------------------------------------------------------------

    /// Load a strict-CSP page with an open shadow root and overwritten globals.
    #[track_caller]
    pub(crate) fn given_a_strict_csp_page_with_overwritten_globals(&mut self) {
        self.driver.prepare_strict_csp_page();
    }

    /// Run passive snapshot extraction on the strict-CSP page.
    pub(crate) fn when_i_extract_a_passive_snapshot(&mut self) {
        self.csp_observation = Some(self.driver.capture_csp_safe_snapshot());
    }

    /// Run snapshot extraction against tight element and serialized byte caps.
    pub(crate) fn when_i_extract_with_tight_element_and_byte_caps(&mut self) {
        self.truncation_observation = Some(self.driver.capture_with_truncation_caps());
    }

    /// Verify that extraction succeeds without CSP bypass or WebAssembly and preserves ordering.
    #[track_caller]
    pub(crate) fn then_snapshot_captures_styles_text_and_shadow_order_without_csp_bypass(&self) {
        let obs = self
            .csp_observation
            .as_ref()
            .expect("capture CSP snapshot first");
        assert!(
            obs.inline_script_blocked,
            "strict CSP must block inline script execution"
        );
        assert!(
            obs.scripts_csp_safe,
            "embedded extraction scripts must omit WebAssembly and CSP bypass calls"
        );
        assert!(
            obs.globals_overwritten,
            "shared globals must be overwritten before extraction"
        );

        let snapshot = obs
            .snapshot
            .as_ref()
            .expect("passive snapshot extraction must succeed despite overwritten globals");
        assert!(!snapshot.truncated, "unbounded capture must not truncate");
        assert!(snapshot.document_element_id.is_some());
        assert!(snapshot.body_id.is_some());
        assert_ne!(
            snapshot.strings.len(),
            0,
            "snapshot must populate interned style strings"
        );

        let prose = snapshot
            .elements
            .iter()
            .find(|el| el.attributes.iter().any(|(k, v)| k == "id" && v == "prose"))
            .expect("prose element must exist in snapshot");
        assert_eq!(prose.tag, "P");
        assert_eq!(
            prose.styles.get("color").map(String::as_str),
            Some("rgb(12, 34, 56)")
        );
        assert_eq!(
            prose.styles.get("fontSize").map(String::as_str),
            Some("18px")
        );
        assert!(
            prose.direct_text_rect.is_some_and(|rect| !rect.is_empty()),
            "prose element must record direct text bounds"
        );
        assert_eq!(
            prose.last_word_rects.len(),
            2,
            "prose element must record last-two-word geometry"
        );

        let shadow_host = snapshot
            .elements
            .iter()
            .find(|el| {
                el.attributes
                    .iter()
                    .any(|(k, v)| k == "id" && v == "shadow-host")
            })
            .expect("shadow host must exist in snapshot");
        let shadow_child = snapshot
            .elements
            .iter()
            .find(|el| {
                el.attributes
                    .iter()
                    .any(|(k, v)| k == "id" && v == "shadow-child")
            })
            .expect("open shadow child must exist in snapshot");
        assert_eq!(shadow_child.shadow_host_id, Some(shadow_host.id));
        assert_eq!(shadow_child.shadow_depth, 1);
        assert!(
            shadow_child.id > shadow_host.id,
            "open shadow elements must appear after light-document elements"
        );
    }

    /// Verify that exceeding element or byte caps reports explicit truncation or error.
    #[track_caller]
    pub(crate) fn then_truncation_and_byte_caps_report_explicitly_without_silent_pass(&self) {
        let obs = self
            .truncation_observation
            .as_ref()
            .expect("capture with truncation caps first");

        let shadow_limited = obs
            .shadow_tree_truncation
            .as_ref()
            .expect("over-budget shadow tree must return flagged snapshot");
        assert!(
            shadow_limited.truncated,
            "over-budget shadow capture must set truncated = true"
        );
        assert!(
            shadow_limited.truncation_reason.is_some(),
            "over-budget shadow capture must include a truncation reason"
        );
        assert!(
            matches!(
                obs.light_element_overflow,
                Err(BrowserError::Protocol { .. })
            ),
            "exceeding light-document element cap must return an explicit protocol error"
        );
        assert!(
            matches!(
                obs.serialized_byte_overflow,
                Err(BrowserError::Protocol { .. })
            ),
            "exceeding serialized byte cap must return an explicit protocol error"
        );
    }

    // -------------------------------------------------------------------------
    // Story 03 Feature 02: Live Document Object Model (DOM) hit-test probe
    // -------------------------------------------------------------------------

    /// Run a live hit-test probe at the center of the top interactive control.
    pub(crate) fn when_i_run_a_live_dom_hit_test_probe(&mut self) {
        self.hit_test_observation = Some(self.driver.run_hit_test_probe());
    }

    /// Verify that the hit-test probe resolves the target without mutating page state.
    #[track_caller]
    pub(crate) fn then_hit_test_resolves_target_without_mutating_page_state(&self) {
        let obs = self
            .hit_test_observation
            .as_ref()
            .expect("run live hit-test probe first");
        let hit = obs
            .hit_result
            .as_ref()
            .expect("live hit-test probe must succeed");
        assert_eq!(
            hit.top, obs.target_element_id,
            "hit test must return the topmost target element identity"
        );
        assert_eq!(
            hit.top_author_id.as_deref(),
            Some(obs.target_author_id.as_str()),
            "hit test must report the target author identifier"
        );
        assert!(
            hit.stack.contains(&obs.target_element_id),
            "hit stack must include the target element identity"
        );
        assert_eq!(
            obs.after_element_count, obs.before_element_count,
            "live hit-test probe must not change document element count"
        );
        assert_eq!(
            obs.after_body_text, obs.before_body_text,
            "live hit-test probe must not mutate document text"
        );
    }

    // -------------------------------------------------------------------------
    // Story 03 Feature 03: Presentation overlay isolation and cleanup
    // -------------------------------------------------------------------------

    /// Configure presentation overlay markers with labels, banner, and spotlight.
    #[track_caller]
    pub(crate) fn given_presentation_overlay_markers_and_config(&mut self) {
        self.overlay_markers = vec![
            OverlayFindingMarker::new("hero-title", "warning", "SKIPPED HEADING MARKER"),
            OverlayFindingMarker::new("cta-btn", "advisory", "CONTRAST CHECK MARKER"),
            OverlayFindingMarker::new("page", "error", "PAGE BANNER MARKER"),
        ];
        self.overlay_config = OverlayConfig::new()
            .with_show_labels(true)
            .with_show_banner(true)
            .with_spotlight_target("hero-title");
        assert!(
            self.overlay_config.validate().is_ok(),
            "overlay configuration must be valid"
        );
    }

    /// Mount the presentation overlay, capture a snapshot, and remove the overlay.
    pub(crate) fn when_i_mount_capture_and_clear_the_presentation_overlay(&mut self) {
        self.overlay_observation = Some(
            self.driver
                .exercise_presentation_overlay(&self.overlay_markers, &self.overlay_config),
        );
    }

    /// Verify that overlay nodes stay excluded from snapshots and clear cleanly.
    #[track_caller]
    pub(crate) fn then_overlay_stays_excluded_from_snapshot_and_clears_all_markers(&self) {
        let obs = self
            .overlay_observation
            .as_ref()
            .expect("exercise presentation overlay first");
        assert!(
            obs.mounted_state.visible,
            "mounted overlay must report visible = true"
        );
        assert_eq!(
            obs.mounted_state.marker_count,
            self.overlay_markers.len(),
            "mounted overlay must report all configured markers"
        );
        assert_eq!(
            obs.mounted_state.spotlight_target.as_deref(),
            Some("hero-title")
        );
        assert!(
            obs.mounted_dom_nodes >= self.overlay_markers.len() as u64,
            "mounted overlay must attach overlay DOM nodes"
        );

        assert_eq!(
            obs.snapshot_while_mounted.elements.len(),
            obs.baseline_snapshot.elements.len(),
            "overlay nodes must not increase captured snapshot element count"
        );
        assert_eq!(
            obs.snapshot_while_mounted.body_inner_text, obs.baseline_snapshot.body_inner_text,
            "overlay text must not leak into captured snapshot body text"
        );
        assert!(
            obs.snapshot_while_mounted.elements.iter().all(|el| {
                !el.attributes
                    .iter()
                    .any(|(k, v)| k == OVERLAY_DATA_ATTRIBUTE && v == "true")
            }),
            "snapshot must exclude every element carrying the overlay data attribute"
        );

        assert!(
            !obs.cleared_state.visible,
            "cleared overlay must report visible = false"
        );
        assert_eq!(
            obs.cleared_state.marker_count, 0,
            "cleared overlay must report zero markers"
        );
        assert_eq!(
            obs.cleared_state.spotlight_target, None,
            "cleared overlay must clear spotlight target"
        );
        assert_eq!(
            obs.remaining_dom_nodes, 0,
            "clearing the overlay must remove every overlay DOM node"
        );
    }

    // -------------------------------------------------------------------------
    // Story 03 Feature 04: Bounded offscreen session and immutable variant loop
    // -------------------------------------------------------------------------

    /// Configure a bounded offscreen session with explicit byte and pending limits.
    #[track_caller]
    pub(crate) fn given_a_bounded_offscreen_session_configuration(&mut self) {
        self.offscreen_config = OffscreenSessionConfig::new()
            .with_max_payload_bytes(256)
            .with_max_pending_requests(2);
        assert!(
            self.offscreen_config.validate().is_ok(),
            "offscreen session limits must validate"
        );
    }

    /// Submit oversized payloads, start a session, park work, and disconnect the tab.
    pub(crate) fn when_i_submit_oversized_payloads_and_disconnect_the_session_tab(&mut self) {
        self.offscreen_observation = Some(self.driver.exercise_offscreen_session(
            &self.offscreen_config,
            &self.offscreen_session_id,
            self.offscreen_tab_id,
        ));
    }

    /// Verify oversized payload rejection and complete cleanup after tab disconnect.
    #[track_caller]
    pub(crate) fn then_oversized_payloads_fail_and_disconnect_cleans_up_session_state(&self) {
        let obs = self
            .offscreen_observation
            .as_ref()
            .expect("exercise offscreen session first");
        assert!(
            matches!(obs.oversized_encode, Err(BrowserError::Protocol { .. })),
            "encoding an oversized envelope must fail with Protocol error"
        );
        assert!(
            matches!(obs.oversized_decode, Err(BrowserError::Protocol { .. })),
            "decoding an oversized payload must fail with Protocol error"
        );
        assert!(
            matches!(obs.start_result, Ok(false)),
            "initial session start must succeed without supersession"
        );
        assert_eq!(
            obs.owner_before_disconnect.as_deref(),
            Some(self.offscreen_session_id.as_str())
        );
        assert!(
            obs.park_result.is_ok(),
            "parking one request within cap must succeed"
        );
        assert_eq!(
            obs.cleaned_sessions,
            vec![self.offscreen_session_id.clone()],
            "tab disconnect must clean up the active session"
        );
        assert_eq!(
            obs.owner_after_disconnect, None,
            "disconnect must release the loaded snapshot slot"
        );
        assert_eq!(
            obs.post_disconnect_state,
            Some(OffscreenSessionState::Disconnected)
        );
        assert_eq!(obs.post_disconnect_has_snapshot, Some(false));
        assert_eq!(obs.post_disconnect_pending, Some(0));
        assert!(
            matches!(
                obs.post_disconnect_resume,
                Err(BrowserError::Protocol { .. })
            ),
            "resuming a disconnected session must fail explicitly"
        );
    }

    /// Prepare a live variant loop expecting three candidate variants.
    #[track_caller]
    pub(crate) fn given_a_baseline_snapshot_for_live_variant_edits(&mut self) {
        self.expected_variants = 3;
        assert_eq!(self.expected_variants, 3);
    }

    /// Step through arrived variants, attempt an out-of-range jump, diff, and accept.
    pub(crate) fn when_i_step_diff_and_accept_variants(&mut self) {
        self.variant_observation = Some(self.driver.exercise_variant_loop(self.expected_variants));
    }

    /// Verify variant bounds, deterministic diffs, and immutable baseline preservation.
    #[track_caller]
    pub(crate) fn then_variant_loop_enforces_bounds_and_preserves_immutable_baseline(&self) {
        let obs = self
            .variant_observation
            .as_ref()
            .expect("exercise variant loop first");
        assert_eq!(obs.arrived_count, 2);
        assert!(
            matches!(obs.step_next_index, Ok(1)),
            "stepping forward must advance to variant 1"
        );
        assert!(
            matches!(obs.out_of_range_select, Err(BrowserError::Protocol { .. })),
            "requesting an unarrived variant index must fail explicitly"
        );
        assert_eq!(
            obs.active_index_after_reject, 1,
            "rejected out-of-range jump must not mutate active variant index"
        );

        let diff_one = obs
            .diff_first
            .as_ref()
            .expect("diff against first variant must succeed");
        assert!(
            diff_one.body_text_changed,
            "first variant diff must record updated heading text"
        );
        assert!(
            !diff_one.changed_element_ids.is_empty(),
            "first variant diff must identify changed elements"
        );

        let diff_two = obs
            .diff_second
            .as_ref()
            .expect("diff against second variant must succeed");
        assert!(
            !diff_two.added_element_ids.is_empty(),
            "second variant diff must identify added subtitle element"
        );

        assert!(
            matches!(obs.accepted_index, Ok(2)),
            "accepting variant 2 must succeed"
        );
        assert_eq!(
            obs.final_status,
            VariantLoopStatus::Accepted { variant_index: 2 }
        );
        assert_eq!(
            obs.preserved_baseline, obs.original_baseline,
            "baseline snapshot must remain bit-for-bit immutable across variant edits"
        );
    }

    // -------------------------------------------------------------------------
    // Story 10 Feature 01: Browser screenshot capture modes and PNG validation
    // -------------------------------------------------------------------------

    /// Configure screenshot capture limits for viewport, clip, full-page, stitched, and element shots.
    #[track_caller]
    pub(crate) fn given_valid_screenshot_capture_limits(&mut self) {
        self.screenshot_limits = ScreenshotLimits::default();
        assert!(
            self.screenshot_limits.validate().is_ok(),
            "default screenshot limits must validate"
        );
    }

    /// Capture all five screenshot modes and validate corrupt PNG byte inputs.
    pub(crate) fn when_i_capture_all_screenshot_modes_and_probe_corrupt_png_bytes(&mut self) {
        self.screenshot_observation = Some(self.driver.capture_screenshot_suite(
            EXPECTED_CLIP_RECT,
            EXPECTED_ELEMENT_SELECTOR,
            MISSING_ELEMENT_SELECTOR,
            &self.screenshot_limits,
        ));
    }

    /// Verify every screenshot mode decodes valid PNG dimensions and corrupt bytes fail.
    #[track_caller]
    pub(crate) fn then_all_screenshot_modes_decode_valid_png_and_reject_corrupt_bytes(&self) {
        let obs = self
            .screenshot_observation
            .as_ref()
            .expect("capture screenshot suite first");

        let viewport = obs
            .viewport
            .as_ref()
            .expect("viewport screenshot must succeed");
        Self::assert_capture_png_dimensions(viewport);
        assert_eq!(
            (viewport.width, viewport.height),
            (EXPECTED_VIEWPORT_WIDTH, EXPECTED_VIEWPORT_HEIGHT)
        );
        assert_eq!(viewport.tile_count, 1);

        let clip = obs.clip.as_ref().expect("clip screenshot must succeed");
        Self::assert_capture_png_dimensions(clip);
        assert_eq!((clip.width, clip.height), (240, 160));
        assert_eq!(clip.clip, Some(EXPECTED_CLIP_RECT));

        let full_page = obs
            .full_page
            .as_ref()
            .expect("full-page screenshot must succeed");
        Self::assert_capture_png_dimensions(full_page);
        assert_eq!(full_page.width, EXPECTED_VIEWPORT_WIDTH);
        assert!(
            full_page.height >= 1_100,
            "full-page screenshot height must exceed single viewport height"
        );

        let stitched = obs
            .stitched
            .as_ref()
            .expect("stitched screenshot must succeed");
        Self::assert_capture_png_dimensions(stitched);
        assert!(
            stitched.tile_count >= 2,
            "stitched screenshot must record multiple viewport tiles"
        );
        assert!(
            obs.restored_scroll_y.abs() < 1.0,
            "stitched screenshot must restore vertical scroll position to zero"
        );

        let element = obs
            .element
            .as_ref()
            .expect("element screenshot must succeed");
        Self::assert_capture_png_dimensions(element);
        assert_eq!((element.width, element.height), (200, 120));
        assert!(element.clip.is_some());

        assert!(
            matches!(obs.missing_element, Err(BrowserError::SelectorNotFound(_))),
            "missing element selector must fail with SelectorNotFound"
        );
        assert!(
            matches!(obs.corrupt_empty_decode, Err(BrowserError::Protocol { .. })),
            "empty PNG bytes must fail explicitly"
        );
        assert!(
            matches!(
                obs.corrupt_signature_decode,
                Err(BrowserError::Protocol { .. })
            ),
            "corrupt PNG signature must fail explicitly"
        );
        assert!(
            matches!(
                obs.corrupt_zero_width_decode,
                Err(BrowserError::Protocol { .. })
            ),
            "zero-width PNG header must fail explicitly"
        );
    }

    #[track_caller]
    fn assert_capture_png_dimensions(capture: &ScreenshotCapture) {
        assert_ne!(
            capture.png_bytes.len(),
            0,
            "captured PNG bytes must not be empty"
        );
        let decoded = decode_png_dimensions(&capture.png_bytes)
            .expect("captured PNG bytes must decode valid dimensions");
        assert_eq!(
            decoded,
            (capture.width, capture.height),
            "decoded PNG dimensions must match reported capture metadata"
        );
    }
}
