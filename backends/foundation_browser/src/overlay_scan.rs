//! In-page presentation overlay, offscreen scan session protocol, and live variant loop.
//!
//! This module provides three pieces for browser inspection:
//! 1. An isolated Hypertext Markup Language (HTML) presentation overlay tagged with
//!    `data-ewe-overlay="true"` so snapshot extraction ignores every marker node.
//! 2. Bounded message envelopes and session lifecycle management for offscreen scans.
//! 3. An immutable live variant loop that stores baseline and candidate snapshots and
//!    computes deterministic differences without modifying earlier captures.
//!
//! Attribution: The presentation overlay, in-page scan, offscreen session protocol,
//! and live variant loop patterns are extracted and adapted from Impeccable
//! (<https://github.com/pbakaus/impeccable>, Apache-2.0, copyright Paul Bakaus).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::error::{BrowserError, Result};
use crate::geometry::Rect;
use crate::snapshot_dom::{SnapshotDom, SnapshotElement};

/// Data attribute name that marks every injected overlay node for snapshot exclusion.
pub const OVERLAY_DATA_ATTRIBUTE: &str = "data-ewe-overlay";

/// Configuration for the in-page presentation overlay.
///
/// Defaults follow the Impeccable overlay script (`40-overlay.js`):
/// 2-pixel outline inset, 3-pixel spotlight inset, 5-pixel spotlight corner radius,
/// base `z-index` of 99,999, 256 maximum markers, and 160-character label cap.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayConfig {
    /// Maximum number of finding markers rendered in one pass. Default: 256.
    pub max_markers: usize,
    /// Maximum label length in characters before truncation. Default: 160.
    pub max_label_length: usize,
    /// Extra padding around each element outline in Cascading Style Sheets (CSS) pixels. Default: 2.0.
    pub outline_inset_px: f64,
    /// Extra padding around the spotlight cutout in CSS pixels. Default: 3.0.
    pub spotlight_inset_px: f64,
    /// Corner radius for the spotlight cutout in CSS pixels. Default: 5.0.
    pub spotlight_radius_px: f64,
    /// Base CSS `z-index` for overlay outlines. Default: 99,999.
    pub base_z_index: u32,
    /// Whether element outlines render floating labels. Default: `true`.
    pub show_labels: bool,
    /// Whether page-level findings render a fixed top banner. Default: `true`.
    pub show_banner: bool,
    /// Optional target identifier to highlight with a viewport spotlight cutout. Default: `None`.
    pub spotlight_target: Option<String>,
    /// Initial visibility state when rendering the overlay. Default: `true`.
    pub visible: bool,
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self {
            max_markers: 256,
            max_label_length: 160,
            outline_inset_px: 2.0,
            spotlight_inset_px: 3.0,
            spotlight_radius_px: 5.0,
            base_z_index: 99_999,
            show_labels: true,
            show_banner: true,
            spotlight_target: None,
            visible: true,
        }
    }
}

impl OverlayConfig {
    /// Create an overlay configuration with default values.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the maximum number of finding markers rendered in one pass.
    #[must_use]
    pub const fn with_max_markers(mut self, max_markers: usize) -> Self {
        self.max_markers = max_markers;
        self
    }

    /// Set the maximum label length in characters.
    #[must_use]
    pub const fn with_max_label_length(mut self, max_label_length: usize) -> Self {
        self.max_label_length = max_label_length;
        self
    }

    /// Set the outline inset in CSS pixels.
    #[must_use]
    pub const fn with_outline_inset_px(mut self, outline_inset_px: f64) -> Self {
        self.outline_inset_px = outline_inset_px;
        self
    }

    /// Set the spotlight inset in CSS pixels.
    #[must_use]
    pub const fn with_spotlight_inset_px(mut self, spotlight_inset_px: f64) -> Self {
        self.spotlight_inset_px = spotlight_inset_px;
        self
    }

    /// Set the spotlight corner radius in CSS pixels.
    #[must_use]
    pub const fn with_spotlight_radius_px(mut self, spotlight_radius_px: f64) -> Self {
        self.spotlight_radius_px = spotlight_radius_px;
        self
    }

    /// Set the base `z-index` for overlay outlines.
    #[must_use]
    pub const fn with_base_z_index(mut self, base_z_index: u32) -> Self {
        self.base_z_index = base_z_index;
        self
    }

    /// Set whether element outlines render labels.
    #[must_use]
    pub const fn with_show_labels(mut self, show_labels: bool) -> Self {
        self.show_labels = show_labels;
        self
    }

    /// Set whether page-level findings render a fixed top banner.
    #[must_use]
    pub const fn with_show_banner(mut self, show_banner: bool) -> Self {
        self.show_banner = show_banner;
        self
    }

    /// Set an optional target identifier for the viewport spotlight cutout.
    #[must_use]
    pub fn with_spotlight_target(mut self, target: impl Into<String>) -> Self {
        self.spotlight_target = Some(target.into());
        self
    }

