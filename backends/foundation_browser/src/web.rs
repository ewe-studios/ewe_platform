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

/// Return whether local browser tests must open a visible window.
///
/// Set `PRIMAL_TEST_HEADFUL=1` to use the active display. Set it to `0` or leave it unset for headless tests.
#[must_use]
pub fn is_headful() -> bool {
    std::env::var_os("PRIMAL_TEST_HEADFUL").is_some_and(|value| value == "1")
}

/// Launch a browser for a Foundation application test.
///
/// # Errors
/// The browser is missing or the launch failed.
pub fn launch(ctx: Ctx) -> Result<BrowserDriver<'static>> {
    BrowserDriver::launch(LaunchConfig::default().ctx(ctx).headless(!is_headful()))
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

/// The current value, border color, and control positions in a visible form.
#[derive(Debug, serde::Deserialize)]
pub struct FormObservation {
    /// Text in the input.
    pub value: String,
    /// Computed color of the top border.
    pub border: String,
    /// Bottom edge of the input in browser coordinates.
    pub field_bottom: f64,
    /// Top edge of the button in browser coordinates.
    pub button_top: f64,
}

impl FormObservation {
    /// Return the classification for the measured border color.
    #[must_use]
    pub fn classify_border<T: Copy>(&self, colors: &[(T, &str)]) -> Option<T> {
        colors
            .iter()
            .find(|(_, color)| self.border == *color)
            .map(|(state, _)| *state)
    }
}

/// A CSS selector that restricts control operations to one form on a page.
pub struct Form<'page> {
    pub(crate) page: &'page Page<'page>,
    pub(crate) selector: String,
}

impl Form<'_> {
    /// Locate a descendant control within the form.
    #[must_use]
    pub fn control(&self, selector: &str) -> crate::locator::Locator<'_> {
        self.page
            .locator(&format!(":is({}) :is({selector})", self.selector))
    }

    /// Measure a visible field and button in one browser evaluation.
    ///
    /// # Errors
    /// Returns selector, measurement, or protocol errors.
    pub fn observe(&self, field: &str, button: &str) -> Result<FormObservation> {
        let form = &self.selector;
        let selectors = json!([form, field, button]);
        let value = self.page.eval(&format!(
            "(([root, field, button]) => {{
            const form = document.querySelector(root);
            const input = form?.querySelector(field);
            const submit = form?.querySelector(button);
            if (!input?.getClientRects().length || !submit?.getClientRects().length) return null;
            return {{value: input.value, border: getComputedStyle(input).borderTopColor,
                field_bottom: input.getBoundingClientRect().bottom,
                button_top: submit.getBoundingClientRect().top}};
        }})({selectors})"
        ))?;
        if value.is_null() {
            return Err(BrowserError::SelectorNotFound(format!(
                "{form} ({field}, {button})"
            )));
        }
        Ok(serde_json::from_value(value)?)
    }
}

/// Read the text of a visible element. An absent or hidden element has no text.
///
/// # Errors
/// Returns a selector or protocol error.
pub fn visible_text(page: &Page<'_>, selector: &str) -> Result<Option<String>> {
    let selector = json!(selector);
    Ok(serde_json::from_value(page.eval(&format!(
        "(s => {{ const e = document.querySelector(s); return e?.getClientRects().length ? e.textContent : null; }})({selector})"
    ))?)?)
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

/// Return whether the Foundation observation tools are available on the page.
///
/// # Errors
/// The browser fails to report the document state.
pub fn has_observation_tools(page: &Page<'_>) -> Result<bool> {
    Ok(serde_json::from_value(
        page.eval("Boolean(globalThis.FoundationUiObservation)")?,
    )?)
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
    check_script_requests(page, &[&format!("/app/{}", runtime.file())])?;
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

/// Check the requested script paths. The order of the requests is immaterial.
///
/// # Errors
/// Returns a browser error or a mismatch between observed and expected paths.
pub fn check_script_requests(page: &Page<'_>, paths: &[&str]) -> Result<()> {
    let actual = page.eval(
        "performance.getEntriesByType('resource').map(entry => new URL(entry.name).pathname).filter(path => path.endsWith('.js')).sort()",
    )?;
    let mut expected = paths.to_vec();
    expected.sort_unstable();
    let expected = json!(expected);
    if actual != expected {
        return Err(BrowserError::Assertion {
            selector: "runtime scripts".into(),
            expected: expected.to_string(),
            actual: actual.to_string(),
        });
    }
    Ok(())
}
