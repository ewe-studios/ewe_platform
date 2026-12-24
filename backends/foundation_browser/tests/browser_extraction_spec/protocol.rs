//! Protocol boundary for the browser extraction and screenshot specification.
//!
//! This module declares domain capabilities and raw typed observations only.
//! Implementations translate operations and make zero business assertions.

use foundation_browser::{
    BrowserError, OffscreenEnvelope, OffscreenSessionConfig, OffscreenSessionState, OverlayConfig,
    OverlayFindingMarker, OverlayState, ProbeHitTestResult, Rect, ScreenshotCapture,
    ScreenshotLimits, SnapshotDom, VariantDiff, VariantLoopStatus,
};

/// Raw observation from Content Security Policy (CSP)-safe snapshot extraction.
#[derive(Debug)]
pub(crate) struct CspSnapshotObservation {
    /// True when the page blocked inline script execution under CSP.
    pub(crate) inline_script_blocked: bool,
    /// True when embedded scripts omit WebAssembly and CSP bypass calls.
    pub(crate) scripts_csp_safe: bool,
    /// True when shared globals were overwritten before snapshot capture.
    pub(crate) globals_overwritten: bool,
    /// Snapshot extraction result returned by the driver.
    pub(crate) snapshot: Result<SnapshotDom, BrowserError>,
}

/// Raw observation from element-cap, shadow-depth-cap, and byte-cap checks.
#[derive(Debug)]
pub(crate) struct TruncationObservation {
    /// Result when the configured element cap drops an over-budget shadow tree.
    pub(crate) shadow_tree_truncation: Result<SnapshotDom, BrowserError>,
    /// Result when the configured light-document element cap fails capture.
    pub(crate) light_element_overflow: Result<SnapshotDom, BrowserError>,
    /// Result when the configured serialized byte cap fails capture.
    pub(crate) serialized_byte_overflow: Result<SnapshotDom, BrowserError>,
}

/// Raw observation from a live Document Object Model (DOM) hit-test probe.
#[derive(Debug)]
pub(crate) struct HitTestObservation {
    /// Element count recorded before the probe runs.
    pub(crate) before_element_count: usize,
    /// Body text recorded before the probe runs.
    pub(crate) before_body_text: Option<String>,
    /// Target element identifier from the baseline snapshot.
    pub(crate) target_element_id: u32,
    /// Target author `id` attribute from the baseline snapshot.
    pub(crate) target_author_id: String,
    /// Hit-test result returned by the live probe.
    pub(crate) hit_result: Result<ProbeHitTestResult, BrowserError>,
    /// Element count recorded after the probe runs.
    pub(crate) after_element_count: usize,
    /// Body text recorded after the probe runs.
    pub(crate) after_body_text: Option<String>,
}

/// Raw observation from presentation overlay mount, snapshot exclusion, and removal.
#[derive(Clone, Debug)]
pub(crate) struct OverlayObservation {
    /// Baseline snapshot captured before the overlay mounts.
    pub(crate) baseline_snapshot: SnapshotDom,
    /// Overlay state returned when markers mount.
    pub(crate) mounted_state: OverlayState,
    /// Count of mounted DOM nodes marked with the overlay data attribute.
    pub(crate) mounted_dom_nodes: u64,
    /// Snapshot captured while the overlay remains mounted.
    pub(crate) snapshot_while_mounted: SnapshotDom,
    /// Overlay state returned after full removal.
    pub(crate) cleared_state: OverlayState,
    /// Count of remaining DOM nodes marked with the overlay data attribute.
    pub(crate) remaining_dom_nodes: u64,
}

/// Raw observation from bounded offscreen session payload and disconnect lifecycle.
#[derive(Debug)]
pub(crate) struct OffscreenSessionObservation {
    /// Result of encoding an oversized message against the byte cap.
    pub(crate) oversized_encode: Result<String, BrowserError>,
    /// Result of decoding an oversized raw payload against the byte cap.
    pub(crate) oversized_decode: Result<OffscreenEnvelope, BrowserError>,
    /// Result of starting a valid session for the target tab.
    pub(crate) start_result: Result<bool, BrowserError>,
    /// Session identifier that owns the loaded snapshot before disconnect.
    pub(crate) owner_before_disconnect: Option<String>,
    /// Result of parking one follow-up query on the active session.
    pub(crate) park_result: Result<(), BrowserError>,
    /// Session identifiers cleaned up when the tab disconnects.
    pub(crate) cleaned_sessions: Vec<String>,
    /// Session identifier that owns the loaded snapshot after disconnect.
    pub(crate) owner_after_disconnect: Option<String>,
    /// Recorded session state after tab disconnect.
    pub(crate) post_disconnect_state: Option<OffscreenSessionState>,
    /// Loaded-snapshot flag after tab disconnect.
    pub(crate) post_disconnect_has_snapshot: Option<bool>,
    /// Pending query count after tab disconnect.
    pub(crate) post_disconnect_pending: Option<usize>,
    /// Result of attempting to resume the disconnected session.
    pub(crate) post_disconnect_resume: Result<(), BrowserError>,
}

