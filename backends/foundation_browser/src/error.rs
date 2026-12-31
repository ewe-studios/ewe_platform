//! # Errors (spec-43 phase 1 §7)
//!
//! WHY: A browser driver fails in a handful of distinct, actionable ways —
//! the browser isn't installed, the launch/connect failed, the protocol
//! returned an error, an operation timed out, a selector/assertion didn't hold.
//! Each maps to a clear message the test author can act on.
//!
//! WHAT: [`BrowserError`] (the variants) + [`Result`] alias.
//!
//! HOW: `derive_more` for `Display`/`Error`/`From`; the
//! [`BrowserError::BrowserNotInstalled`] variant carries the `mise` task to run.

use derive_more::derive::{Display, Error, From};

/// The result type used throughout the driver.
pub type Result<T> = core::result::Result<T, BrowserError>;

/// A browser-driver error.
#[derive(Debug, Display, Error, From)]
pub enum BrowserError {
    /// Failed to connect the JSON-RPC WebSocket to the browser.
    #[display("failed to connect to the browser debugging socket: {_0}")]
    #[from(ignore)]
    Connect(#[error(not(source))] String),

    /// Failed to launch the browser process.
    #[display("failed to launch the browser: {_0}")]
    #[from(ignore)]
    Launch(#[error(not(source))] String),

    /// The browser binary was not found.
    #[display(
        "browser '{binary}' not found — searched {searched:?}. Install it with `{mise_task}` or set its *_BIN env var"
    )]
    BrowserNotInstalled {
        /// The binary we looked for (e.g. `chromium`).
        binary: String,
        /// The `mise` task that installs it.
        mise_task: String,
        /// Every location searched, in order.
        searched: Vec<std::path::PathBuf>,
    },

    /// The browser returned a protocol-level error for a command.
    #[display("protocol error {code}: {message}")]
    Protocol {
        /// CDP error code.
        code: i64,
        /// CDP error message.
        message: String,
    },

    /// The selected browser cannot perform the operation.
    #[display("{browser} does not support {operation}")]
    Unsupported {
        /// Browser name.
        browser: &'static str,
        /// Requested operation.
        operation: &'static str,
    },

    /// An operation exceeded its deadline.
    #[display("operation '{op}' timed out after {after_ms}ms")]
    Timeout {
        /// The operation that timed out.
        op: String,
        /// The elapsed budget in milliseconds.
        after_ms: u64,
    },

    /// The page renderer stopped responding to liveness probes beyond `page_silent_after`.
    #[display("renderer hung during '{op}' (page silent for {silent_for_ms}ms)")]
    #[from(ignore)]
    HungRenderer {
        /// The operation in flight when the renderer stopped responding.
        op: String,
        /// Configured silence threshold in milliseconds.
        silent_for_ms: u64,
    },

    /// The protocol connection ended, so the command can never be answered.
    #[display("connection lost: {reason}")]
    #[from(ignore)]
    ConnectionLost {
        /// The reason the reader stopped, or the last frame error.
        reason: String,
    },

    /// A selector matched no element.
    #[display("selector matched no element: {_0}")]
    #[from(ignore)]
    SelectorNotFound(#[error(not(source))] String),

    /// An assertion did not hold.
    #[display("assertion failed for `{selector}`: expected {expected}, got {actual}")]
    Assertion {
        /// The locator selector.
        selector: String,
        /// What was expected.
        expected: String,
        /// What was observed.
        actual: String,
    },

    /// A click target is hidden or covered by another element at the click point.
    #[display("element `{selector}` at ({x:.1}, {y:.1}) is obstructed by `{obstructed_by}`")]
    Obstructed {
        /// The target locator selector.
        selector: String,
        /// The click X coordinate in CSS pixels.
        x: f64,
        /// The click Y coordinate in CSS pixels.
        y: f64,
        /// A concise descriptor of the obstructing element or visibility failure.
        obstructed_by: String,
    },

    /// The page layout shifted during screenshot capture across all allowed retries.
    #[display("screenshot layout shifted across {attempts} attempt(s): {reason}")]
    UnstableScreenshot {
        /// Number of capture attempts made.
        attempts: u32,
        /// Description of the layout or revision drift.
        reason: String,
    },

    /// All slots in the single-occupancy browser pool are busy until the acquire timeout.
    #[display("browser pool exhausted ({max_browsers} active browser(s)) after {after_ms}ms")]
    PoolExhausted {
        /// Configured maximum pooled browsers.
        max_browsers: usize,
        /// Elapsed wait time in milliseconds.
        after_ms: u64,
    },

    /// An I/O error (process spawn, file write, …).
    #[display("io error: {_0}")]
    Io(std::io::Error),

    /// A JSON (de)serialization error.
    #[display("json error: {_0}")]
    Json(serde_json::Error),
}
