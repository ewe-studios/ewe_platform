//! WHY: Hosts need the browser JavaScript (JS) runtimes without an asset
//! pipeline. Embedding the files keeps each host in step with the crate that
//! speaks the runtime interface.
//!
//! WHAT: The Document Object Model (DOM) layer runtime, its modules, the
//! tooling sources, and the browser bundle files. A host reads a file by name
//! through [`Embedded`], or uses the named constants for compile-time access.
//!
//! HOW: [`Embedded`] derives `EmbedDirectoryAs` over `runtimes/`. A debug build
//! reads the files from disk. A release build embeds the bytes in the binary.

use foundation_macros::EmbedDirectoryAs;

/// The directory traits that [`Embedded`] implements.
///
/// Import [`DirectoryData`] to call `read_utf8_for` and the other data methods.
pub use foundation_nostd::embeddable::{DirectoryData, EmbeddableDirectory};

/// The browser runtime files in `runtimes/`.
///
/// Read a file by name with `read_utf8_for` from [`DirectoryData`].
#[derive(EmbedDirectoryAs, Default)]
#[source = "$CRATE/runtimes/"]
pub struct Embedded;

/// The absolute path to the `runtimes/` directory at compile time.
///
/// Build tooling uses this path to copy or bundle the sources.
pub const RUNTIMES_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/runtimes");

/// The core application binary interface (ABI) runtime, re-exported from
/// `foundation_wasm`.
pub use foundation_wasm::embedded::FOUNDATION_WASM_JS;

/// The single-file DOM runtime: frame applicator, event dispatcher, `DomHeap`,
/// and the `domAbi` import fragment. It is self-contained. Serve it with
/// [`FOUNDATION_WASM_JS`].
pub const FOUNDATION_WASM_UI_JS: &str = include_str!("../runtimes/foundation-wasm-ui.js");

/// The generated `FlatBuffers` wire bindings and their JavaScript runtime.
pub const FOUNDATION_UI_WIRE_JS: &str = include_str!("../runtimes/foundation-ui-wire.js");

/// The generated JavaScript tables for the wire vocabulary.
pub const FOUNDATION_UI_VOCAB_JS: &str = include_str!("../runtimes/foundation-ui-vocab.js");

/// Reads message frames and applies their operations to the document.
pub const FOUNDATION_UI_FRAMES_JS: &str = include_str!("../runtimes/foundation-ui-frames.js");

/// Renders interactive chart surfaces, tooltips, grids, gradients, and entrance animations.
pub const FOUNDATION_UI_CHARTS_JS: &str = include_str!("../runtimes/foundation-ui-charts.js");

/// Dispatches browser actions to local and remote hosts.
pub const FOUNDATION_UI_ACTIONS_JS: &str = include_str!("../runtimes/foundation-ui-actions.js");

/// Binds frame streams to their mount elements and resumes interrupted delivery.
pub const FOUNDATION_UI_RECOVERY_JS: &str = include_str!("../runtimes/foundation-ui-recovery.js");

/// Binds frame streams to their receiving elements.
pub const FOUNDATION_UI_LIVE_JS: &str = include_str!("../runtimes/foundation-ui-live.js");

/// Installs and removes shared and browser behaviours.
pub const FOUNDATION_UI_BEHAVIOURS_JS: &str =
    include_str!("../runtimes/foundation-ui-behaviours.js");

/// The injected test helper. It defines `window.__primalTest` with
/// `waitForReactive` and `batchLayout` over the runtime frame instrument. It
/// has no imports, so a driver can inject it on any page.
pub const PRIMAL_TEST_JS: &str = include_str!("../runtimes/primal-test.js");

/// The platform scheme workaround for Android. It catches `ewe://`,
/// `foundation://`, and `platform://` link clicks, then redirects them to
/// `http://{scheme}.localhost/...`. Desktop engines support custom schemes.
pub const PLATFORM_SCHEME_INTERCEPTOR_JS: &str =
    include_str!("../runtimes/platform-scheme-interceptor.js");

/// The portable capability invocation bridge. It provides
/// `window.invokeCapability(name, action, payload)` for Tauri, browser, and Deno
/// hosts.
pub const CAPABILITY_BRIDGE_JS: &str = include_str!("../runtimes/capability-bridge.js");

/// The floating navigation toolbar. It renders back, home, app-switcher, and
/// refresh buttons. It uses Cascading Style Sheets (CSS) only and hides on
/// scroll.
pub const FLOATING_NAV_JS: &str = include_str!("../runtimes/floating-nav.js");

/// The stack viewport overlay for single-WebView navigation. It provides
/// `window.__eweViewport` with `captureScreenshot`, `showOverlay`, and
/// `hideOverlay`.
pub const STACK_VIEWPORT_JS: &str = include_str!("../runtimes/stack-viewport.js");

/// The shared browser connection manager.
pub const FOUNDATION_UI_CONNECTIONS_JS: &str =
    include_str!("../runtimes/foundation-ui-connections.js");

/// The browser measurements for text, bounds, and element identity.
pub const FOUNDATION_UI_OBSERVATION_JS: &str = include_str!("../runtimes/foundation-ui-stats.js");

/// The bootstrap module that loads and installs the user interface runtime.
pub const FOUNDATION_UI_BOOTSTRAP_JS: &str = include_str!("../runtimes/foundation-ui-bootstrap.js");

/// The application entry for the generated runtime bundle.
pub const RUNTIME_ENTRY_JS: &str = include_str!("../runtimes/runtime-entry.js");

/// The entry for the tooling bundle. It loads the application entry and the
/// tooling entry.
pub const TOOLS_ENTRY_JS: &str = include_str!("../runtimes/tools-entry.js");

/// The entry for the optional inspection and test helpers.
pub const TOOLING_ENTRY_JS: &str = include_str!("../runtimes/tooling-entry.js");

/// The optional inspection modules that the browser tooling bundle uses.
pub const INSPECTION_TOOL_MODULES: &[(&str, &str)] = &[
    (
        "inspection/body-copy.js",
        foundation_inspect::embedded::BODY_COPY_JS,
    ),
    (
        "foundation-inspect-tools.js",
        include_str!("../runtimes/foundation-inspect-tools.js"),
    ),
    (
        "inspection/browser-facts.js",
        foundation_inspect::embedded::BROWSER_FACTS_JS,
    ),
    (
        "inspection/mockup.js",
        foundation_inspect::embedded::MOCKUP_JS,
    ),
    (
        "inspection/runner.js",
        foundation_inspect::embedded::RUNNER_JS,
    ),
    (
        "inspection/skipped-heading.js",
        foundation_inspect::embedded::SKIPPED_HEADING_JS,
    ),
];

/// The browser user interface runtime files and their contents.
///
/// Serve these files at one path so their relative imports resolve.
pub const BROWSER_MODULES: &[(&str, &str)] = &[
    ("foundation-wasm-ui.js", FOUNDATION_WASM_UI_JS),
    ("foundation-ui-actions.js", FOUNDATION_UI_ACTIONS_JS),
    ("foundation-ui-behaviours.js", FOUNDATION_UI_BEHAVIOURS_JS),
    ("foundation-ui-bootstrap.js", FOUNDATION_UI_BOOTSTRAP_JS),
    ("foundation-ui-charts.js", FOUNDATION_UI_CHARTS_JS),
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
