//! # Locator + assertions (spec-43 §5)
//!
//! WHY: Tests address elements by selector and assert on them. Reads (box, text,
//! attribute, computed style, visibility, count) run through `Page::eval`, so
//! they are identical on CDP and `BiDi`; trusted input goes through the protocol
//! [`Backend`](crate::backend::Backend) (CDP `Input.*` / `BiDi`
//! `input.performActions`).
//!
//! WHAT: [`Locator`] (element ops) + [`LocatorAssertions`] (retrying assertions).
//!
//! HOW: Each read is a small self-contained JS snippet returning a plain value
//! (so both backends serialize it the same); input computes the element centre
//! from its box and dispatches trusted pointer/keyboard events. Assertions retry
//! to a deadline to absorb reactive timing.

use std::time::Duration;

use foundation_context::Ctx;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::browser::Page;
use crate::error::{BrowserError, Result};
use crate::geometry::Rect;
use crate::pause::{pause, WaitConfig};

/// Proof recorded by a capture-phase listener that a trusted click reached the page.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct TrustedEventProof {
    /// Whether the browser marked the event `isTrusted === true`.
    pub trusted: bool,
    /// Event type observed (for example, `"click"` or `"pointerdown"`).
    pub event_type: String,
    /// Concise descriptor of the element that received the event.
    pub target_descriptor: String,
}

/// An element handle addressed by CSS selector (resolved lazily per operation).
pub struct Locator<'p> {
    page: &'p Page<'p>,
    selector: String,
    ctx: &'p Ctx,
}

impl<'p> Locator<'p> {
    pub(crate) fn new(page: &'p Page<'p>, selector: impl Into<String>, ctx: &'p Ctx) -> Self {
        Self {
            page,
            selector: selector.into(),
            ctx,
        }
    }

    /// A JS string literal of the selector, safe to inline in an `eval` snippet.
    fn sel(&self) -> Value {
        json!(self.selector)
    }

    /// The element's box, or `None` when the selector doesn't match.
    fn box_opt(&self) -> Result<Option<Rect>> {
        let v = self.page.eval(&format!(
            "(() => {{ const el=document.querySelector({sel}); if(!el) return null; \
             const r=el.getBoundingClientRect(); \
             return {{x:r.x,y:r.y,width:r.width,height:r.height}}; }})()",
            sel = self.sel()
        ))?;
        if v.is_null() {
            return Ok(None);
        }
        let f = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        Ok(Some(Rect {
            x: f("x"),
            y: f("y"),
            width: f("width"),
            height: f("height"),
        }))
    }

    /// Focus the element; `Err(SelectorNotFound)` if it doesn't match.
    fn focus(&self) -> Result<()> {
        let v = self.page.eval(&format!(
            "(() => {{ const el=document.querySelector({sel}); if(!el) return false; \
             el.focus(); return true; }})()",
            sel = self.sel()
        ))?;
        if v.as_bool() == Some(true) {
            Ok(())
        } else {
            Err(BrowserError::SelectorNotFound(self.selector.clone()))
        }
    }

    /// The number of elements matching the selector.
    ///
    /// # Errors
    /// Protocol/evaluate error.
    pub fn count(&self) -> Result<usize> {
        let v = self
            .page
            .eval(&format!("document.querySelectorAll({}).length", self.sel()))?;
        Ok(usize::try_from(v.as_u64().unwrap_or(0)).unwrap_or(0))
    }

    /// The element's bounding box (viewport pixels).
    ///
    /// # Errors
    /// [`BrowserError::SelectorNotFound`] or an evaluate error.
    pub fn bounding_box(&self) -> Result<Rect> {
        self.box_opt()?
            .ok_or_else(|| BrowserError::SelectorNotFound(self.selector.clone()))
    }

    /// Scroll the element into view immediately using the nearest edge on each axis.
    ///
    /// This operation preserves keyboard focus.
    ///
    /// # Errors
    /// Returns [`BrowserError::SelectorNotFound`] for a missing element or an evaluate error.
    pub fn scroll_into_view(&self) -> Result<()> {
        let found = self.page.eval(&format!(
            "(() => {{ const el=document.querySelector({sel}); if(!el) return false; \
             el.scrollIntoView({{block:'nearest', inline:'nearest', behavior:'instant'}}); \
             return true; }})()",
            sel = self.sel()
        ))?;
        if found.as_bool() == Some(true) {
            Ok(())
        } else {
            Err(BrowserError::SelectorNotFound(self.selector.clone()))
        }
    }