    /// Set the initial visibility state of the overlay.
    #[must_use]
    pub const fn with_visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Validate that all configured overlay limits and geometry values are valid.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when a limit is zero or a pixel value is negative or non-finite.
    pub fn validate(&self) -> Result<()> {
        if self.max_markers == 0 {
            return Err(BrowserError::Protocol {
                code: 0,
                message: "OverlayConfig.max_markers must be at least 1".into(),
            });
        }
        if self.max_label_length == 0 {
            return Err(BrowserError::Protocol {
                code: 0,
                message: "OverlayConfig.max_label_length must be at least 1".into(),
            });
        }
        if !self.outline_inset_px.is_finite() || self.outline_inset_px < 0.0 {
            return Err(BrowserError::Protocol {
                code: 0,
                message: "OverlayConfig.outline_inset_px must be a finite non-negative number"
                    .into(),
            });
        }
        if !self.spotlight_inset_px.is_finite() || self.spotlight_inset_px < 0.0 {
            return Err(BrowserError::Protocol {
                code: 0,
                message: "OverlayConfig.spotlight_inset_px must be a finite non-negative number"
                    .into(),
            });
        }
        if !self.spotlight_radius_px.is_finite() || self.spotlight_radius_px < 0.0 {
            return Err(BrowserError::Protocol {
                code: 0,
                message: "OverlayConfig.spotlight_radius_px must be a finite non-negative number"
                    .into(),
            });
        }
        Ok(())
    }
}

/// One visual finding marker passed to the in-page presentation overlay.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayFindingMarker {
    /// Element identifier, CSS selector, or `"page"` for a page-level banner finding.
    pub target_id: String,
    /// Finding severity label such as `"error"`, `"warning"`, or `"advisory"`.
    pub severity: String,
    /// Short human-readable label displayed on the outline or banner.
    pub label: String,
    /// Optional explicit bounding rectangle in viewport CSS pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounds: Option<Rect>,
}

impl OverlayFindingMarker {
    /// Create a finding marker without explicit bounds so the overlay measures the target element.
    #[must_use]
    pub fn new(
        target_id: impl Into<String>,
        severity: impl Into<String>,
        label: impl Into<String>,
    ) -> Self {
        Self {
            target_id: target_id.into(),
            severity: severity.into(),
            label: label.into(),
            bounds: None,
        }
    }

    /// Attach explicit viewport CSS pixel bounds to this marker.
    #[must_use]
    pub const fn with_bounds(mut self, bounds: Rect) -> Self {
        self.bounds = Some(bounds);
        self
    }
}

/// Current runtime state of the in-page presentation overlay.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayState {
    /// Whether the overlay markers are currently visible.
    pub visible: bool,
    /// Active spotlight target identifier, when spotlight mode is enabled.
    #[serde(default)]
    pub spotlight_target: Option<String>,
    /// Number of rendered finding markers currently mounted on the page.
    pub marker_count: usize,
}

