//! WHY: Servers and bundler-less deployments need both runtime files without an
//! asset pipeline — embedding keeps the served JS in lockstep with the crates that
//! speak its ABI (feature 00, Part B).
//!
//! WHAT: The DOM-layer runtime (`foundation-wasm-ui.js`) as a compile-time string,
//! plus a re-export of the core runtime from `foundation_wasm`, behind the
//! `embedded-js` feature.
//!
//! HOW: `include_str!` from `runtimes/` at build time; the feature forwards to
//! `foundation_wasm/embedded-js` so one flag embeds the pair.

/// The single-file DOM runtime (`runtimes/foundation-wasm-ui.js`): frame
/// applicator, event dispatcher, `DomHeap` + the `domAbi` import fragment.
/// Self-contained — serve alongside [`FOUNDATION_WASM_JS`].
pub const FOUNDATION_WASM_UI_JS: &str = include_str!("../runtimes/foundation-wasm-ui.js");

/// The generated `FlatBuffers` wire bindings and their JavaScript runtime.
pub const FOUNDATION_UI_WIRE_JS: &str = include_str!("../runtimes/foundation-ui-wire.js");

/// The generated JavaScript tables for the wire vocabulary.
pub const FOUNDATION_UI_VOCAB_JS: &str = include_str!("../runtimes/foundation-ui-vocab.js");

/// Read message frames and apply their operations to the document.
pub const FOUNDATION_UI_FRAMES_JS: &str = include_str!("../runtimes/foundation-ui-frames.js");

/// Dispatch browser actions to local and remote hosts.
pub const FOUNDATION_UI_ACTIONS_JS: &str = include_str!("../runtimes/foundation-ui-actions.js");

/// Bind frame streams to their mount elements and resume interrupted delivery.
pub const FOUNDATION_UI_RECOVERY_JS: &str = include_str!("../runtimes/foundation-ui-recovery.js");

/// Bind frame streams to their receiving elements.
pub const FOUNDATION_UI_LIVE_JS: &str = include_str!("../runtimes/foundation-ui-live.js");

/// Install and remove shared and browser behaviours.
pub const FOUNDATION_UI_BEHAVIOURS_JS: &str =
    include_str!("../runtimes/foundation-ui-behaviours.js");

/// The injected test helper (`runtimes/primal-test.js`, spec-43 §6): defines
/// `window.__primalTest` with `waitForReactive` + `batchLayout` over the runtime's
/// frame instrument. Self-contained (no imports) so a driver can inject it on any
/// page. Used by the `foundation_browser` test harness.
pub const PRIMAL_TEST_JS: &str = include_str!("../runtimes/primal-test.js");

/// Platform scheme workaround for Android: catches `ewe://`, `foundation://`,
/// `platform://` link clicks and redirects to `http://{scheme}.localhost/...`.
/// wry's `shouldInterceptRequest` hooks these HTTP URLs and routes them to
/// the registered custom protocol handler. Desktop engines natively support
/// custom schemes — this is a no-op there.
pub const PLATFORM_SCHEME_INTERCEPTOR_JS: &str =
    include_str!("../runtimes/platform-scheme-interceptor.js");

/// The core ABI runtime, re-exported so consumers embed the set from one place.
pub use foundation_wasm::embedded::FOUNDATION_WASM_JS;

/// Portable capability invocation bridge (`runtimes/capability-bridge.js`, F23):
/// provides `window.invokeCapability(name, action, payload)` that routes through
/// Tauri (`__ewe_capabilities`), browser (direct WASM bridge), or Deno.
/// Injected by F24 `ScriptInjector` alongside the other platform runtimes.
pub const CAPABILITY_BRIDGE_JS: &str = include_str!("../runtimes/capability-bridge.js");

/// Floating navigation toolbar (`runtimes/floating-nav.js`, F29 Stage 4):
/// Renders a bottom-positioned toolbar with back, home, app-switcher, and
/// refresh buttons. Styled via CSS — no native bridge. Auto-hides on scroll.
/// Injected by F24 `ScriptInjector`.
pub const FLOATING_NAV_JS: &str = include_str!("../runtimes/floating-nav.js");

/// Stack viewport (`runtimes/stack-viewport.js`, F35):
/// Screenshot-swap overlay for single-WebView navigation (mobile/desktop).
/// Provides `window.__eweViewport.captureScreenshot()`, `showOverlay()`,
/// and `hideOverlay()` for instant back-navigation with screenshot flash.
/// Injected by F24 `ScriptInjector`.
pub const STACK_VIEWPORT_JS: &str = include_str!("../runtimes/stack-viewport.js");

/// Shared browser connection manager.
pub const FOUNDATION_UI_CONNECTIONS_JS: &str =
    include_str!("../runtimes/foundation-ui-connections.js");

/// The browser measurements for text, bounds, and element identity.
pub const FOUNDATION_UI_OBSERVATION_JS: &str = include_str!("../runtimes/foundation-ui-stats.js");

/// The optional inspection modules used by the browser tooling bundle.
pub const INSPECTION_TOOL_MODULES: &[(&str, &str)] = &[
    (
        "inspection/body-copy.js",
        include_str!("../runtimes/inspection/body-copy.js"),
    ),
    (
        "foundation-inspect-tools.js",
        include_str!("../runtimes/foundation-inspect-tools.js"),
    ),
    (
        "inspection/browser-facts.js",
        include_str!("../runtimes/inspection/browser-facts.js"),
    ),
    (
        "inspection/mockup.js",
        include_str!("../runtimes/inspection/mockup.js"),
    ),
    (
        "inspection/runner.js",
        include_str!("../runtimes/inspection/runner.js"),
    ),
    (
        "inspection/skipped-heading.js",
        include_str!("../runtimes/inspection/skipped-heading.js"),
    ),
];

/// The bootstrap module that loads and installs the user interface runtime.
pub const FOUNDATION_UI_BOOTSTRAP_JS: &str = include_str!("../runtimes/foundation-ui-bootstrap.js");

/// The browser user interface runtime files and their contents.
///
/// Serve these files at one path so their relative imports resolve.
pub const BROWSER_MODULES: &[(&str, &str)] = &[
    ("foundation-wasm-ui.js", FOUNDATION_WASM_UI_JS),
    ("foundation-ui-actions.js", FOUNDATION_UI_ACTIONS_JS),
    ("foundation-ui-behaviours.js", FOUNDATION_UI_BEHAVIOURS_JS),
    ("foundation-ui-bootstrap.js", FOUNDATION_UI_BOOTSTRAP_JS),
    ("foundation-ui-connections.js", FOUNDATION_UI_CONNECTIONS_JS),
    ("foundation-ui-frames.js", FOUNDATION_UI_FRAMES_JS),
    ("foundation-ui-live.js", FOUNDATION_UI_LIVE_JS),
    ("foundation-ui-recovery.js", FOUNDATION_UI_RECOVERY_JS),
    ("foundation-ui-vocab.js", FOUNDATION_UI_VOCAB_JS),
    ("foundation-ui-wire.js", FOUNDATION_UI_WIRE_JS),
    (
        "platform-scheme-interceptor.js",
        PLATFORM_SCHEME_INTERCEPTOR_JS,
    ),
];