    /// The element's `textContent`.
    ///
    /// # Errors
    /// Protocol/evaluate error.
    pub fn text(&self) -> Result<String> {
        let v = self.page.eval(&format!(
            "(document.querySelector({})||{{}}).textContent || ''",
            self.sel()
        ))?;
        Ok(v.as_str().unwrap_or_default().to_string())
    }

    /// An attribute value, if present.
    ///
    /// # Errors
    /// [`BrowserError::SelectorNotFound`] or an evaluate error.
    pub fn attribute(&self, name: &str) -> Result<Option<String>> {
        let v = self.page.eval(&format!(
            "(() => {{ const el=document.querySelector({sel}); if(!el) return {{found:false}}; \
             return {{found:true, value:el.getAttribute({name})}}; }})()",
            sel = self.sel(),
            name = json!(name)
        ))?;
        if v.get("found").and_then(Value::as_bool) != Some(true) {
            return Err(BrowserError::SelectorNotFound(self.selector.clone()));
        }
        Ok(v.get("value")
            .and_then(Value::as_str)
            .map(ToString::to_string))
    }

    /// A computed-style property value.
    ///
    /// # Errors
    /// [`BrowserError::SelectorNotFound`] or an evaluate error.
    pub fn computed_style(&self, property: &str) -> Result<String> {
        let v = self.page.eval(&format!(
            "(() => {{ const el=document.querySelector({sel}); if(!el) return null; \
             return getComputedStyle(el).getPropertyValue({prop}); }})()",
            sel = self.sel(),
            prop = json!(property)
        ))?;
        if v.is_null() {
            return Err(BrowserError::SelectorNotFound(self.selector.clone()));
        }
        Ok(v.as_str().unwrap_or_default().trim().to_string())
    }

    /// Whether the element is visible (non-empty box, not `display:none`/
    /// `visibility:hidden`). `Ok(false)` when the selector doesn't match.
    ///
    /// # Errors
    /// Evaluate error.
    pub fn is_visible(&self) -> Result<bool> {
        let v = self.page.eval(&format!(
            "(() => {{ const el=document.querySelector({sel}); if(!el) return false; \
             const r=el.getBoundingClientRect(); const s=getComputedStyle(el); \
             return r.width>0 && r.height>0 && s.display!=='none' && s.visibility!=='hidden'; }})()",
            sel = self.sel()
        ))?;
        Ok(v.as_bool().unwrap_or(false))
    }