/// Content Security Policy (CSP)-safe presentation overlay script.
///
/// This script installs `window.__eweOverlay` with `render`, `toggle`, `spotlight`,
/// `unspotlight`, `remove`, and `state`. Every injected node carries
/// `data-ewe-overlay="true"` so `SNAPSHOT_PROBE_JS` excludes it from snapshots.
///
/// Attribution: Extracted and adapted from Impeccable
/// (<https://github.com/pbakaus/impeccable>, Apache-2.0, copyright Paul Bakaus,
/// source `browser-bundle/40-overlay.js`).
pub const OVERLAY_JS: &str = r#"(function () {
  var g = globalThis;
  if (g.__eweOverlay) return true;

  var ATTR = 'data-ewe-overlay';
  var STYLE_ID = 'ewe-overlay-style';
  var ROOT_ID = 'ewe-overlay-root';
  var HIDDEN_CLASS = 'ewe-overlay-hidden';

  var currentState = {
    visible: false,
    spotlightTarget: null,
    markerCount: 0
  };
  var currentConfig = null;
  var outlineNodes = [];
  var bannerNode = null;
  var spotlightNode = null;
  var activeListeners = [];

  function tagOverlay(el) {
    el.setAttribute(ATTR, 'true');
    return el;
  }

  function isInFixedContext(el) {
    var p = el;
    while (p && p !== document.body && p !== document.documentElement) {
      var cs = null;
      try { cs = getComputedStyle(p); } catch (_) { cs = null; }
      if (cs && cs.position === 'fixed') return true;
      p = p.parentElement;
    }
    return false;
  }

  function resolveTargetElement(targetId) {
    if (!targetId || targetId === 'page') return null;
    var byId = document.getElementById(targetId);
    if (byId) return byId;
    try {
      return document.querySelector(targetId);
    } catch (_) {
      return null;
    }
  }

  function truncateLabel(text, maxLen) {
    var s = text == null ? '' : String(text);
    if (maxLen > 0 && s.length > maxLen) {
      return s.slice(0, Math.max(0, maxLen - 1)) + '\u2026';
    }
    return s;
  }

  function ensureStyle(baseZ) {
    var existing = document.getElementById(STYLE_ID);
    if (existing) existing.remove();
    var style = tagOverlay(document.createElement('style'));
    style.id = STYLE_ID;
    var bannerZ = baseZ + 1;
    var hoverZ = baseZ + 2;
    var backdropZ = Math.max(1, baseZ - 1);
    style.textContent =
      '.ewe-overlay-outline {' +
      '  pointer-events: none; box-sizing: border-box;' +
      '  outline: 1px solid oklch(84% 0.19 80.46);' +
      '  box-shadow: 0 0 0 3px oklch(84% 0.19 80.46 / 0.20), 0 0 12px oklch(84% 0.19 80.46 / 0.45);' +
      '  border-radius: 4px; border-top-left-radius: 0; z-index: ' + baseZ + ';' +
      '}' +
      '.ewe-overlay-label {' +
      '  position: absolute; bottom: 100%; left: -2px; display: flex; align-items: center;' +
      '  white-space: nowrap; font-size: 10px; font-weight: 600; letter-spacing: 0.06em;' +
      '  text-transform: uppercase; color: oklch(14% 0.018 95); background: oklch(84% 0.19 80.46);' +
      '  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;' +
      '  padding: 3px 8px; line-height: 14px; border-radius: 3px 3px 0 0;' +
      '}' +
      '.ewe-overlay-banner {' +
      '  position: fixed; top: 0; left: 0; right: 0; z-index: ' + bannerZ + ';' +
      '  background: oklch(97.8% 0 0); color: oklch(13% 0 0);' +
      '  border-bottom: 1px solid oklch(77% 0.13 82);' +
      '  font-family: system-ui, -apple-system, sans-serif; font-size: 12px;' +
      '  display: flex; align-items: center; gap: 8px; padding: 6px 12px;' +
      '  box-sizing: border-box; pointer-events: auto;' +
      '}' +
      '.ewe-overlay-spotlight {' +
      '  position: fixed; inset: 0; z-index: ' + backdropZ + ';' +
      '  background: rgba(15, 23, 42, 0.45); pointer-events: none;' +
      '}' +
      '.ewe-overlay-dimmed { opacity: 0.15 !important; filter: blur(2px); }' +
      '.ewe-overlay-focused { z-index: ' + hoverZ + ' !important; }' +
      '.' + HIDDEN_CLASS + ' [' + ATTR + '="true"] { display: none !important; }';
    (document.head || document.documentElement).appendChild(style);
  }

  function ensureRoot() {
    var existing = document.getElementById(ROOT_ID);
    if (existing) return existing;
    var root = tagOverlay(document.createElement('div'));
    root.id = ROOT_ID;
    root.style.position = 'static';
    root.style.pointerEvents = 'none';
    (document.documentElement || document.body).appendChild(root);
    return root;
  }

  function clearListeners() {
    for (var i = 0; i < activeListeners.length; i++) {
      var entry = activeListeners[i];
      entry.target.removeEventListener(entry.event, entry.handler);
    }
    activeListeners = [];
  }

  function removeAll() {
    clearListeners();
    outlineNodes = [];
    bannerNode = null;
    spotlightNode = null;
    currentConfig = null;
    if (document.documentElement) {
      document.documentElement.classList.remove(HIDDEN_CLASS);
    }
    var nodes = document.querySelectorAll('[' + ATTR + '="true"]');
    for (var i = 0; i < nodes.length; i++) {
      nodes[i].remove();
    }
    currentState = {
      visible: false,
      spotlightTarget: null,
      markerCount: 0
    };
    return snapshotState();
  }

  function snapshotState() {
    return {
      visible: !!currentState.visible,
      spotlightTarget: currentState.spotlightTarget,
      markerCount: currentState.markerCount
    };
  }

  function applySpotlight(targetId) {
    if (spotlightNode) {
      spotlightNode.remove();
      spotlightNode = null;
    }
    for (var i = 0; i < outlineNodes.length; i++) {
      outlineNodes[i].classList.remove('ewe-overlay-dimmed');
      outlineNodes[i].classList.remove('ewe-overlay-focused');
    }
    if (!targetId) {
      currentState.spotlightTarget = null;
      return snapshotState();
    }
    var rect = null;
    var targetEl = resolveTargetElement(targetId);
    if (targetEl && typeof targetEl.getBoundingClientRect === 'function') {
      rect = targetEl.getBoundingClientRect();
    } else {
      for (var j = 0; j < outlineNodes.length; j++) {
        if (outlineNodes[j].getAttribute('data-ewe-target-id') === targetId) {
          rect = outlineNodes[j].getBoundingClientRect();
          break;
        }
      }
    }
    if (!rect) {
      currentState.spotlightTarget = null;
      return snapshotState();
    }
    var inset = currentConfig ? currentConfig.spotlightInsetPx : 3;
    var radius = currentConfig ? currentConfig.spotlightRadiusPx : 5;
    var x1 = Math.max(0, rect.left - inset);
    var y1 = Math.max(0, rect.top - inset);
    var x2 = rect.right + inset;
    var y2 = rect.bottom + inset;
    var vw = window.innerWidth || 0;
    var vh = window.innerHeight || 0;
    var path =
      'M0 0H' + vw + 'V' + vh + 'H0Z ' +
      'M' + (x1 + radius) + ' ' + y1 +
      'H' + (x2 - radius) +
      'A' + radius + ' ' + radius + ' 0 0 1 ' + x2 + ' ' + (y1 + radius) +
      'V' + (y2 - radius) +
      'A' + radius + ' ' + radius + ' 0 0 1 ' + (x2 - radius) + ' ' + y2 +
      'H' + (x1 + radius) +
      'A' + radius + ' ' + radius + ' 0 0 1 ' + x1 + ' ' + (y2 - radius) +
      'V' + (y1 + radius) +
      'A' + radius + ' ' + radius + ' 0 0 1 ' + (x1 + radius) + ' ' + y1 + 'Z';
    var root = ensureRoot();
    var backdrop = tagOverlay(document.createElement('div'));
    backdrop.className = 'ewe-overlay-spotlight';
    backdrop.style.clipPath = 'path(evenodd, "' + path + '")';
    root.appendChild(backdrop);
    spotlightNode = backdrop;
    for (var k = 0; k < outlineNodes.length; k++) {
      if (outlineNodes[k].getAttribute('data-ewe-target-id') === targetId) {
        outlineNodes[k].classList.add('ewe-overlay-focused');
      } else {
        outlineNodes[k].classList.add('ewe-overlay-dimmed');
      }
    }
    currentState.spotlightTarget = String(targetId);
    return snapshotState();
  }

  function render(markers, config) {
    removeAll();
    var cfg = config || {};
    var maxMarkers = typeof cfg.maxMarkers === 'number' && cfg.maxMarkers > 0 ? cfg.maxMarkers : 256;
    var maxLabelLen = typeof cfg.maxLabelLength === 'number' && cfg.maxLabelLength > 0 ? cfg.maxLabelLength : 160;
    var inset = typeof cfg.outlineInsetPx === 'number' ? cfg.outlineInsetPx : 2;
    var baseZ = typeof cfg.baseZIndex === 'number' ? cfg.baseZIndex : 99999;
    var showLabels = cfg.showLabels !== false;
    var showBanner = cfg.showBanner !== false;
    var visible = cfg.visible !== false;

    currentConfig = {
      maxMarkers: maxMarkers,
      maxLabelLength: maxLabelLen,
      outlineInsetPx: inset,
      spotlightInsetPx: typeof cfg.spotlightInsetPx === 'number' ? cfg.spotlightInsetPx : 3,
      spotlightRadiusPx: typeof cfg.spotlightRadiusPx === 'number' ? cfg.spotlightRadiusPx : 5,
      baseZIndex: baseZ,
      showLabels: showLabels,
      showBanner: showBanner
    };

    ensureStyle(baseZ);
    var root = ensureRoot();

    var list = Array.isArray(markers) ? markers.slice(0, maxMarkers) : [];
    var pageItems = [];
    var renderedCount = 0;

    for (var i = 0; i < list.length; i++) {
      var m = list[i];
      if (!m) continue;
      var targetId = String(m.targetId || '');
      var severity = String(m.severity || 'warning');
      var labelText = truncateLabel(m.label || targetId, maxLabelLen);

      if (targetId === 'page') {
        pageItems.push({ severity: severity, label: labelText });
        continue;
      }

      var targetEl = resolveTargetElement(targetId);
      var rect = m.bounds || (targetEl && typeof targetEl.getBoundingClientRect === 'function'
        ? targetEl.getBoundingClientRect()
        : null);
      if (!rect) {
        pageItems.push({ severity: severity, label: labelText });
        continue;
      }

      var x = typeof rect.x === 'number' ? rect.x : rect.left;
      var y = typeof rect.y === 'number' ? rect.y : rect.top;
      var w = rect.width || 0;
      var h = rect.height || 0;
      var fixed = targetEl ? isInFixedContext(targetEl) : true;

      var outline = tagOverlay(document.createElement('div'));
      outline.className = 'ewe-overlay-outline';
      outline.setAttribute('data-ewe-target-id', targetId);
      outline.setAttribute('data-ewe-severity', severity);
      outline.style.position = fixed ? 'fixed' : 'absolute';
      outline.style.top = (fixed ? (y - inset) : (y + window.scrollY - inset)) + 'px';
      outline.style.left = (fixed ? (x - inset) : (x + window.scrollX - inset)) + 'px';
      outline.style.width = (w + inset * 2) + 'px';
      outline.style.height = (h + inset * 2) + 'px';

      if (showLabels) {
        var label = tagOverlay(document.createElement('div'));
        label.className = 'ewe-overlay-label';
        label.textContent = labelText;
        outline.appendChild(label);
      }

      var modalDialog = targetEl && typeof targetEl.closest === 'function'
        ? targetEl.closest('dialog[open]')
        : null;
      var mountHost = modalDialog || root;
      mountHost.appendChild(outline);
      outlineNodes.push(outline);
      renderedCount++;
    }

    if (showBanner && pageItems.length > 0) {
      var banner = tagOverlay(document.createElement('div'));
      banner.className = 'ewe-overlay-banner';
      banner.setAttribute('role', 'status');
      for (var b = 0; b < pageItems.length; b++) {
        var chip = tagOverlay(document.createElement('span'));
        chip.textContent = '[' + pageItems[b].severity + '] ' + pageItems[b].label;
        banner.appendChild(chip);
      }
      root.appendChild(banner);
      bannerNode = banner;
      renderedCount += pageItems.length;
    }

    currentState.markerCount = renderedCount;
    currentState.visible = visible;
    if (!visible && document.documentElement) {
      document.documentElement.classList.add(HIDDEN_CLASS);
    }

    if (cfg.spotlightTarget) {
      applySpotlight(cfg.spotlightTarget);
    }

    return snapshotState();
  }

  function toggle() {
    if (!document.documentElement) return snapshotState();
    var nextVisible = !currentState.visible;
    currentState.visible = nextVisible;
    if (nextVisible) {
      document.documentElement.classList.remove(HIDDEN_CLASS);
    } else {
      document.documentElement.classList.add(HIDDEN_CLASS);
    }
    return snapshotState();
  }

  g.__eweOverlay = {
    render: render,
    toggle: toggle,
    spotlight: applySpotlight,
    unspotlight: function () { return applySpotlight(null); },
    remove: removeAll,
    clear: removeAll,
    state: snapshotState
  };
  return true;
})();"#;

