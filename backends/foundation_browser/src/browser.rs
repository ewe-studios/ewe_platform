//! # `BrowserDriver` + Page (spec-43 §5)
//!
//! WHY: The public entrypoint — launch a browser, open a page, drive it from
//! Rust. Owns the process + engine as RAII so teardown is deterministic.
//!
//! WHAT: [`BrowserDriver`] (process + JSON-RPC engine) and [`Page`] (a backend
//! session: `goto`, `eval`, `screenshot`, and — via `locator` — element ops).
//!
//! HOW: `launch` spawns the browser ([`crate::supervisor`]) and connects the
//! engine ([`crate::jsonrpc`]); `new_page` builds the protocol [`Backend`] —
//! CDP (Chromium) or `BiDi` (Firefox) — behind one `Page` API.

use std::path::{Path, PathBuf};
use std::time::Duration;

use foundation_context::Ctx;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::backend::Backend;
use crate::bidi::backend::BiDiBackend;
use crate::cdp::backend::CdpBackend;
use crate::cdp::launch::{Browser, LaunchConfig};
use crate::error::{BrowserError, Result};
use crate::jsonrpc::{RpcEngine, RpcEngineConfig};
use crate::pause::{pause, WaitConfig};
use crate::supervisor::BrowserProcess;

/// The context a driver reads: an owned [`Ctx`], or a borrow from the host.
///
/// A launch with a [`LaunchConfig`] owns its `Ctx`; the testbed browser runner
/// already holds a `&Ctx`, so it borrows that same instance.
enum CtxSource<'a> {
    Shared(Ctx),
    Borrowed(&'a Ctx),
}

impl CtxSource<'_> {
    fn ctx_ref(&self) -> &Ctx {
        match self {
            Self::Shared(ctx) => ctx,
            Self::Borrowed(ctx) => ctx,
        }
    }
}

/// Measurements from one named element in a browser document.
#[derive(Debug, Deserialize)]
pub struct ElementObservation {
    /// The text in this element.
    pub text: String,
    /// Bounds in viewport pixels.
    pub bounds: crate::Rect,
    /// An identity token scoped to this document and runtime instance.
    pub identity: u64,
}

/// Measurements from a single browser document.
#[derive(Debug, Deserialize)]
pub struct DocumentObservation {
    /// The time origin of the observed document.
    pub document: String,
    /// One result per selector, in the same order as the request.
    pub elements: Vec<Option<ElementObservation>>,
}

/// A launched browser: the process + the JSON-RPC engine over its socket.
///
/// Drop order (fields, declaration order): `engine` (close socket / stop reader)
/// then `process` (kill + remove profile) — i.e. session before process.
pub struct BrowserDriver<'a> {
    engine: RpcEngine,
    browser: Browser,
    navigate_timeout: Duration,
    ctx: CtxSource<'a>,
    #[allow(dead_code)] // held for its Drop (kills the process)
    process: BrowserProcess,
}

impl BrowserDriver<'static> {
    /// Launch a browser and connect the driver.
    ///
    /// # Errors
    /// [`BrowserError`] if the browser is missing, the launch fails, or the
    /// CDP/BiDi socket can't be reached.
    ///
    ///
    /// # Errors
    /// [`BrowserError::Launch`] if `config` has no context. Call
    /// [`LaunchConfig::ctx`] first.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "public API takes LaunchConfig by value; a reference would break every caller"
    )]
    pub fn launch(config: LaunchConfig) -> Result<Self> {
        let ctx = config.ctx.clone().ok_or_else(|| {
            BrowserError::Launch("LaunchConfig has no Ctx: call .ctx(ctx) before launch".into())
        })?;
        Self::launch_inner(&config, CtxSource::Shared(ctx))
    }
}