    /// Verify that the element is visible and unobstructed at viewport point `(x, y)`.
    ///
    /// Uses `Element.checkVisibility()` and `document.elementFromPoint(x, y)` (piercing
    /// open shadow roots) and fails fast with [`BrowserError::Obstructed`] when an overlay
    /// or visibility rule blocks the target.
    ///
    /// # Errors
    /// Returns [`BrowserError::SelectorNotFound`], [`BrowserError::Obstructed`], or an evaluate error.
    pub fn verify_hit_target(&self, x: f64, y: f64) -> Result<()> {
        let value = self.page.eval(&format!(
            r"(() => {{
                const describe = (node) => {{
                    if (!node || !node.tagName) return 'none';
                    let out = node.tagName.toLowerCase();
                    if (node.id) out += '#' + node.id;
                    if (node.classList && node.classList.length > 0) {{
                        out += '.' + Array.from(node.classList).slice(0, 3).join('.');
                    }}
                    return out;
                }};
                const el = document.querySelector({sel});
                if (!el) return {{ status: 'missing' }};
                const style = getComputedStyle(el);
                const visible = typeof el.checkVisibility === 'function'
                    ? el.checkVisibility({{ checkOpacity: true, checkVisibilityCSS: true }})
                    : (style.display !== 'none' && style.visibility !== 'hidden' && style.opacity !== '0');
                if (!visible) {{
                    return {{ status: 'obstructed', by: 'hidden (' + describe(el) + ')' }};
                }}
                let hit = document.elementFromPoint({x}, {y});
                let guard = 0;
                while (hit && hit !== el && !el.contains(hit) && hit.shadowRoot && guard < 16) {{
                    const deeper = hit.shadowRoot.elementFromPoint({x}, {y});
                    if (!deeper || deeper === hit) break;
                    hit = deeper;
                    guard++;
                }}
                if (!hit) {{
                    return {{ status: 'obstructed', by: 'outside-viewport' }};
                }}
                if (hit === el || el.contains(hit)) {{
                    return {{ status: 'ok' }};
                }}
                return {{ status: 'obstructed', by: describe(hit) }};
            }})()",
            sel = self.sel(),
            x = x,
            y = y,
        ))?;
        match value.get("status").and_then(Value::as_str) {
            Some("ok") => Ok(()),
            Some("missing") => Err(BrowserError::SelectorNotFound(self.selector.clone())),
            Some("obstructed") => Err(BrowserError::Obstructed {
                selector: self.selector.clone(),
                x,
                y,
                obstructed_by: value
                    .get("by")
                    .and_then(Value::as_str)
                    .unwrap_or("unknown")
                    .to_string(),
            }),
            _ => Err(BrowserError::Protocol {
                code: 0,
                message: format!("unexpected hit-test response for `{}`", self.selector),
            }),
        }
    }

    /// Click the element (trusted mouse press+release at its centre) after verifying
    /// visibility and hit-target freedom from obstruction.
    ///
    /// # Errors
    /// [`BrowserError::SelectorNotFound`], [`BrowserError::Obstructed`], or a protocol error.
    pub fn click(&self) -> Result<()> {
        let (x, y) = self.bounding_box()?.center();
        self.verify_hit_target(x, y)?;
        self.page.backend().click_at(x, y)
    }

    /// Click the element at its centre without pre-flight obstruction verification.
    ///
    /// # Errors
    /// [`BrowserError::SelectorNotFound`] or a protocol error.
    pub fn click_unchecked(&self) -> Result<()> {
        let (x, y) = self.bounding_box()?.center();
        self.page.backend().click_at(x, y)
    }

    /// Click the element after verifying hit-target freedom and prove via a capture-phase
    /// listener that the browser delivered a trusted pointer event.
    ///
    /// # Errors
    /// [`BrowserError::SelectorNotFound`], [`BrowserError::Obstructed`], or a protocol error.
    pub fn click_with_proof(&self) -> Result<TrustedEventProof> {
        let (x, y) = self.bounding_box()?.center();
        self.verify_hit_target(x, y)?;
        self.page.eval(
            r"(() => {
                globalThis.__eweLastClickProof = null;
                const describe = (node) => {
                    if (!node || !node.tagName) return 'none';
                    let out = node.tagName.toLowerCase();
                    if (node.id) out += '#' + node.id;
                    return out;
                };
                window.addEventListener('click', (ev) => {
                    globalThis.__eweLastClickProof = {
                        trusted: ev.isTrusted === true,
                        event_type: ev.type,
                        target_descriptor: describe(ev.target),
                    };
                }, { capture: true, once: true });
            })()",
        )?;
        self.page.backend().click_at(x, y)?;
        let proof_val = self.page.eval("globalThis.__eweLastClickProof")?;
        if proof_val.is_null() {
            return Err(BrowserError::Assertion {
                selector: self.selector.clone(),
                expected: "a capture-phase trusted click event".into(),
                actual: "no click event observed".into(),
            });
        }
        let proof: TrustedEventProof = serde_json::from_value(proof_val)?;
        if !proof.trusted {
            return Err(BrowserError::Assertion {
                selector: self.selector.clone(),
                expected: "event.isTrusted === true".into(),
                actual: format!(
                    "untrusted {} on {}",
                    proof.event_type, proof.target_descriptor
                ),
            });
        }
        Ok(proof)
    }

    /// Click at an offset in CSS pixels from the top left of the element after
    /// verifying hit-target freedom at that offset.
    ///
    /// # Errors
    /// The element is absent, the offset is outside its bounds, obstructed, or input fails.
    pub fn click_at_offset(&self, x: f64, y: f64) -> Result<()> {
        let rect = self.bounding_box()?;
        if !((0.0..rect.width).contains(&x) && (0.0..rect.height).contains(&y)) {
            return Err(BrowserError::Assertion {
                selector: self.selector.clone(),
                expected: "a click offset inside the element".into(),
                actual: format!("({x}, {y}) in {} by {} pixels", rect.width, rect.height),
            });
        }
        let abs_x = rect.x + x;
        let abs_y = rect.y + y;
        self.verify_hit_target(abs_x, abs_y)?;
        self.page.backend().click_at(abs_x, abs_y)
    }

    /// Move the pointer to the element's centre (trusted).
    ///
    /// # Errors
    /// [`BrowserError::SelectorNotFound`] or a protocol error.
    pub fn hover(&self) -> Result<()> {
        let (x, y) = self.bounding_box()?.center();
        self.page.backend().hover_at(x, y)
    }

    /// Focus the element and type `text` (does not clear existing content).
    ///
    /// # Errors
    /// [`BrowserError::SelectorNotFound`] or a protocol error.
    pub fn fill(&self, text: &str) -> Result<()> {
        self.focus()?;
        self.page.backend().type_text(text)
    }

    /// Press a key while the element is focused (named keys + single chars).
    ///
    /// # Errors
    /// [`BrowserError::SelectorNotFound`] or a protocol error.
    pub fn press(&self, key: &str) -> Result<()> {
        self.focus()?;
        self.page.backend().press_key(key)
    }

    /// Start an assertion chain.
    #[must_use]
    pub fn expect(&self) -> LocatorAssertions<'_, 'p> {
        LocatorAssertions {
            locator: self,
            deadline: Duration::from_secs(5),
        }
    }
}