/// Configuration bounds for the offscreen extension scan session protocol.
///
/// Defaults follow the Impeccable snapshot and offscreen session limits:
/// 48 mebibytes (MiB) maximum payload size and 64 maximum pending requests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OffscreenSessionConfig {
    /// Maximum serialized JavaScript Object Notation (JSON) message size in bytes. Default: 48 MiB.
    pub max_payload_bytes: usize,
    /// Maximum number of parked ask requests permitted per session. Default: 64.
    pub max_pending_requests: usize,
}

impl Default for OffscreenSessionConfig {
    fn default() -> Self {
        Self {
            max_payload_bytes: 48 * 1024 * 1024,
            max_pending_requests: 64,
        }
    }
}

impl OffscreenSessionConfig {
    /// Create offscreen session limits with default values.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the maximum serialized JSON payload size in bytes.
    #[must_use]
    pub const fn with_max_payload_bytes(mut self, max_payload_bytes: usize) -> Self {
        self.max_payload_bytes = max_payload_bytes;
        self
    }

    /// Set the maximum number of parked requests allowed per session.
    #[must_use]
    pub const fn with_max_pending_requests(mut self, max_pending_requests: usize) -> Self {
        self.max_pending_requests = max_pending_requests;
        self
    }

    /// Validate that all configured offscreen session bounds are non-zero.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when any bound is zero.
    pub fn validate(&self) -> Result<()> {
        if self.max_payload_bytes == 0 {
            return Err(BrowserError::Protocol {
                code: 0,
                message: "OffscreenSessionConfig.max_payload_bytes must be at least 1".into(),
            });
        }
        if self.max_pending_requests == 0 {
            return Err(BrowserError::Protocol {
                code: 0,
                message: "OffscreenSessionConfig.max_pending_requests must be at least 1".into(),
            });
        }
        Ok(())
    }
}

