//! Launch and observe a Foundation application in a browser.
//!
//! The production runtime and the tooling runtime serve the same application
//! view. A page is ready when the application root is visible, exactly one
//! runtime script is loaded, and the runtime's observation bridge matches the
//! selected runtime.

use std::{path::Path, time::Duration};

use foundation_context::Ctx;
use serde_json::json;

use crate::{BrowserDriver, BrowserError, DocumentObservation, LaunchConfig, Page, Result};

/// The Foundation browser runtime that serves an application.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Runtime {
    /// The production runtime, `bundle.js`.
    Production,
    /// The tooling runtime, `bundle.tools.js`.
    Tools,
}

impl Runtime {
    /// Return the served file name.
    #[must_use]
    pub const fn file(self) -> &'static str {
        match self {
            Self::Production => "bundle.js",
            Self::Tools => "bundle.tools.js",
        }
    }

    /// Return whether this runtime supplies the tooling bridge.
    #[must_use]
    pub const fn is_tools(self) -> bool {
        matches!(self, Self::Tools)
    }
}

/// Launch a browser for a Foundation application test.
///
/// # Errors
/// The browser is missing or the launch failed.
pub fn launch(ctx: Ctx) -> Result<BrowserDriver<'static>> {
    BrowserDriver::launch(LaunchConfig::default().ctx(ctx))
}

/// Return the source bytes of a bundled Foundation runtime.
#[must_use]
pub fn runtime_source(runtime: Runtime) -> &'static [u8] {
    match runtime {
        Runtime::Production => include_bytes!("../../foundation_wasm_jsruntime/runtimes/bundle.js"),
        Runtime::Tools => {
            include_bytes!("../../foundation_wasm_jsruntime/runtimes/bundle.tools.js")
        }
    }
}

/// Build the application stylesheet from the theme styles.
///
/// The result supplies the viewport reset, the shared component styles, and the
/// theme-specific declarations.
#[must_use]
pub fn application_stylesheet(theme_css: &str) -> String {
    format!(
        "html,body,#application{{height:100%;margin:0;font-family:system-ui,sans-serif}}
*,*::before,*::after{{box-sizing:border-box}}
{}
{}",
        foundation_ui_wire::vocab::CORE_CSS,
        theme_css,
    )
}

/// A browser page opened on a Foundation application.
pub struct ApplicationPage<'a> {
    page: Page<'a>,
    runtime: Runtime,
}

impl<'a> ApplicationPage<'a> {
    /// Open `url` and wait for the selected runtime to attach.
    ///
    /// # Errors
    /// The page could not open, navigation failed, or the application did not
    /// become ready before the assertion deadline.
    pub fn open(browser: &'a BrowserDriver<'_>, url: &str, runtime: Runtime) -> Result<Self> {
        let page = browser.new_page()?;
        page.goto(url)?;
        wait_for_application(&page, runtime)?;
        Ok(Self { page, runtime })
    }

    /// Return the selected runtime.
    #[must_use]
    pub fn runtime(&self) -> Runtime {
        self.runtime
    }

    /// Return the underlying browser page.
    #[must_use]
    pub fn page(&self) -> &Page<'a> {
        &self.page
    }

    /// Read text, bounds, and identity for the named selectors.
    ///
    /// # Errors
    /// The runtime observation bridge failed or a selector was invalid.
    pub fn observe(&self, selectors: &[&str]) -> Result<DocumentObservation> {
        self.page.observe_elements(selectors)
    }

    /// Wait for a named element to show text different from `previous`.
    ///
    /// # Errors
    /// The selector did not change before the timeout or the protocol failed.
    pub fn wait_for_text_change(
        &self,
        selector: &str,
        previous: &str,
        timeout: Duration,
    ) -> Result<String> {
        self.page.wait_for_text_change(selector, previous, timeout)
    }

    /// Capture a PNG screenshot of the page.
    ///
    /// # Errors
    /// The protocol failed or the file could not be written.
    pub fn screenshot(&self, path: impl AsRef<Path>) -> Result<()> {
        self.page.screenshot(path)
    }
}

/// Wait until the Foundation runtime attaches to a page.
///
/// # Errors
/// The application root is not visible, or the runtime script and observation
/// bridge do not match `runtime`.
pub fn wait_for_application(page: &Page<'_>, runtime: Runtime) -> Result<()> {
    page.locator("#application[data-ready=true]")
        .expect()
        .to_be_visible()?;
    let runtime_requests = page.eval(
        "performance.getEntriesByType('resource').map(entry => new URL(entry.name).pathname).filter(path => path.endsWith('.js')).sort()",
    )?;
    let expected = json!([format!("/app/{}", runtime.file())]);
    if runtime_requests != expected {
        return Err(BrowserError::Assertion {
            selector: "runtime scripts".into(),
            expected: expected.to_string(),
            actual: runtime_requests.to_string(),
        });
    }
    let tooling = page
        .eval("'FoundationUiObservation' in globalThis || '__primalTest' in globalThis")?
        .as_bool();
    if tooling != Some(runtime.is_tools()) {
        return Err(BrowserError::Assertion {
            selector: "observation bridge".into(),
            expected: runtime.is_tools().to_string(),
            actual: format!("{tooling:?}"),
        });
    }
    Ok(())
}