/// Retrying assertions over a [`Locator`]. Each returns `Ok(())` or a
/// [`BrowserError::Assertion`] after the deadline.
pub struct LocatorAssertions<'a, 'p> {
    locator: &'a Locator<'p>,
    deadline: Duration,
}

impl LocatorAssertions<'_, '_> {
    /// Override the retry budget.
    #[must_use]
    pub fn timeout(mut self, budget: Duration) -> Self {
        self.deadline = budget;
        self
    }

    fn retry<F>(&self, what: &str, mut probe: F) -> Result<()>
    where
        F: FnMut() -> Result<(bool, String)>,
    {
        let wait = WaitConfig::default();
        let end = self.locator.ctx.clock().now() + self.deadline;
        loop {
            let actual = match probe() {
                Ok((true, _)) => return Ok(()),
                Ok((false, actual)) => actual,
                Err(BrowserError::SelectorNotFound(_)) => "no element".into(),
                Err(e) => return Err(e),
            };
            if self.locator.ctx.clock().now() >= end {
                return Err(BrowserError::Assertion {
                    selector: self.locator.selector.clone(),
                    expected: what.to_string(),
                    actual,
                });
            }
            pause(self.locator.ctx, wait.poll_interval, &wait);
        }
    }

    /// Assert the element is visible.
    ///
    /// # Errors
    /// [`BrowserError::Assertion`] if not visible within the budget.
    pub fn to_be_visible(&self) -> Result<()> {
        self.retry("visible", || {
            let v = self.locator.is_visible()?;
            Ok((v, if v { "visible".into() } else { "hidden".into() }))
        })
    }

    /// Assert the element is hidden or absent.
    ///
    /// # Errors
    /// [`BrowserError::Assertion`] if still visible within the budget.
    pub fn to_be_hidden(&self) -> Result<()> {
        self.retry("hidden", || {
            let v = self.locator.is_visible()?;
            Ok((!v, if v { "visible".into() } else { "hidden".into() }))
        })
    }

    /// Assert the trimmed text equals `expected`.
    ///
    /// # Errors
    /// [`BrowserError::Assertion`] on mismatch within the budget.
    pub fn to_have_text(&self, expected: &str) -> Result<()> {
        self.retry(&format!("text == {expected:?}"), || {
            let t = self.locator.text()?;
            Ok((t.trim() == expected, t))
        })
    }

    /// Assert the attribute equals `expected`.
    ///
    /// # Errors
    /// [`BrowserError::Assertion`] on mismatch within the budget.
    pub fn to_have_attribute(&self, name: &str, expected: &str) -> Result<()> {
        self.retry(&format!("[{name}] == {expected:?}"), || {
            let a = self.locator.attribute(name)?;
            Ok((
                a.as_deref() == Some(expected),
                a.unwrap_or_else(|| "(absent)".into()),
            ))
        })
    }

    /// Assert a computed-style property equals `expected`.
    ///
    /// # Errors
    /// [`BrowserError::Assertion`] on mismatch within the budget.
    pub fn to_have_computed_style(&self, property: &str, expected: &str) -> Result<()> {
        self.retry(&format!("computed {property} == {expected:?}"), || {
            let v = self.locator.computed_style(property)?;
            Ok((v == expected, v))
        })
    }

    /// Assert the selector matches exactly `n` elements.
    ///
    /// # Errors
    /// [`BrowserError::Assertion`] on mismatch within the budget.
    pub fn to_have_count(&self, n: usize) -> Result<()> {
        self.retry(&format!("count == {n}"), || {
            let c = self.locator.count()?;
            Ok((c == n, c.to_string()))
        })
    }
}