/// Staged protocol message exchanged between a content script and an offscreen scan session.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "kebab-case")]
pub enum OffscreenMessage {
    /// Start a new offscreen scan over a serialized snapshot and rule configuration.
    ScanStart {
        /// Serialized `SnapshotDom` payload JSON.
        snapshot_json: String,
        /// Serialized rule configuration JSON.
        config_json: String,
    },
    /// Deliver the content-script reply for the last parked query or stage.
    ScanContinue {
        /// Serialized answer payload JSON.
        answer_json: String,
    },
    /// Pause evaluation to request live viewport hit tests from the content script.
    AskHitTests {
        /// Viewport coordinates `(x, y)` in CSS pixels.
        points: Vec<(f64, f64)>,
    },
    /// Pause evaluation to request an image load from the content script.
    AskLoadImage {
        /// Image source Uniform Resource Locator (URL).
        src: String,
    },
    /// Pause evaluation to request a pixel sample from a loaded image reference.
    AskReadPixel {
        /// Opaque image reference returned by `AskLoadImage`.
        image_ref: String,
        /// Horizontal pixel coordinate.
        x: u32,
        /// Vertical pixel coordinate.
        y: u32,
    },
    /// Emit deterministic findings before optional visual-contrast sampling.
    StageFindings {
        /// Serialized findings stage payload JSON.
        findings_json: String,
    },
    /// Emit merged visual-contrast findings.
    StageVisual {
        /// Serialized visual stage payload JSON.
        findings_json: String,
    },
    /// Signal normal completion of the offscreen scan session.
    Done,
    /// Signal that a newer scan superseded this session.
    Superseded,
    /// Request cancellation of an active offscreen scan session.
    Cancel,
    /// Report a terminal protocol or evaluation error.
    Error {
        /// Human-readable error description.
        message: String,
    },
}

/// Sequenced message envelope for one offscreen scan session.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OffscreenEnvelope {
    /// Stable session identifier.
    pub session_id: String,
    /// Browser tab identifier that owns this session.
    pub tab_id: u64,
    /// Monotonic per-session sequence number.
    pub sequence: u64,
    /// Staged protocol message body.
    pub message: OffscreenMessage,
}

impl OffscreenEnvelope {
    /// Create a new sequenced envelope for an offscreen scan session.
    #[must_use]
    pub fn new(
        session_id: impl Into<String>,
        tab_id: u64,
        sequence: u64,
        message: OffscreenMessage,
    ) -> Self {
        Self {
            session_id: session_id.into(),
            tab_id,
            sequence,
            message,
        }
    }

    /// Serialize this envelope to JSON while enforcing `config.max_payload_bytes`.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when config bounds are invalid or the serialized
    /// payload exceeds `config.max_payload_bytes`.
    pub fn to_bounded_json(&self, config: &OffscreenSessionConfig) -> Result<String> {
        config.validate()?;
        let encoded = serde_json::to_string(self)?;
        if encoded.len() > config.max_payload_bytes {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!(
                    "offscreen envelope is {} bytes (limit {} bytes)",
                    encoded.len(),
                    config.max_payload_bytes
                ),
            });
        }
        Ok(encoded)
    }

    /// Deserialize an envelope from JSON while enforcing `config.max_payload_bytes` before parsing.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when config bounds are invalid or `raw` exceeds
    /// `config.max_payload_bytes`, or [`BrowserError::Json`] when `raw` is not valid JSON.
    pub fn from_bounded_json(raw: &str, config: &OffscreenSessionConfig) -> Result<Self> {
        config.validate()?;
        if raw.len() > config.max_payload_bytes {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!(
                    "offscreen envelope is {} bytes (limit {} bytes)",
                    raw.len(),
                    config.max_payload_bytes
                ),
            });
        }
        Ok(serde_json::from_str(raw)?)
    }
}

