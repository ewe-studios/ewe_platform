//! # `foundation_browser` — a pure-Rust browser test driver (spec-43)
//!
//! WHY: CDP (Chrome `DevTools` Protocol) and `WebDriver` `BiDi` are just JSON-RPC over
//! a WebSocket. We already own a WebSocket client (`foundation_netio`), so we can
//! speak those protocols DIRECTLY from Rust — no Node, no Playwright binary, no
//! external driver. This lets us drive a real browser from Rust tests and verify
//! the spec-42 UI machinery against real paint, layout, and trusted input.
//!
//! WHAT (phase 1, Chromium/CDP only): [`jsonrpc`] (the protocol-agnostic engine)
//! plus the CDP client, browser supervision, and a `Page`/`Locator` API (added
//! incrementally). Firefox/`BiDi` is a later feature behind the same engine.
//!
//! HOW: One reader thread drains the WebSocket, correlating `id → result` and
//! fanning `method → events`; commands block on a per-request channel. Browser
//! processes + sockets are RAII guards so a test's setup/teardown is
//! deterministic on success, error, or panic (spec-43 phase-1 §0).
//!
//! The browser driver uses the native client transport on Windows.
//! The local HTTP test server, its harness, and `wasm_ui_server` require Unix.

#![allow(clippy::module_name_repetitions)]

pub mod accessibility;
pub(crate) mod backend;
pub(crate) mod bidi;
pub mod browser;
pub mod cdp;
pub mod controls;
pub mod error;
pub mod geometry;
pub mod jsonrpc;
pub mod locator;
pub mod observation;
pub mod overlay_scan;
pub mod pause;
pub mod runtime;
pub mod screenshots;
pub mod snapshot_dom;
pub mod storage;
pub mod supervisor;
#[cfg(unix)]
pub mod test;
pub mod web;

pub use accessibility::{
    extract_dom_metadata, parse_cdp_ax_tree, parse_partial_ax_node,
    verify_dom_node_identity_stable, AccessibilityLimits, AccessibilityNode, AccessibilityState,
    AccessibilityTree, AxStabilityConfig, DomNodeMetadata, PartialAxNode,
};
pub use browser::{
    interpolate_drag_points, BrowserConsoleError, BrowserDialogEvent, BrowserDriver,
    BrowserRequest, BrowserScriptError, CollectionElement, CollectionObservation,
    DocumentObservation, ElementObservation, ImageObservation, Page, RequestRecording,
};
pub use cdp::backend::{
    handle_javascript_dialog_opening, parse_console_api_error, parse_javascript_dialog_event,
    EvalRetryConfig,
};
pub use cdp::context::{BrowserContext, BrowserContextId, TargetGuard};
pub use cdp::fetch::{
    DeferredTicket, FetchConfig, FetchErrorReason, FetchResponse, FetchStage, NetworkInterceptor,
    PausedRequest,
};
pub use cdp::launch::{resolve_browser, Browser, LaunchConfig};
pub use cdp::pool::{BrowserPoolConfig, ChromiumLease, ChromiumPool, PoolKey};
pub use controls::{BrowserClockMode, VirtualClockBridge, VirtualClockConfig};
pub use error::{BrowserError, Result};
pub use geometry::Rect;
pub use jsonrpc::{classify_timeout_or_hung_renderer, RpcEngine, RpcEngineConfig, WireProtocol};
pub use locator::{
    build_reach_step_script, build_wait_for_visible_count_raf_script,
    build_wait_for_visible_raf_script, parse_reach_step_response, ClippingAncestor, Locator,
    LocatorAssertions, ReachConfig, ReachOutcome, ReachStepState, TrustedEventProof,
};
pub use overlay_scan::{
    OffscreenEnvelope, OffscreenMessage, OffscreenSessionConfig, OffscreenSessionManager,
    OffscreenSessionRecord, OffscreenSessionState, OverlayConfig, OverlayFindingMarker,
    OverlayState, VariantDiff, VariantLoop, VariantLoopStatus, VariantRecord,
    OVERLAY_DATA_ATTRIBUTE, OVERLAY_JS,
};
pub use pause::WaitConfig;
pub use screenshots::{
    check_password_overlap, decode_png_dimensions, normalize_clip, PasswordFieldOverlap,
    ScreenshotCapture, ScreenshotLimits, ScreenshotMode,
};
pub use snapshot_dom::{
    parse_snapshot_dom, ProbeHitTestResult, ProbeStylesheetResult, ProbeWordRectsResult,
    SnapshotDom, SnapshotDomLimits, SnapshotElement, SnapshotElementMetrics, SnapshotMediaData,
    SnapshotStats, NATIVES_STASH_JS, SNAPSHOT_PROBE_JS,
};

/// `#[wasm_ui_server]` — boot a server + browser for a test, with deterministic
/// teardown (see the macro docs).
#[cfg(unix)]
pub use foundation_macros::wasm_ui_server;

pub use supervisor::TestBrowserProfile;