/// Raw observation from live variant loop stepping, diffing, and baseline preservation.
#[derive(Debug)]
pub(crate) struct VariantLoopObservation {
    /// Clone of the original baseline snapshot captured before any variant edit.
    pub(crate) original_baseline: SnapshotDom,
    /// Count of arrived variants in the loop.
    pub(crate) arrived_count: usize,
    /// Result of stepping forward to the first arrived variant.
    pub(crate) step_next_index: Result<usize, BrowserError>,
    /// Result of requesting an out-of-range variant index.
    pub(crate) out_of_range_select: Result<usize, BrowserError>,
    /// Active variant index recorded after the rejected jump.
    pub(crate) active_index_after_reject: usize,
    /// Deterministic diff between baseline and the first variant.
    pub(crate) diff_first: Result<VariantDiff, BrowserError>,
    /// Deterministic diff between baseline and the second variant.
    pub(crate) diff_second: Result<VariantDiff, BrowserError>,
    /// Result of accepting the second arrived variant.
    pub(crate) accepted_index: Result<usize, BrowserError>,
    /// Final lifecycle status of the variant loop.
    pub(crate) final_status: VariantLoopStatus,
    /// Baseline snapshot read back from the loop after acceptance.
    pub(crate) preserved_baseline: SnapshotDom,
}

/// Raw observation from browser screenshot modes and Portable Network Graphics (PNG) checks.
#[derive(Debug)]
pub(crate) struct ScreenshotSuiteObservation {
    /// Viewport screenshot capture result.
    pub(crate) viewport: Result<ScreenshotCapture, BrowserError>,
    /// Clipped screenshot capture result.
    pub(crate) clip: Result<ScreenshotCapture, BrowserError>,
    /// Full-page screenshot capture result.
    pub(crate) full_page: Result<ScreenshotCapture, BrowserError>,
    /// Stitched screenshot capture result.
    pub(crate) stitched: Result<ScreenshotCapture, BrowserError>,
    /// Document vertical scroll offset observed after stitched capture.
    pub(crate) restored_scroll_y: f64,
    /// Element screenshot capture result for an existing selector.
    pub(crate) element: Result<ScreenshotCapture, BrowserError>,
    /// Element screenshot capture result for a missing selector.
    pub(crate) missing_element: Result<ScreenshotCapture, BrowserError>,
    /// Result of decoding empty PNG bytes.
    pub(crate) corrupt_empty_decode: Result<(u32, u32), BrowserError>,
    /// Result of decoding PNG bytes with a broken file signature.
    pub(crate) corrupt_signature_decode: Result<(u32, u32), BrowserError>,
    /// Result of decoding PNG bytes with zero width.
    pub(crate) corrupt_zero_width_decode: Result<(u32, u32), BrowserError>,
}

/// Domain protocol implemented by both the contract and live Chromium drivers.
pub(crate) trait BrowserExtractionProtocol {
    /// Prepare a strict-CSP page with overwritten globals and an open shadow root.
    fn prepare_strict_csp_page(&mut self);

    /// Extract a passive snapshot from the prepared strict-CSP page.
    fn capture_csp_safe_snapshot(&mut self) -> CspSnapshotObservation;

    /// Exercise element, shadow-budget, and byte caps on snapshot extraction.
    fn capture_with_truncation_caps(&mut self) -> TruncationObservation;

    /// Prepare a page with stacked interactive controls and run a live hit-test probe.
    fn run_hit_test_probe(&mut self) -> HitTestObservation;

    /// Mount presentation overlay markers, capture a snapshot, and clear the overlay.
    fn exercise_presentation_overlay(
        &mut self,
        markers: &[OverlayFindingMarker],
        config: &OverlayConfig,
    ) -> OverlayObservation;

    /// Exercise bounded offscreen session serialization, parking, and disconnect cleanup.
    fn exercise_offscreen_session(
        &mut self,
        config: &OffscreenSessionConfig,
        session_id: &str,
        tab_id: u64,
    ) -> OffscreenSessionObservation;

    /// Exercise variant loop stepping, diff calculation, and baseline immutability.
    fn exercise_variant_loop(&mut self, expected_variants: usize) -> VariantLoopObservation;

    /// Capture viewport, clip, full-page, stitched, and element screenshots plus corrupt PNG checks.
    fn capture_screenshot_suite(
        &mut self,
        clip_rect: Rect,
        element_selector: &str,
        missing_selector: &str,
        limits: &ScreenshotLimits,
    ) -> ScreenshotSuiteObservation;
}