/// Lifecycle state of one offscreen scan session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OffscreenSessionState {
    /// Session is actively evaluating a loaded snapshot.
    Evaluating,
    /// Session is parked waiting for a content-script reply.
    Parked,
    /// Session finished and cleared its loaded snapshot.
    Completed,
    /// A newer scan superseded this session.
    Superseded,
    /// Caller cancelled this session explicitly.
    Cancelled,
    /// Owning browser tab disconnected and cleaned up session state.
    Disconnected,
}

/// Runtime state for one tracked offscreen session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OffscreenSessionRecord {
    /// Stable session identifier.
    pub session_id: String,
    /// Owning browser tab identifier.
    pub tab_id: u64,
    /// Current lifecycle state.
    pub state: OffscreenSessionState,
    /// Whether this session currently holds the exclusive loaded snapshot slot.
    pub has_loaded_snapshot: bool,
    /// Number of currently parked requests awaiting replies.
    pub pending_requests: usize,
    /// Last emitted or accepted sequence number.
    pub last_sequence: u64,
}

/// Pure coordinator for offscreen scan sessions, request bounds, supersession, and disconnect cleanup.
#[derive(Clone, Debug)]
pub struct OffscreenSessionManager {
    config: OffscreenSessionConfig,
    sessions: BTreeMap<String, OffscreenSessionRecord>,
    active_snapshot_owner: Option<String>,
}

impl OffscreenSessionManager {
    /// Create a new offscreen session manager with explicit bounds.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when `config` is invalid.
    pub fn new(config: OffscreenSessionConfig) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            config,
            sessions: BTreeMap::new(),
            active_snapshot_owner: None,
        })
    }

    /// Borrow the active session configuration.
    #[must_use]
    pub const fn config(&self) -> &OffscreenSessionConfig {
        &self.config
    }

    /// Return the session identifier that currently holds the exclusive loaded snapshot, if any.
    #[must_use]
    pub fn active_snapshot_owner(&self) -> Option<&str> {
        self.active_snapshot_owner.as_deref()
    }

    /// Inspect a tracked session record by identifier.
    #[must_use]
    pub fn session(&self, session_id: &str) -> Option<&OffscreenSessionRecord> {
        self.sessions.get(session_id)
    }

    /// Start a session and load its snapshot exclusively, superseding any existing session with the same id.
    ///
    /// Returns `true` when an earlier active session with the same id was superseded.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when another active session already holds the loaded snapshot slot.
    pub fn start_session(&mut self, session_id: impl Into<String>, tab_id: u64) -> Result<bool> {
        let session_id = session_id.into();
        if let Some(owner) = self.active_snapshot_owner.as_deref() {
            if owner != session_id {
                return Err(BrowserError::Protocol {
                    code: 0,
                    message: format!(
                        "offscreen evaluator already holds a loaded snapshot for session '{owner}'"
                    ),
                });
            }
        }

        let mut superseded = false;
        if let Some(existing) = self.sessions.get_mut(&session_id) {
            if matches!(
                existing.state,
                OffscreenSessionState::Evaluating | OffscreenSessionState::Parked
            ) {
                existing.state = OffscreenSessionState::Superseded;
                existing.has_loaded_snapshot = false;
                existing.pending_requests = 0;
                superseded = true;
            }
        }

        self.sessions.insert(
            session_id.clone(),
            OffscreenSessionRecord {
                session_id: session_id.clone(),
                tab_id,
                state: OffscreenSessionState::Evaluating,
                has_loaded_snapshot: true,
                pending_requests: 0,
                last_sequence: 0,
            },
        );
        self.active_snapshot_owner = Some(session_id);
        Ok(superseded)
    }

    /// Park one outbound ask request for an active session while enforcing `max_pending_requests`.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when the session is missing, inactive, or at its pending limit.
    pub fn park_request(&mut self, session_id: &str, sequence: u64) -> Result<()> {
        let Some(record) = self.sessions.get_mut(session_id) else {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!("unknown offscreen session '{session_id}'"),
            });
        };
        if !matches!(
            record.state,
            OffscreenSessionState::Evaluating | OffscreenSessionState::Parked
        ) {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!(
                    "offscreen session '{session_id}' is not active (state: {:?})",
                    record.state
                ),
            });
        }
        if record.pending_requests >= self.config.max_pending_requests {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!(
                    "offscreen session '{session_id}' reached max_pending_requests ({})",
                    self.config.max_pending_requests
                ),
            });
        }
        record.pending_requests += 1;
        record.state = OffscreenSessionState::Parked;
        record.last_sequence = sequence;
        Ok(())
    }

    /// Resume one parked request with a content-script answer.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when the session is missing, cleaned up, or has no parked request.
    pub fn resume_request(&mut self, session_id: &str, sequence: u64) -> Result<()> {
        let Some(record) = self.sessions.get_mut(session_id) else {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!("unknown offscreen session '{session_id}'"),
            });
        };
        if record.state != OffscreenSessionState::Parked || record.pending_requests == 0 {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!(
                    "offscreen session '{session_id}' has no parked request (state: {:?})",
                    record.state
                ),
            });
        }
        record.pending_requests -= 1;
        record.last_sequence = sequence;
        if record.pending_requests == 0 {
            record.state = OffscreenSessionState::Evaluating;
        }
        Ok(())
    }

    /// Mark an active session complete and release its loaded snapshot slot.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when the session does not exist.
    pub fn complete_session(&mut self, session_id: &str) -> Result<()> {
        let Some(record) = self.sessions.get_mut(session_id) else {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!("unknown offscreen session '{session_id}'"),
            });
        };
        record.state = OffscreenSessionState::Completed;
        record.has_loaded_snapshot = false;
        record.pending_requests = 0;
        if self.active_snapshot_owner.as_deref() == Some(session_id) {
            self.active_snapshot_owner = None;
        }
        Ok(())
    }

    /// Cancel one session, drop its pending requests, and clear its loaded snapshot.
    pub fn cancel_session(&mut self, session_id: &str) -> bool {
        let Some(record) = self.sessions.get_mut(session_id) else {
            return false;
        };
        record.state = OffscreenSessionState::Cancelled;
        record.has_loaded_snapshot = false;
        record.pending_requests = 0;
        if self.active_snapshot_owner.as_deref() == Some(session_id) {
            self.active_snapshot_owner = None;
        }
        true
    }

    /// Clean up every session owned by a disconnected browser tab.
    ///
    /// Returns the list of cleaned-up session identifiers.
    pub fn disconnect_tab(&mut self, tab_id: u64) -> Vec<String> {
        let mut cleaned = Vec::new();
        for (session_id, record) in &mut self.sessions {
            if record.tab_id == tab_id {
                record.state = OffscreenSessionState::Disconnected;
                record.has_loaded_snapshot = false;
                record.pending_requests = 0;
                cleaned.push(session_id.clone());
            }
        }
        if let Some(owner) = self.active_snapshot_owner.as_deref() {
            if cleaned.iter().any(|id| id == owner) {
                self.active_snapshot_owner = None;
            }
        }
        cleaned
    }
}