impl<'a> BrowserDriver<'a> {
    /// Launch a browser and connect the driver, borrowing `ctx`.
    ///
    /// Use this when the caller already holds a `&Ctx`, so no second
    /// context enters the launch path.
    ///
    /// # Errors
    /// [`BrowserError`] if the browser is missing, the launch fails, or the
    /// CDP/BiDi socket can't be reached.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "public API takes LaunchConfig by value; a reference would break every caller"
    )]
    pub fn launch_borrowed(config: LaunchConfig, ctx: &'a Ctx) -> Result<Self> {
        Self::launch_inner(&config, CtxSource::Borrowed(ctx))
    }

    fn launch_inner(config: &LaunchConfig, ctx: CtxSource<'a>) -> Result<Self> {
        let browser = config.browser;
        let process = BrowserProcess::launch(config, ctx.ctx_ref())?;
        // Firefox's remote agent takes a beat to start listening; CDP's endpoint
        // is ready as soon as DevToolsActivePort appears, so one shot suffices.
        let engine = connect_with_retry(
            process.ws_url(),
            browser,
            &config.wait,
            ctx.ctx_ref(),
            &config.engine,
        )?;
        // BiDi is connection-scoped: open the session once, up front.
        if browser == Browser::Firefox {
            crate::bidi::new_session(&engine)?;
        }
        Ok(Self {
            engine,
            browser,
            navigate_timeout: config.navigate_timeout,
            ctx,
            process,
        })
    }

    /// Open a fresh page (a CDP target session, or a `BiDi` browsing context).
    ///
    /// # Errors
    /// Protocol errors during session/context setup.
    pub fn new_page(&self) -> Result<Page<'_>> {
        let backend: Box<dyn Backend + '_> = match self.browser {
            Browser::Chromium => Box::new(CdpBackend::attach(
                &self.engine,
                self.ctx.ctx_ref(),
                self.navigate_timeout,
            )?),
            Browser::Firefox => Box::new(BiDiBackend::create(&self.engine)?),
        };
        Ok(Page {
            backend,
            ctx: self.ctx.ctx_ref(),
        })
    }
}

/// Connect the engine, retrying briefly (Firefox needs a moment to listen).
///
/// The retry deadline and the pause between attempts follow the `ctx` clock.
///
/// # Errors
/// The last connect error when the deadline passes.
#[doc(hidden)]
pub fn connect_with_retry(
    ws_url: &str,
    browser: Browser,
    wait: &WaitConfig,
    ctx: &Ctx,
    config: &RpcEngineConfig,
) -> Result<RpcEngine> {
    if browser == Browser::Chromium {
        return RpcEngine::connect(ws_url, *config);
    }
    let deadline = ctx.clock().now() + Duration::from_secs(20);
    loop {
        match RpcEngine::connect(ws_url, *config) {
            Ok(engine) => return Ok(engine),
            Err(e) if ctx.clock().now() >= deadline => return Err(e),
            Err(_) => pause(ctx, wait.poll_interval, wait),
        }
    }
}

/// A browser page (one CDP target session or `BiDi` browsing context).
pub struct Page<'d> {
    backend: Box<dyn Backend + 'd>,
    ctx: &'d Ctx,
}