/// One immutable snapshot record stored inside a [`VariantLoop`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VariantRecord {
    /// Zero-based record index (`0` is the immutable baseline; `1..` are generated variants).
    pub index: usize,
    /// Human-readable label for this snapshot.
    pub label: String,
    /// Captured DOM snapshot preserved unchanged for replay and comparison.
    pub snapshot: SnapshotDom,
}

/// Deterministic difference between two immutable [`SnapshotDom`] records.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VariantDiff {
    /// Record index of the base snapshot.
    pub baseline_index: usize,
    /// Record index of the compared variant snapshot.
    pub variant_index: usize,
    /// Element identities present in the variant but absent from the baseline.
    pub added_element_ids: Vec<u32>,
    /// Element identities present in the baseline but absent from the variant.
    pub removed_element_ids: Vec<u32>,
    /// Element identities present in both snapshots whose tag, text, attributes, styles, or rect changed.
    pub changed_element_ids: Vec<u32>,
    /// Whether `body_inner_text` changed between the two snapshots.
    pub body_text_changed: bool,
}

impl VariantDiff {
    /// Return `true` when the two snapshots have no element or body-text differences.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.added_element_ids.is_empty()
            && self.removed_element_ids.is_empty()
            && self.changed_element_ids.is_empty()
            && !self.body_text_changed
    }
}

/// Settlement status of a [`VariantLoop`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VariantLoopStatus {
    /// Loop is open for arriving variants and cycling.
    Open,
    /// Caller accepted one variant while preserving all earlier snapshots.
    Accepted {
        /// Accepted variant record index.
        variant_index: usize,
    },
    /// Caller discarded the session and restored the baseline view.
    Discarded,
}

/// Pure Rust state machine for the live variant loop.
///
/// Stores an immutable baseline [`SnapshotDom`] at index `0` and appends candidate
/// variant snapshots at indices `1..=expected_variants` without ever mutating
/// earlier snapshots.
#[derive(Clone, Debug)]
pub struct VariantLoop {
    expected_variants: usize,
    active_index: usize,
    status: VariantLoopStatus,
    records: Vec<VariantRecord>,
}

impl VariantLoop {
    /// Create a new variant loop from an immutable baseline snapshot.
    #[must_use]
    pub fn new(baseline: SnapshotDom, expected_variants: usize) -> Self {
        Self {
            expected_variants,
            active_index: 0,
            status: VariantLoopStatus::Open,
            records: vec![VariantRecord {
                index: 0,
                label: "baseline".to_owned(),
                snapshot: baseline,
            }],
        }
    }

    /// Borrow the immutable baseline snapshot (`index == 0`).
    #[must_use]
    pub fn baseline(&self) -> &SnapshotDom {
        &self.records[0].snapshot
    }

    /// Return the configured maximum number of expected generated variants.
    #[must_use]
    pub const fn expected_variants(&self) -> usize {
        self.expected_variants
    }

    /// Return the count of arrived generated variants (excluding the baseline).
    #[must_use]
    pub fn arrived_count(&self) -> usize {
        self.records.len().saturating_sub(1)
    }

    /// Return the currently selected record index (`0` for baseline, `1..` for variants).
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active_index
    }

    /// Return the current settlement status of this variant loop.
    #[must_use]
    pub const fn status(&self) -> VariantLoopStatus {
        self.status
    }

    /// Borrow the currently selected record.
    #[must_use]
    pub fn active_record(&self) -> &VariantRecord {
        &self.records[self.active_index]
    }

    /// Borrow any stored record by index without permitting mutation.
    #[must_use]
    pub fn record(&self, index: usize) -> Option<&VariantRecord> {
        self.records.get(index)
    }

    /// Append one newly arrived candidate variant snapshot without mutating earlier records.
    ///
    /// Returns the assigned 1-based variant index.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when the loop is already settled or already holds
    /// `expected_variants` variants.
    pub fn push_variant(
        &mut self,
        label: impl Into<String>,
        snapshot: SnapshotDom,
    ) -> Result<usize> {
        if self.status != VariantLoopStatus::Open {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!("cannot push variant into settled loop ({:?})", self.status),
            });
        }
        if self.arrived_count() >= self.expected_variants {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!(
                    "variant count reached expected_variants limit ({})",
                    self.expected_variants
                ),
            });
        }
        let index = self.records.len();
        self.records.push(VariantRecord {
            index,
            label: label.into(),
            snapshot,
        });
        Ok(index)
    }

    /// Select a record index within `0..=arrived_count()` without mutating state on error.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when `index` exceeds the count of arrived variants.
    pub fn select(&mut self, index: usize) -> Result<&VariantRecord> {
        if index >= self.records.len() {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!(
                    "variant index {index} out of bounds (arrived variants: {})",
                    self.arrived_count()
                ),
            });
        }
        self.active_index = index;
        Ok(&self.records[self.active_index])
    }

    /// Step forward to the next arrived variant without crossing `arrived_count()`.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when already at the last arrived variant.
    pub fn step_next(&mut self) -> Result<&VariantRecord> {
        self.select(self.active_index.saturating_add(1))
    }

    /// Step backward toward the baseline record without underflowing below `0`.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when already at index `0`.
    pub fn step_prev(&mut self) -> Result<&VariantRecord> {
        let Some(prev) = self.active_index.checked_sub(1) else {
            return Err(BrowserError::Protocol {
                code: 0,
                message: "already at baseline index 0".into(),
            });
        };
        self.select(prev)
    }

    /// Compute a deterministic diff between the immutable baseline and `variant_index`.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when `variant_index` does not exist.
    pub fn diff_against_baseline(&self, variant_index: usize) -> Result<VariantDiff> {
        self.diff_records(0, variant_index)
    }

    /// Compute a deterministic diff between any two stored immutable snapshot records.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when either record index is out of bounds.
    pub fn diff_records(&self, baseline_index: usize, variant_index: usize) -> Result<VariantDiff> {
        let base = self
            .records
            .get(baseline_index)
            .ok_or_else(|| BrowserError::Protocol {
                code: 0,
                message: format!("baseline index {baseline_index} out of bounds"),
            })?;
        let candidate = self
            .records
            .get(variant_index)
            .ok_or_else(|| BrowserError::Protocol {
                code: 0,
                message: format!("variant index {variant_index} out of bounds"),
            })?;

        Ok(compute_snapshot_diff(
            baseline_index,
            &base.snapshot,
            variant_index,
            &candidate.snapshot,
        ))
    }

    /// Accept one arrived variant and settle the loop while preserving all earlier snapshots.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when the loop is already settled or `variant_index`
    /// is zero or out of bounds.
    pub fn accept(&mut self, variant_index: usize) -> Result<&VariantRecord> {
        if self.status != VariantLoopStatus::Open {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!("variant loop is already settled ({:?})", self.status),
            });
        }
        if variant_index == 0 || variant_index >= self.records.len() {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!(
                    "cannot accept variant index {variant_index} (arrived variants: {})",
                    self.arrived_count()
                ),
            });
        }
        self.active_index = variant_index;
        self.status = VariantLoopStatus::Accepted { variant_index };
        Ok(&self.records[self.active_index])
    }

    /// Discard the session, restore the baseline view, and keep all snapshots intact for replay.
    pub fn discard(&mut self) -> &VariantRecord {
        self.active_index = 0;
        self.status = VariantLoopStatus::Discarded;
        &self.records[0]
    }
}

fn compute_snapshot_diff(
    baseline_index: usize,
    baseline: &SnapshotDom,
    variant_index: usize,
    variant: &SnapshotDom,
) -> VariantDiff {
    let base_map: BTreeMap<u32, &SnapshotElement> =
        baseline.elements.iter().map(|el| (el.id, el)).collect();
    let var_map: BTreeMap<u32, &SnapshotElement> =
        variant.elements.iter().map(|el| (el.id, el)).collect();

    let all_ids: BTreeSet<u32> = base_map.keys().chain(var_map.keys()).copied().collect();

    let mut added_element_ids = Vec::new();
    let mut removed_element_ids = Vec::new();
    let mut changed_element_ids = Vec::new();

    for id in all_ids {
        match (base_map.get(&id), var_map.get(&id)) {
            (None, Some(_)) => added_element_ids.push(id),
            (Some(_), None) => removed_element_ids.push(id),
            (Some(b), Some(v)) => {
                if element_changed(b, v) {
                    changed_element_ids.push(id);
                }
            }
            (None, None) => {}
        }
    }

    VariantDiff {
        baseline_index,
        variant_index,
        added_element_ids,
        removed_element_ids,
        changed_element_ids,
        body_text_changed: baseline.body_inner_text != variant.body_inner_text,
    }
}

fn element_changed(a: &SnapshotElement, b: &SnapshotElement) -> bool {
    a.tag != b.tag
        || a.own_text != b.own_text
        || a.attributes != b.attributes
        || a.styles != b.styles
        || a.rect != b.rect
        || a.visible != b.visible
        || a.hidden != b.hidden
}