impl Page<'_> {
    /// The protocol backend — used by [`crate::locator`] for trusted input.
    pub(crate) fn backend(&self) -> &dyn Backend {
        self.backend.as_ref()
    }

    /// Select a form and restrict its control locators to that form.
    #[must_use]
    pub fn form(&self, selector: impl Into<String>) -> crate::web::Form<'_> {
        crate::web::Form {
            page: self,
            selector: selector.into(),
        }
    }

    /// Poll an observation with the page clock and timer.
    ///
    /// # Errors
    /// Returns the first observation error or a timeout.
    pub async fn wait_for_observation<T>(
        &self,
        description: &str,
        timeout: Duration,
        interval: Duration,
        mut observe: impl FnMut() -> Result<Option<T>>,
    ) -> Result<T> {
        let clock = self.ctx.clock();
        let timer = self
            .ctx
            .require_env()
            .map_err(std::io::Error::other)?
            .timer()
            .ok_or_else(|| std::io::Error::other(foundation_context::TimerError::Missing))?;
        let start = clock.now();
        loop {
            if let Some(value) = observe()? {
                return Ok(value);
            }
            let now = clock.now();
            let elapsed = now.saturating_duration_since(start);
            if elapsed >= timeout || interval.is_zero() {
                return Err(BrowserError::Timeout {
                    op: description.to_owned(),
                    after_ms: timeout.as_millis().try_into().unwrap_or(u64::MAX),
                });
            }
            let deadline = now
                .checked_add(interval.min(timeout.saturating_sub(elapsed)))
                .ok_or_else(|| std::io::Error::other("Invalid browser observation interval"))?;
            timer.sleep_until(self.ctx.clone(), deadline).await;
        }
    }

    /// A [`Locator`](crate::locator::Locator) for `selector`.
    #[must_use]
    pub fn locator<'s>(&'s self, selector: &str) -> crate::locator::Locator<'s> {
        crate::locator::Locator::new(self, selector, self.ctx)
    }

    /// Navigate to `url` and wait for load to complete.
    ///
    /// # Errors
    /// Protocol error or a load timeout.
    pub fn goto(&self, url: &str) -> Result<()> {
        self.backend.navigate(url)
    }

    /// Evaluate a JS expression in the page and return its value (escape hatch).
    ///
    /// # Errors
    /// Protocol error, or a thrown exception surfaced as [`BrowserError::Protocol`].
    pub fn eval(&self, expression: &str) -> Result<Value> {
        self.backend.evaluate(expression)
    }

    /// Run the user action that opens a file input chooser and select the given paths.
    ///
    /// Supply absolute paths without parent components. Use a directory path for a directory input.
    /// The timeout bounds the wait for the chooser to open.
    ///
    /// # Errors
    /// Returns a callback, path, protocol, timeout, or unsupported-operation error.
    pub fn choose_files(
        &self,
        paths: &[PathBuf],
        timeout: Duration,
        mut open: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        self.backend.choose_files(paths, timeout, &mut open)
    }

    /// Read element text, bounds, and identity from the Ewe browser runtime.
    ///
    /// # Errors
    /// The runtime is unavailable, a selector is invalid, or the result is invalid.
    pub fn observe_elements(&self, selectors: &[&str]) -> Result<DocumentObservation> {
        let selectors = json!(selectors);
        let value = self.eval(&format!(
            "FoundationUiObservation.observeElements({selectors})"
        ))?;
        Ok(serde_json::from_value(value)?)
    }

    /// Wait for a named element to expose text different from `previous`.
    ///
    /// A change that has already arrived also satisfies this check.
    ///
    /// # Errors
    /// A protocol error or an expired wait budget.
    pub fn wait_for_text_change(
        &self,
        selector: &str,
        previous: &str,
        timeout: Duration,
    ) -> Result<String> {
        let timeout_ms = timeout.as_millis().try_into().unwrap_or(u64::MAX);
        let selector = json!(selector);
        let previous = json!(previous);
        let value = self.eval(&format!(
            "FoundationUiObservation.waitForTextChange({selector}, {previous}, {{timeoutMs: {timeout_ms}}})"
        ))?;
        serde_json::from_value::<Option<String>>(value)?.ok_or_else(|| BrowserError::Timeout {
            op: format!("wait for text change in {selector}"),
            after_ms: timeout_ms,
        })
    }

    /// Capture a PNG screenshot to `path`.
    ///
    /// # Errors
    /// Protocol error, or an IO error writing the file.
    pub fn screenshot(&self, path: impl AsRef<Path>) -> Result<()> {
        let bytes = self.backend.screenshot_png()?;
        if let Some(parent) = path.as_ref().parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, bytes)?;
        Ok(())
    }

    /// Wait until the server-driven DOM has SETTLED — no applied frame for
    /// `quiet_ms` — or `timeout_ms` elapses. Reads the runtime's always-on frame
    /// instrument (`globalThis.__primalFrames`, bumped by `Patcher.route`), so it
    /// needs no in-page helper. Returns `true` if it settled, `false` on timeout.
    ///
    /// # Errors
    /// Protocol error from the evaluate call.
    pub fn wait_for_reactive(&self, quiet_ms: u64, timeout_ms: u64) -> Result<bool> {
        let step = quiet_ms.clamp(1, 25);
        let expr = format!(
            "(async () => {{ const t=()=>performance.now(); const start=t(); \
             for(;;) {{ const f=globalThis.__primalFrames; \
             if (f && t()-f.at >= {quiet_ms}) return true; \
             if (t()-start > {timeout_ms}) return false; \
             await new Promise(r=>setTimeout(r,{step})); }} }})()"
        );
        Ok(self.eval(&expr)?.as_bool().unwrap_or(false))
    }

    /// Read the bounding boxes of many selectors in ONE layout pass. Returns a
    /// JSON object `{ selector: {x,y,width,height} | null }`.
    ///
    /// # Errors
    /// Protocol error from the evaluate call.
    pub fn bounding_boxes(&self, selectors: &[&str]) -> Result<Value> {
        let list = serde_json::to_string(selectors).unwrap_or_else(|_| "[]".into());
        let expr = format!(
            "Object.fromEntries({list}.map(s => {{ const el=document.querySelector(s); \
             if(!el) return [s,null]; const r=el.getBoundingClientRect(); \
             return [s,{{x:r.x,y:r.y,width:r.width,height:r.height}}]; }}))"
        );
        self.eval(&expr)
    }
}
