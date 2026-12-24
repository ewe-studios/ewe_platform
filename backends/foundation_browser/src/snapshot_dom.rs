//! Content Security Policy (CSP)-safe in-browser snapshot extraction and live probe.
//!
//! This module embeds plain JavaScript extraction scripts, defines typed Rust
//! snapshot and live-probe structures, and provides a pure parser that resolves
//! interned style strings and enforces configured capture limits.
//!
//! Attribution: The built-ins stash, snapshot extraction contract, and live probe
//! patterns are extracted and adapted from Impeccable
//! (<https://github.com/pbakaus/impeccable>, Apache-2.0, copyright Paul Bakaus).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{BrowserError, Result};
use crate::geometry::Rect;

const XHTML_NS: &str = "http://www.w3.org/1999/xhtml";
const SVG_NS: &str = "http://www.w3.org/2000/svg";
const MATHML_NS: &str = "http://www.w3.org/1998/Math/MathML";

/// Configuration limits for in-browser snapshot extraction.
///
/// Defaults follow the Impeccable browser capture contract:
/// 30,000 elements, 48 mebibytes (MiB) of serialized JSON, and 8 levels of
/// nested open shadow roots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotDomLimits {
    /// Maximum number of captured elements allowed in one snapshot. Default: 30,000.
    pub max_elements: usize,
    /// Maximum serialized JSON payload size in bytes. Default: 48 MiB.
    pub max_bytes: usize,
    /// Maximum nesting depth for open shadow roots. Default: 8.
    pub max_shadow_depth: usize,
}

impl Default for SnapshotDomLimits {
    fn default() -> Self {
        Self {
            max_elements: 30_000,
            max_bytes: 48 * 1024 * 1024,
            max_shadow_depth: 8,
        }
    }
}

impl SnapshotDomLimits {
    /// Create snapshot limits with default values.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the maximum number of elements allowed in one snapshot.
    #[must_use]
    pub const fn with_max_elements(mut self, max_elements: usize) -> Self {
        self.max_elements = max_elements;
        self
    }

    /// Set the maximum serialized JSON payload size in bytes.
    #[must_use]
    pub const fn with_max_bytes(mut self, max_bytes: usize) -> Self {
        self.max_bytes = max_bytes;
        self
    }

    /// Set the maximum open shadow-root nesting depth.
    #[must_use]
    pub const fn with_max_shadow_depth(mut self, max_shadow_depth: usize) -> Self {
        self.max_shadow_depth = max_shadow_depth;
        self
    }

    /// Validate that required limits are non-zero.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when `max_elements` or `max_bytes` is zero.
    pub fn validate(&self) -> Result<()> {
        if self.max_elements == 0 {
            return Err(BrowserError::Protocol {
                code: 0,
                message: "SnapshotDomLimits.max_elements must be at least 1".into(),
            });
        }
        if self.max_bytes == 0 {
            return Err(BrowserError::Protocol {
                code: 0,
                message: "SnapshotDomLimits.max_bytes must be at least 1".into(),
            });
        }
        Ok(())
    }
}

/// Box layout metrics for one captured element in CSS pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SnapshotElementMetrics {
    /// Element `clientWidth`.
    pub client_width: f64,
    /// Element `clientHeight`.
    pub client_height: f64,
    /// Element `clientLeft`.
    pub client_left: f64,
    /// Element `scrollWidth`.
    pub scroll_width: f64,
    /// Element `scrollLeft`.
    pub scroll_left: f64,
    /// Element `offsetWidth`.
    pub offset_width: f64,
    /// Element `offsetHeight`.
    pub offset_height: f64,
    /// Element `scrollHeight`.
    pub scroll_height: f64,
}

/// Media readiness fields for image, video, canvas, and picture elements.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotMediaData {
    /// Natural image width in pixels.
    pub natural_width: u32,
    /// Natural image height in pixels.
    pub natural_height: u32,
    /// Decoded video width in pixels.
    pub video_width: u32,
    /// Decoded video height in pixels.
    pub video_height: u32,
    /// Element width attribute value.
    pub width: u32,
    /// Element height attribute value.
    pub height: u32,
    /// Active media `currentSrc`.
    pub current_src: String,
    /// Declared media `src`.
    pub src: String,
    /// Whether an image finished loading (`img.complete`).
    pub complete: Option<bool>,
    /// Video readiness state (`video.readyState`).
    pub ready_state: Option<u32>,
}

/// One captured element record in a [`SnapshotDom`].
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SnapshotElement {
    /// One-based capture-order element identity. Light elements precede open shadow elements.
    pub id: u32,
    /// Element tag name.
    pub tag: String,
    /// Resolved element XML namespace Uniform Resource Identifier (URI).
    pub namespace: String,
    /// Parent element identity, or `None` for root nodes.
    pub parent_id: Option<u32>,
    /// Open shadow host element identity when this node is a shadow root child.
    pub shadow_host_id: Option<u32>,
    /// Open shadow-tree nesting depth (`0` for light DOM).
    pub shadow_depth: usize,
    /// Assigned `<slot>` element identity when slotted.
    pub assigned_slot_id: Option<u32>,
    /// Assigned `<slot>` element identity for direct non-blank text children.
    pub text_slot_id: Option<u32>,
    /// Ordered child element identities.
    pub child_ids: Vec<u32>,
    /// Concatenated direct text node contents.
    pub own_text: String,
    /// Element attributes as `(name, value)` pairs.
    pub attributes: Vec<(String, String)>,
    /// Interned style indices into [`SnapshotDom::strings`].
    pub style_indices: Vec<usize>,
    /// Resolved computed style properties keyed by property name.
    pub styles: BTreeMap<String, String>,
    /// Resolved `::before` pseudo-element styles when active.
    pub before_styles: Option<BTreeMap<String, String>>,
    /// Resolved `::after` pseudo-element styles when active.
    pub after_styles: Option<BTreeMap<String, String>>,
    /// Resolved `::placeholder` color for text controls when present.
    pub placeholder_color: Option<String>,
    /// Bounding rectangle in viewport CSS pixels.
    pub rect: Option<Rect>,
    /// Box layout metrics in CSS pixels.
    pub metrics: SnapshotElementMetrics,
    /// Browser visibility result (`None` when `checkVisibility` is unavailable).
    pub visible: Option<bool>,
    /// Union of the element's direct non-blank text client rectangles.
    pub direct_text_rect: Option<Rect>,
    /// Unmerged direct non-blank text client rectangles in document order.
    pub direct_text_rects: Vec<Rect>,
    /// Last-two-word client rectangles for prose-block elements.
    pub last_word_rects: Vec<Rect>,
    /// Active state pseudo-classes matching this element.
    pub states: Vec<String>,
    /// Running or pending animated CSS property names.
    pub animated_properties: Vec<String>,
    /// Media readiness fields for media elements.
    pub media: Option<SnapshotMediaData>,
    /// Whether `isContentEditable` is true.
    pub content_editable: bool,
    /// Whether the HTML `hidden` attribute is true.
    pub hidden: bool,
}

/// Measurement statistics for one snapshot capture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SnapshotStats {
    /// Number of elements included in the parsed snapshot.
    pub element_count: usize,
    /// Size of the serialized JSON payload in bytes.
    pub byte_count: usize,
    /// In-page capture duration in milliseconds.
    pub elapsed_ms: f64,
    /// Number of open shadow trees dropped because of element or depth limits.
    pub dropped_shadow_trees: usize,
}

/// Result of a live viewport hit-test query at `(x, y)`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ProbeHitTestResult {
    /// Queried horizontal viewport coordinate in CSS pixels.
    pub x: f64,
    /// Queried vertical viewport coordinate in CSS pixels.
    pub y: f64,
    /// Snapshot element identity from `document.elementFromPoint`, or `0` when none.
    pub top: u32,
    /// Ordered snapshot element identities from `document.elementsFromPoint`, top first.
    #[serde(default)]
    pub stack: Vec<u32>,
    /// Tag name of the topmost hit element, if present.
    #[serde(default)]
    pub top_tag: Option<String>,
    /// Authored HTML `id` attribute of the topmost hit element, if present.
    #[serde(default)]
    pub top_author_id: Option<String>,
}

/// Result of a live linked-stylesheet probe query.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProbeStylesheetResult {
    /// Filtered CSS text from readable linked stylesheets matching live elements.
    #[serde(default)]
    pub css_text: String,
    /// Count of stylesheets skipped because cross-origin security blocked `cssRules`.
    #[serde(default)]
    pub skipped_cross_origin: usize,
}

/// Result of a live last-word geometry query for one captured element.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProbeWordRectsResult {
    /// Queried snapshot element identity.
    #[serde(default)]
    pub element_id: u32,
    /// Client rectangles of the last two words in viewport CSS pixels.
    #[serde(default)]
    pub rects: Vec<Rect>,
}

/// Immutable single-pass serialized snapshot of a live browser document.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SnapshotDom {
    /// Snapshot schema version.
    pub version: u32,
    /// Document hostname.
    pub hostname: String,
    /// Whether the document is in quirks mode (`BackCompat`).
    pub quirks: bool,
    /// Viewport width in CSS pixels.
    pub inner_width: f64,
    /// Viewport height in CSS pixels.
    pub inner_height: f64,
    /// Horizontal scroll offset in CSS pixels.
    pub scroll_x: f64,
    /// Vertical scroll offset in CSS pixels.
    pub scroll_y: f64,
    /// Snapshot identity of `document.documentElement`.
    pub document_element_id: Option<u32>,
    /// Snapshot identity of `document.body`.
    pub body_id: Option<u32>,
    /// Rendered `document.body.innerText`, if available.
    pub body_inner_text: Option<String>,
    /// Readable linked stylesheet text matching live elements.
    pub linked_css: String,
    /// Whether the browser supports `text-wrap: pretty`.
    pub pretty_wrap: bool,
    /// Ordered list of captured computed style property names.
    pub style_props: Vec<String>,
    /// Ordered list of captured pseudo-element style property names.
    pub pseudo_props: Vec<String>,
    /// Interned string pool referenced by element style indices.
    pub strings: Vec<String>,
    /// Ordered element records (light elements first, open shadow elements after).
    pub elements: Vec<SnapshotElement>,
    /// Pre-computed or follow-up hit-test results carried with the snapshot.
    pub hits: Vec<ProbeHitTestResult>,
    /// Capture counts, size, and timing statistics.
    pub stats: SnapshotStats,
    /// Whether any element, shadow-depth, or byte limit truncated the capture.
    pub truncated: bool,
    /// Explicit explanation when `truncated` is true.
    pub truncation_reason: Option<String>,
}

/// Plain JavaScript prelude that captures and freezes native browser built-ins.
///
/// Run this script before page scripts execute so later snapshot and probe calls
/// use the stashed native `Map`, `Set`, `WeakMap`, `Array`, `Object`, `JSON`,
/// `Promise`, and window helpers even if page scripts overwrite shared globals.
pub const NATIVES_STASH_JS: &str = r"(function () {
  // Attribution: Adapted from Impeccable (Apache-2.0, copyright Paul Bakaus).
  var g = globalThis;
  try {
    if (g.__eweNatives && typeof g.__eweNatives === 'object') return true;
  } catch (_) {}

  function buildNatives(root) {
    var O = root.Object;
    var R = root.Reflect;
    var freeze = O.freeze;
    var construct = R.construct;
    var apply = R.apply;
    var fnBind = root.Function.prototype.bind;

    var copyStatics = function (owner, target) {
      if (owner == null) return target;
      var names = O.getOwnPropertyNames(owner);
      for (var i = 0; i < names.length; i++) {
        var name = names[i];
        if (name === 'length' || name === 'name' || name === 'prototype' || name === 'caller' || name === 'arguments') {
          continue;
        }
        var value;
        try { value = owner[name]; } catch (_) { continue; }
        O.defineProperty(target, name, {
          value: typeof value === 'function' ? apply(fnBind, value, [owner]) : value,
          enumerable: false,
          writable: false,
          configurable: false,
        });
      }
      return target;
    };

    var namespace = function (owner) {
      return owner == null ? owner : freeze(copyStatics(owner, O.create(null)));
    };

    var callable = function (nativeCtor) {
      if (typeof nativeCtor !== 'function') return nativeCtor;
      var facade = function () {
        var args = [];
        for (var i = 0; i < arguments.length; i++) args[i] = arguments[i];
        return new.target ? construct(nativeCtor, args) : apply(nativeCtor, undefined, args);
      };
      O.defineProperty(facade, 'prototype', { value: nativeCtor.prototype, writable: false });
      return freeze(copyStatics(nativeCtor, facade));
    };

    var bound = function (name) {
      var fn = root[name];
      return typeof fn === 'function' ? apply(fnBind, fn, [root]) : undefined;
    };

    return freeze({
      Map: root.Map,
      Set: root.Set,
      WeakMap: root.WeakMap,
      WeakSet: root.WeakSet,
      Error: root.Error,
      URL: root.URL,
      Image: root.Image,
      ResizeObserver: root.ResizeObserver,
      String: root.String,
      Boolean: root.Boolean,
      Array: callable(root.Array),
      Object: callable(root.Object),
      Number: callable(root.Number),
      Promise: callable(root.Promise),
      JSON: namespace(root.JSON),
      Math: namespace(root.Math),
      Reflect: namespace(root.Reflect),
      CSS: namespace(root.CSS),
      performance: root.performance,
      getComputedStyle: bound('getComputedStyle'),
      matchMedia: bound('matchMedia'),
      setTimeout: bound('setTimeout'),
      clearTimeout: bound('clearTimeout'),
      requestAnimationFrame: bound('requestAnimationFrame'),
      parseFloat: root.parseFloat,
    });
  }

  var stash;
  try {
    stash = buildNatives(g);
  } catch (_) {
    stash = {
      Map: g.Map, Set: g.Set, WeakMap: g.WeakMap, WeakSet: g.WeakSet,
      Error: g.Error, URL: g.URL, Image: g.Image, ResizeObserver: g.ResizeObserver,
      String: g.String, Boolean: g.Boolean, Array: g.Array, Object: g.Object,
      Number: g.Number, Promise: g.Promise, JSON: g.JSON, Math: g.Math,
      Reflect: g.Reflect, CSS: g.CSS, performance: g.performance,
      getComputedStyle: g.getComputedStyle, matchMedia: g.matchMedia,
      setTimeout: g.setTimeout, clearTimeout: g.clearTimeout,
      requestAnimationFrame: g.requestAnimationFrame, parseFloat: g.parseFloat,
    };
  }
  try {
    g.Object.defineProperty(g, '__eweNatives', {
      value: stash,
      enumerable: false,
      writable: false,
      configurable: false,
    });
  } catch (_) {
    g.__eweNatives = stash;
  }
  return true;
})();";

/// Plain JavaScript CSP-safe snapshot extractor and live DOM probe.
///
/// Installs idempotent `window.__eweSnapshot` and `window.__eweProbe` interfaces
/// using the frozen built-ins from `globalThis.__eweNatives`.
pub const SNAPSHOT_PROBE_JS: &str = r#"(function () {
  // Attribution: Adapted from Impeccable (Apache-2.0, copyright Paul Bakaus).
  var g = globalThis;
  if (g.__eweSnapshot && g.__eweProbe) return true;

  var natives = (g.__eweNatives && typeof g.__eweNatives === 'object') ? g.__eweNatives : {
    Map: g.Map, Set: g.Set, WeakMap: g.WeakMap, WeakSet: g.WeakSet,
    Error: g.Error, URL: g.URL, Image: g.Image, ResizeObserver: g.ResizeObserver,
    String: g.String, Boolean: g.Boolean, Array: g.Array, Object: g.Object,
    Number: g.Number, Promise: g.Promise, JSON: g.JSON, Math: g.Math,
    Reflect: g.Reflect, CSS: g.CSS, performance: g.performance,
    getComputedStyle: typeof g.getComputedStyle === 'function' ? g.getComputedStyle.bind(g) : undefined,
    matchMedia: typeof g.matchMedia === 'function' ? g.matchMedia.bind(g) : undefined,
    setTimeout: typeof g.setTimeout === 'function' ? g.setTimeout.bind(g) : undefined,
    clearTimeout: typeof g.clearTimeout === 'function' ? g.clearTimeout.bind(g) : undefined,
    requestAnimationFrame: typeof g.requestAnimationFrame === 'function' ? g.requestAnimationFrame.bind(g) : undefined,
    parseFloat: g.parseFloat,
  };

  var Map = natives.Map;
  var Set = natives.Set;
  var WeakMap = natives.WeakMap;
  var String = natives.String;
  var Array = natives.Array;
  var Object = natives.Object;
  var Number = natives.Number;
  var JSON = natives.JSON;
  var Math = natives.Math;
  var CSS = natives.CSS;
  var performance = natives.performance;
  var getComputedStyle = natives.getComputedStyle;

  var STYLE_PROPS = [
    "animationComposition", "animationDelay", "animationDirection", "animationDuration", "animationFillMode",
    "animationIterationCount", "animationName", "animationPlayState", "animationTimeline", "animationTimingFunction",
    "aspectRatio", "backdropFilter", "backfaceVisibility", "background", "backgroundClip",
    "backgroundColor", "backgroundImage", "backgroundPosition", "backgroundRepeat", "backgroundSize",
    "blockSize", "borderBottomColor", "borderBottomWidth", "borderBottomStyle",
    "borderLeftColor", "borderLeftWidth", "borderLeftStyle", "borderRadius",
    "borderRightColor", "borderRightWidth", "borderRightStyle",
    "borderTopColor", "borderTopWidth", "borderTopStyle", "bottom", "boxShadow",
    "clip", "clip-path", "clipPath", "color", "colorScheme", "contain", "content",
    "contentVisibility", "cssFloat", "cursor", "direction", "display", "filter", "flexWrap", "float",
    "fontFamily", "fontFeatureSettings", "fontSize", "fontStretch",
    "fontStyle", "fontVariant", "fontVariantCaps", "fontWeight", "height",
    "hyphens", "inlineSize", "inset", "insetBlock", "insetBlockEnd",
    "insetBlockStart", "insetInline", "insetInlineEnd", "insetInlineStart",
    "isolation", "left", "letterSpacing", "lineHeight", "marginBottom", "marginLeft",
    "marginRight", "marginTop", "maskImage", "maxHeight", "maxWidth", "minHeight", "minWidth",
    "mixBlendMode", "objectFit", "objectPosition", "opacity", "order", "outline",
    "outlineColor", "outlineOffset", "outlineStyle", "outlineWidth", "overflow",
    "overflowClipMargin", "overflowX", "overflowY", "paddingBottom", "paddingLeft", "paddingRight",
    "paddingTop", "perspective", "pointerEvents", "position", "right", "rotate",
    "scale", "textAlign",
    "textDecoration", "textDecorationLine", "textIndent", "textOverflow",
    "textShadow", "textTransform", "textWrap", "textWrapStyle", "top", "transform", "transitionDuration",
    "transitionProperty", "transitionTimingFunction", "translate", "unicodeBidi",
    "verticalAlign",
    "visibility", "webkitBackgroundClip", "webkitClipPath", "webkitHyphens",
    "webkitLineClamp", "webkitMaskImage", "webkitTextFillColor",
    "webkitTextStrokeColor", "webkitTextStrokeWidth", "whiteSpace", "width", "willChange", "wordBreak",
    "wordSpacing", "zIndex"
  ];

  var PSEUDO_PROPS = [
    "content", "position", "opacity", "display", "width", "height", "top",
    "right", "bottom", "left", "backgroundColor", "backgroundImage",
    "background", "borderRadius", "transform", "visibility", "zIndex",
    "translate", "scale", "rotate", "filter", "fontSize", "maskImage"
  ];

  var STATE_PSEUDOS = [
    "hover", "active", "focus", "focus-within", "focus-visible", "target",
    "target-within", "checked", "indeterminate", "disabled", "required",
    "invalid", "user-invalid", "user-valid", "in-range", "out-of-range",
    "placeholder-shown", "default", "open", "autofill", "-webkit-autofill",
    "popover-open", "modal", "fullscreen", "-webkit-full-screen",
    "picture-in-picture", "playing", "buffering", "seeking", "muted",
    "volume-locked"
  ];

  var NS_MAP = {
    "http://www.w3.org/1999/xhtml": 0,
    "http://www.w3.org/2000/svg": 1,
    "http://www.w3.org/1998/Math/MathML": 2
  };

  var LAST_WORD_TAGS = new Set(["P", "LI", "DD", "BLOCKQUOTE", "FIGCAPTION"]);
  var NO_TEXT_TAGS = new Set(["style", "script", "noscript", "template"]);
  var NO_CONTAINMENT_DISPLAYS = new Set([
    "inline", "inline flow", "contents", "table-row", "table-row-group",
    "table-header-group", "table-footer-group", "table-column",
    "table-column-group", "ruby", "ruby-base", "ruby-text",
    "ruby-base-container", "ruby-text-container"
  ]);
  var SEL_ERR = 0xFFFFFFFF;
  var containerProbeSeq = 0;

  function snapNum(v) {
    return typeof v === 'number' && Number.isFinite(v) ? v : 0;
  }

  function rect4(r) {
    return [snapNum(r.x), snapNum(r.y), snapNum(r.width), snapNum(r.height)];
  }

  function rendersNoText(el) {
    if (NO_TEXT_TAGS.has(String(el.localName || '').toLowerCase())) return true;
    var cs = getComputedStyle(el);
    if (!cs || cs.display === 'none') return true;
    return String(cs.contentVisibility || '').toLowerCase() === 'hidden'
      && !NO_CONTAINMENT_DISPLAYS.has(String(cs.display || '').toLowerCase().trim());
  }

  function ownTextRects(el) {
    var out = [];
    var children = el.childNodes;
    for (var i = 0; i < children.length; i++) {
      var child = children[i];
      if (child.nodeType !== 3) continue;
      if (!String(child.textContent || '').trim()) continue;
      var range = document.createRange();
      range.selectNodeContents(child);
      var rects = range.getClientRects();
      for (var j = 0; j < rects.length; j++) {
        var r = rects[j];
        if (r.width >= 1 && r.height >= 1) out.push(r);
      }
      if (typeof range.detach === 'function') range.detach();
    }
    return out;
  }

  function directTextRectOf(rects) {
    if (!rects.length) return null;
    var left = rects[0].left;
    var top = rects[0].top;
    var right = rects[0].right;
    var bottom = rects[0].bottom;
    for (var i = 1; i < rects.length; i++) {
      var r = rects[i];
      if (r.left < left) left = r.left;
      if (r.top < top) top = r.top;
      if (r.right > right) right = r.right;
      if (r.bottom > bottom) bottom = r.bottom;
    }
    return [snapNum(left), snapNum(top), snapNum(right - left), snapNum(bottom - top)];
  }

  function collectTextNodesBackward(node, out) {
    for (var child = node.lastChild; child; child = child.previousSibling) {
      if (child.nodeType === 3) {
        out.push(child);
      } else if (child.nodeType === 1 && !rendersNoText(child)) {
        collectTextNodesBackward(child, out);
      }
    }
  }

  function lastWordRects(el) {
    var nodes = [];
    collectTextNodesBackward(el, nodes);
    var isSpace = function (c) { return c === '\u0085' || (c !== '\uFEFF' && /\s/.test(c)); };
    var isInk = function (c) { return !isSpace(c) && c !== '\u00AD' && c !== '\u200B'; };
    var words = [];
    var end = null;
    var start = null;
    for (var nIdx = 0; nIdx < nodes.length && words.length < 2; nIdx++) {
      var node = nodes[nIdx];
      var data = node.data || '';
      for (var i = data.length - 1; i >= 0; i--) {
        var c = data[i];
        if (isSpace(c)) {
          if (end) {
            words.push([start, end]);
            end = null;
            start = null;
            if (words.length === 2) break;
          }
        } else if (isInk(c)) {
          if (!end) end = [node, i + 1];
          start = [node, i];
        } else if (end) {
          start = [node, i];
        }
      }
    }
    if (end && words.length < 2) words.push([start, end]);
    if (words.length < 2) return null;

    var lowest = function (pair) {
      var range = document.createRange();
      range.setStart(pair[0][0], pair[0][1]);
      range.setEnd(pair[1][0], pair[1][1]);
      var best = null;
      var rects = range.getClientRects();
      for (var j = 0; j < rects.length; j++) {
        var r = rects[j];
        if (r.width >= 1 && r.height >= 1 && (!best || r.top >= best.top)) best = r;
      }
      if (typeof range.detach === 'function') range.detach();
      return best;
    };
    var last = lowest(words[0]);
    var before = lowest(words[1]);
    return last && before ? [before, last] : null;
  }

  function collectStates(ids, shadowRoots) {
    var states = new Map();
    var scopes = [document];
    for (var s = 0; s < shadowRoots.length; s++) scopes.push(shadowRoots[s]);
    var record = function (selector, name) {
      for (var i = 0; i < scopes.length; i++) {
        var list;
        try { list = scopes[i].querySelectorAll(selector); } catch (_) { return; }
        for (var j = 0; j < list.length; j++) {
          var id = ids.get(list[j]);
          if (!id) continue;
          var arr = states.get(id);
          if (!arr) { arr = []; states.set(id, arr); }
          arr.push(name);
        }
      }
    };
    for (var k = 0; k < STATE_PSEUDOS.length; k++) {
      record(':' + STATE_PSEUDOS[k], STATE_PSEUDOS[k]);
    }
    record(':not(:defined)', 'undefined');
    return states;
  }

  function collectRunningAnimations(ids, shadowRoots) {
    var animated = new Map();
    var scopes = [document];
    for (var s = 0; s < shadowRoots.length; s++) scopes.push(shadowRoots[s]);
    for (var i = 0; i < scopes.length; i++) {
      var scope = scopes[i];
      if (typeof scope.getAnimations !== 'function') continue;
      var anims;
      try { anims = scope.getAnimations(); } catch (_) { continue; }
      for (var j = 0; j < anims.length; j++) {
        var anim = anims[j];
        if (!anim || (anim.playState !== 'running' && anim.playState !== 'pending')) continue;
        var effect = anim.effect;
        if (!effect || !effect.target) continue;
        var id = ids.get(effect.target);
        if (!id) continue;
        var props = animated.get(id);
        if (!props) { props = new Set(); animated.set(id, props); }
        if (typeof anim.transitionProperty === 'string' && anim.transitionProperty) {
          props.add(anim.transitionProperty);
        }
        if (typeof effect.getKeyframes === 'function') {
          try {
            var frames = effect.getKeyframes();
            for (var f = 0; f < frames.length; f++) {
              var keys = Object.keys(frames[f]);
              for (var k = 0; k < keys.length; k++) {
                var key = keys[k];
                if (key !== 'offset' && key !== 'computedOffset' && key !== 'easing' && key !== 'composite') {
                  props.add(key);
                }
              }
            }
          } catch (_) {}
        }
      }
    }
    var out = new Map();
    animated.forEach(function (set, id) {
      out.set(id, Array.from(set));
    });
    return out;
  }

  function styleRuleAppliesToLiveMatches(rule, matches) {
    var style = rule && rule.style;
    if (!style || !matches || !matches.length || typeof getComputedStyle !== 'function') return false;
    var seq = ++containerProbeSeq;
    var property = '--ewe-container-probe-' + seq + '-' + Math.random().toString(36).slice(2);
    var value = 'ewe-container-active-' + seq;
    var prevVal = style.getPropertyValue(property);
    var prevPrio = style.getPropertyPriority(property);
    try { style.setProperty(property, value, 'important'); } catch (_) { return false; }
    try {
      for (var i = 0; i < matches.length; i++) {
        try {
          var computed = getComputedStyle(matches[i]);
          if (computed && computed.getPropertyValue(property).trim() === value) return true;
        } catch (_) {}
      }
      return false;
    } finally {
      if (prevVal) style.setProperty(property, prevVal, prevPrio);
      else style.removeProperty(property);
    }
  }

  function collectLinkedStylesheets() {
    var parts = [];
    var seen = new Set();
    var skippedCrossOrigin = 0;
    var appendRules = function (rules, inContainer) {
      for (var i = 0; i < rules.length; i++) {
        var rule = rules[i];
        if (rule.styleSheet) {
          appendSheet(rule.styleSheet);
          continue;
        }
        if (rule.selectorText) {
          var matches = null;
          try { matches = Array.from(document.querySelectorAll(rule.selectorText)); } catch (_) { matches = null; }
          if (matches && matches.length > 0 && (!inContainer || styleRuleAppliesToLiveMatches(rule, matches))) {
            parts.push(rule.cssText || '');
          }
          continue;
        }
        if (rule.cssRules && rule.cssRules.length) {
          var isContainer = typeof rule.conditionText === 'string' && String(rule.cssText || '').indexOf('@container') === 0;
          appendRules(Array.from(rule.cssRules), inContainer || isContainer);
        }
      }
    };
    var appendSheet = function (sheet) {
      if (!sheet || seen.has(sheet)) return;
      seen.add(sheet);
      var rules;
      try {
        rules = Array.from(sheet.cssRules || sheet.rules || []);
      } catch (_) {
        skippedCrossOrigin++;
        return;
      }
      appendRules(rules, false);
    };
    var sheets = document.styleSheets || [];
    for (var i = 0; i < sheets.length; i++) {
      var sheet = sheets[i];
      var owner = sheet.ownerNode;
      if (owner && owner.tagName === 'LINK') {
        appendSheet(sheet);
      }
    }
    return { cssText: parts.join('\n'), skippedCrossOrigin: skippedCrossOrigin };
  }

  function textWrapPrettySupported() {
    try {
      return !!(CSS && typeof CSS.supports === 'function' && CSS.supports('text-wrap', 'pretty'));
    } catch (_) {
      return false;
    }
  }

  // Isolated handle registry for live probe queries.
  var probeEls = [null];
  var probeIds = new WeakMap();
  var probeCsCache = [null];
  var lastCapture = null;

  function resetProbeRegistry() {
    probeEls.length = 1;
    probeCsCache.length = 1;
    probeIds = new WeakMap();
  }

  function internProbe(el) {
    if (!el) return 0;
    var id = probeIds.get(el);
    if (id === undefined) {
      id = probeEls.length;
      probeEls.push(el);
      probeCsCache.push(null);
      probeIds.set(el, id);
    }
    return id;
  }

  function isOverlayElement(el) {
    if (!el || typeof el.getAttribute !== 'function') return false;
    if (el.getAttribute('data-ewe-overlay') === 'true') return true;
    return typeof el.closest === 'function' && !!el.closest('[data-ewe-overlay="true"]');
  }

  var snapshotApi = {
    STYLE_PROPS: STYLE_PROPS,
    PSEUDO_PROPS: PSEUDO_PROPS,
    STATE_PSEUDOS: STATE_PSEUDOS,

    idOf: function (el, capture) {
      if (!el || !capture || !capture.ids) return 0;
      return capture.ids.get(el) || 0;
    },

    capture: function (options) {
      var opts = options || {};
      var t0 = performance && typeof performance.now === 'function' ? performance.now() : 0;
      var maxElements = opts.maxElements;
      var maxBytes = opts.maxBytes;
      var maxShadowDepth = opts.maxShadowDepth;
      if (typeof maxElements !== 'number' || maxElements < 1) {
        return { error: 'invalid maxElements limit' };
      }
      if (typeof maxBytes !== 'number' || maxBytes < 1) {
        return { error: 'invalid maxBytes limit' };
      }
      if (typeof maxShadowDepth !== 'number' || maxShadowDepth < 0) {
        return { error: 'invalid maxShadowDepth limit' };
      }
      var root = document.documentElement;
      if (!root) return { error: 'no document element' };

      // Stage 1: assign light-DOM element ids in document order.
      var elements = [null];
      var depths = [0];
      var ids = new WeakMap();
      var stack = [root];
      while (stack.length) {
        var el = stack.pop();
        if (isOverlayElement(el) || (opts.exclude && opts.exclude(el))) continue;
        var id = elements.length;
        if (id > maxElements) {
          return { error: 'page has more than ' + maxElements + ' elements' };
        }
        elements.push(el);
        depths.push(0);
        ids.set(el, id);
        var kids = el.children;
        for (var i = kids.length - 1; i >= 0; i--) stack.push(kids[i]);
      }

      // Stage 1b: open shadow trees after all light-DOM elements so light ids never shift.
      var shadowHosts = new Map();
      var shadowRoots = [];
      var droppedShadowTrees = 0;
      var truncated = false;
      var truncationReason = null;

      shadowWalk: for (var idx = 1; idx < elements.length; idx++) {
        var host = elements[idx];
        var sr = null;
        try { sr = host.shadowRoot; } catch (_) { sr = null; }
        if (!sr) continue;
        var hostDepth = depths[idx];
        if (hostDepth >= maxShadowDepth) {
          droppedShadowTrees++;
          truncated = true;
          if (!truncationReason) {
            truncationReason = 'open shadow tree exceeded max shadow depth ' + maxShadowDepth;
          }
          continue;
        }
        var hostId = idx;
        var mark = elements.length;
        var shadowStack = [];
        var tops = sr.children;
        for (var t = tops.length - 1; t >= 0; t--) shadowStack.push(tops[t]);
        while (shadowStack.length) {
          var sel = shadowStack.pop();
          if (isOverlayElement(sel) || (opts.exclude && opts.exclude(sel))) continue;
          if (elements.length > maxElements) {
            var dropped = elements.splice(mark);
            depths.splice(mark);
            for (var dIdx = 0; dIdx < dropped.length; dIdx++) ids.delete(dropped[dIdx]);
            droppedShadowTrees++;
            truncated = true;
            truncationReason = 'open shadow tree exceeded max elements ' + maxElements;
            break shadowWalk;
          }
          ids.set(sel, elements.length);
          elements.push(sel);
          depths.push(hostDepth + 1);
          var skids = sel.children;
          for (var sk = skids.length - 1; sk >= 0; sk--) shadowStack.push(skids[sk]);
        }
        for (var topIdx = 0; topIdx < tops.length; topIdx++) {
          shadowHosts.set(tops[topIdx], hostId);
        }
        shadowRoots.push(sr);
      }

      // Stage 2: intern style strings and record element facts.
      var strings = [];
      var stringIndex = new Map();
      var intern = function (v) {
        var s = v == null ? '' : String(v);
        var existing = stringIndex.get(s);
        if (existing === undefined) {
          existing = strings.length;
          strings.push(s);
          stringIndex.set(s, existing);
        }
        return existing;
      };

      var states = collectStates(ids, shadowRoots);
      var animated = collectRunningAnimations(ids, shadowRoots);
      var els = new Array(elements.length - 1);

      for (var eid = 1; eid < elements.length; eid++) {
        var cur = elements[eid];
        var tag = cur.tagName;
        var rec = { t: tag };
        var nsUri = cur.namespaceURI || '';
        var ns = NS_MAP[nsUri];
        if (ns === undefined) {
          rec.n = 3;
          rec.nu = nsUri;
        } else if (ns !== 0) {
          rec.n = ns;
        }
        var parent = cur.parentElement;
        if (parent) rec.p = ids.get(parent) || 0;
        var sh = shadowHosts.get(cur);
        if (sh) rec.sh = sh;
        if (depths[eid] > 0) rec.sd = depths[eid];
        var slot = cur.assignedSlot;
        if (slot) {
          var slotId = ids.get(slot);
          if (slotId) rec.as = slotId;
        }
        var c = [];
        var childNodes = cur.childNodes;
        for (var ci = 0; ci < childNodes.length; ci++) {
          var cn = childNodes[ci];
          if (cn.nodeType === 1) {
            var cid = ids.get(cn);
            if (cid) c.push(cid);
          } else if (cn.nodeType === 3) {
            var textData = cn.textContent || '';
            c.push(textData);
            if (rec.ts === undefined && textData.trim() && cn.assignedSlot) {
              var tSlotId = ids.get(cn.assignedSlot);
              if (tSlotId) rec.ts = tSlotId;
            }
          } else if (cn.nodeType === 4) {
            c.push([cn.textContent || '']);
          }
        }
        rec.c = c;
        if (typeof cur.getAttributeNames === 'function') {
          var attrNames = cur.getAttributeNames();
          if (attrNames.length) {
            var attrs = new Array(attrNames.length);
            for (var ai = 0; ai < attrNames.length; ai++) {
              attrs[ai] = [attrNames[ai], cur.getAttribute(attrNames[ai]) || ''];
            }
            rec.a = attrs;
          }
        }
        var cs = getComputedStyle(cur);
        var styleVals = new Array(STYLE_PROPS.length);
        for (var sp = 0; sp < STYLE_PROPS.length; sp++) {
          styleVals[sp] = intern(cs ? cs[STYLE_PROPS[sp]] : '');
        }
        rec.s = styleVals;

        var pseudos = [['b', '::before'], ['f', '::after']];
        for (var pi = 0; pi < pseudos.length; pi++) {
          var ps = null;
          try { ps = getComputedStyle(cur, pseudos[pi][1]); } catch (_) { continue; }
          if (!ps) continue;
          var content = ps.content;
          if (content == null || content === '' || content === 'none') continue;
          var pVals = new Array(PSEUDO_PROPS.length);
          for (var pp = 0; pp < PSEUDO_PROPS.length; pp++) {
            pVals[pp] = intern(ps[PSEUDO_PROPS[pp]]);
          }
          rec[pseudos[pi][0]] = pVals;
        }
        if ((tag === 'INPUT' || tag === 'TEXTAREA') && cur.getAttribute('placeholder')) {
          var phStyle = null;
          try { phStyle = getComputedStyle(cur, '::placeholder'); } catch (_) { phStyle = null; }
          if (phStyle) rec.ph = intern(phStyle.color);
        }
        if (typeof cur.getBoundingClientRect === 'function') {
          rec.r = rect4(cur.getBoundingClientRect());
        }
        rec.m = [
          snapNum(cur.clientWidth), snapNum(cur.clientHeight), snapNum(cur.clientLeft),
          snapNum(cur.scrollWidth), snapNum(cur.scrollLeft),
          snapNum(cur.offsetWidth), snapNum(cur.offsetHeight),
          snapNum(cur.scrollHeight)
        ];
        rec.v = typeof cur.checkVisibility === 'function'
          ? (cur.checkVisibility({ checkOpacity: false, checkVisibilityCSS: true }) ? 1 : 0)
          : -1;
        var own = ownTextRects(cur);
        var dtr = directTextRectOf(own);
        if (dtr) rec.d = dtr;
        if (own.length) {
          var dl = new Array(own.length);
          for (var oi = 0; oi < own.length; oi++) dl[oi] = rect4(own[oi]);
          rec.dl = dl;
        }
        if (LAST_WORD_TAGS.has(tag)) {
          var lw = lastWordRects(cur);
          if (lw) rec.lw = [rect4(lw[0]), rect4(lw[1])];
        }
        if (cur.isContentEditable) rec.e = true;
        if (cur.hidden) rec.h = true;
        var st = states.get(eid);
        if (st) rec.st = st;
        var an = animated.get(eid);
        if (an && an.length) rec.an = an;
        if (tag === 'IMG' || tag === 'VIDEO' || tag === 'CANVAS' || tag === 'PICTURE') {
          var md = {
            nw: cur.naturalWidth || 0,
            nh: cur.naturalHeight || 0,
            vw: cur.videoWidth || 0,
            vh: cur.videoHeight || 0,
            w: typeof cur.width === 'number' ? cur.width : 0,
            h: typeof cur.height === 'number' ? cur.height : 0,
            cur: cur.currentSrc || '',
            src: typeof cur.src === 'string' ? cur.src : ''
          };
          if (tag === 'IMG' && typeof cur.complete === 'boolean') md.cp = cur.complete;
          if (tag === 'VIDEO' && typeof cur.readyState === 'number') md.rs = cur.readyState;
          rec.md = md;
        }
        els[eid - 1] = rec;
      }

      var body = document.body;
      var bodyInnerText = null;
      if (body && typeof body.innerText === 'string') bodyInnerText = body.innerText;
      var linked = collectLinkedStylesheets();
      var elapsedMs = (performance && typeof performance.now === 'function')
        ? (performance.now() - t0)
        : 0;

      var snapshot = {
        v: 1,
        hostname: location.hostname || '',
        quirks: document.compatMode === 'BackCompat',
        innerWidth: snapNum(window.innerWidth),
        innerHeight: snapNum(window.innerHeight),
        scrollX: snapNum(window.scrollX),
        scrollY: snapNum(window.scrollY),
        linkedCss: linked.cssText,
        prettyWrap: textWrapPrettySupported(),
        styleProps: STYLE_PROPS,
        pseudoProps: PSEUDO_PROPS,
        strings: strings,
        els: els,
        documentElement: ids.get(root) || 0,
        body: body ? (ids.get(body) || 0) : 0,
        bodyInnerText: bodyInnerText,
        hits: opts.hits || [],
        droppedShadowTrees: droppedShadowTrees,
        truncated: truncated,
        truncationReason: truncationReason,
        elapsedMs: elapsedMs
      };

      var json = JSON.stringify(snapshot);
      if (json.length > maxBytes) {
        return { error: 'snapshot is ' + json.length + ' bytes (limit ' + maxBytes + ')' };
      }
      var capture = {
        json: json,
        elements: elements,
        ids: ids,
        stats: {
          elements: elements.length - 1,
          bytes: json.length,
          ms: elapsedMs,
          droppedShadowTrees: droppedShadowTrees
        }
      };
      lastCapture = capture;
      return capture;
    },

    captureJson: function (options) {
      var cap = this.capture(options);
      if (cap && cap.error) return JSON.stringify({ error: String(cap.error) });
      return cap.json;
    },

    answer: function (needs, capture) {
      var cap = capture || lastCapture;
      var hits = [];
      var points = (needs && needs.hitTests) || [];
      for (var i = 0; i < points.length; i++) {
        var x = points[i][0];
        var y = points[i][1];
        hits.push(probeApi.hitTest(x, y, cap));
      }
      return { hits: hits };
    }
  };

  var probeApi = {
    SEL_ERR: SEL_ERR,
    reset: resetProbeRegistry,
    intern: internProbe,

    queryAll: function (rootHandle, selector) {
      try {
        var scope = rootHandle ? (probeEls[rootHandle] || null) : document;
        if (!scope) return [];
        var list = scope.querySelectorAll(selector);
        var out = new Array(list.length);
        for (var i = 0; i < list.length; i++) out[i] = internProbe(list[i]);
        return out;
      } catch (_) {
        return [SEL_ERR];
      }
    },

    hitTest: function (x, y, capture) {
      var cap = capture || lastCapture;
      var rawTopEl = document.elementFromPoint(x, y);
      var rawStackEls = typeof document.elementsFromPoint === 'function'
        ? Array.from(document.elementsFromPoint(x, y))
        : (rawTopEl ? [rawTopEl] : []);
      var stackEls = [];
      for (var si = 0; si < rawStackEls.length; si++) {
        if (!isOverlayElement(rawStackEls[si])) stackEls.push(rawStackEls[si]);
      }
      var topEl = (rawTopEl && !isOverlayElement(rawTopEl)) ? rawTopEl : (stackEls[0] || null);
      var idFor = function (el) {
        if (!el) return 0;
        if (cap && cap.ids) return cap.ids.get(el) || 0;
        return internProbe(el);
      };
      var stack = [];
      for (var i = 0; i < stackEls.length; i++) {
        var sid = idFor(stackEls[i]);
        if (sid) stack.push(sid);
      }
      var topAuthorId = null;
      if (topEl && typeof topEl.getAttribute === 'function') {
        var rawId = topEl.getAttribute('id');
        if (rawId) topAuthorId = rawId;
      }
      return {
        x: snapNum(x),
        y: snapNum(y),
        top: idFor(topEl),
        stack: stack,
        top_tag: topEl ? String(topEl.tagName || '') : null,
        top_author_id: topAuthorId
      };
    },

    linkedStylesheetText: function () {
      return collectLinkedStylesheets();
    },

    lastWordRects: function (id) {
      var cap = lastCapture;
      var el = cap && cap.elements ? (cap.elements[id] || null) : (probeEls[id] || null);
      if (!el) return { elementId: id, rects: [] };
      var lw = lastWordRects(el);
      if (!lw) return { elementId: id, rects: [] };
      var rects = [];
      for (var i = 0; i < lw.length; i++) {
        var r = lw[i];
        rects.push({ x: snapNum(r.x), y: snapNum(r.y), width: snapNum(r.width), height: snapNum(r.height) });
      }
      return { elementId: id, rects: rects };
    }
  };

  g.__eweSnapshot = snapshotApi;
  g.__eweProbe = probeApi;
  return true;
})();"#;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSnapshotPayload {
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    v: u32,
    #[serde(default)]
    hostname: String,
    #[serde(default)]
    quirks: bool,
    #[serde(default)]
    inner_width: f64,
    #[serde(default)]
    inner_height: f64,
    #[serde(default)]
    scroll_x: f64,
    #[serde(default)]
    scroll_y: f64,
    #[serde(default)]
    linked_css: String,
    #[serde(default)]
    pretty_wrap: bool,
    #[serde(default)]
    style_props: Vec<String>,
    #[serde(default)]
    pseudo_props: Vec<String>,
    #[serde(default)]
    strings: Vec<String>,
    #[serde(default)]
    els: Vec<RawElement>,
    #[serde(default)]
    document_element: u32,
    #[serde(default)]
    body: u32,
    #[serde(default)]
    body_inner_text: Option<String>,
    #[serde(default)]
    hits: Vec<ProbeHitTestResult>,
    #[serde(default)]
    dropped_shadow_trees: usize,
    #[serde(default)]
    truncated: bool,
    #[serde(default)]
    truncation_reason: Option<String>,
    #[serde(default)]
    elapsed_ms: f64,
}

#[derive(Deserialize)]
struct RawElement {
    t: String,
    #[serde(default)]
    n: Option<u8>,
    #[serde(default)]
    nu: Option<String>,
    #[serde(default)]
    p: u32,
    #[serde(default)]
    sh: u32,
    #[serde(default)]
    sd: usize,
    #[serde(default, rename = "as")]
    assigned_slot: u32,
    #[serde(default)]
    ts: u32,
    #[serde(default)]
    c: Vec<Value>,
    #[serde(default)]
    a: Vec<(String, String)>,
    #[serde(default)]
    s: Vec<usize>,
    #[serde(default)]
    b: Option<Vec<usize>>,
    #[serde(default)]
    f: Option<Vec<usize>>,
    #[serde(default)]
    ph: Option<usize>,
    #[serde(default)]
    r: Option<[f64; 4]>,
    #[serde(default)]
    m: Option<[f64; 8]>,
    #[serde(default = "default_visibility")]
    v: i8,
    #[serde(default)]
    d: Option<[f64; 4]>,
    #[serde(default)]
    dl: Vec<[f64; 4]>,
    #[serde(default)]
    lw: Vec<[f64; 4]>,
    #[serde(default)]
    st: Vec<String>,
    #[serde(default)]
    an: Vec<String>,
    #[serde(default)]
    md: Option<RawMediaData>,
    #[serde(default)]
    e: bool,
    #[serde(default)]
    h: bool,
}

fn default_visibility() -> i8 {
    -1
}

#[derive(Deserialize)]
struct RawMediaData {
    #[serde(default)]
    nw: u32,
    #[serde(default)]
    nh: u32,
    #[serde(default)]
    vw: u32,
    #[serde(default)]
    vh: u32,
    #[serde(default)]
    w: u32,
    #[serde(default)]
    h: u32,
    #[serde(default)]
    cur: String,
    #[serde(default)]
    src: String,
    #[serde(default)]
    cp: Option<bool>,
    #[serde(default)]
    rs: Option<u32>,
}

/// Parse a raw JSON snapshot payload into a typed [`SnapshotDom`].
///
/// This pure parser validates configured byte, element, and shadow-depth limits,
/// resolves interned style strings against the string pool, and preserves
/// truncation metadata explicitly.
///
/// # Errors
/// Returns [`BrowserError::Json`] when `raw_json` is not valid JSON, or
/// [`BrowserError::Protocol`] when limits are invalid, the payload reports an
/// in-page error, the byte cap is exceeded, or an interned style index is out of bounds.
pub fn parse_snapshot_dom(raw_json: &str, limits: &SnapshotDomLimits) -> Result<SnapshotDom> {
    limits.validate()?;

    let byte_count = raw_json.len();
    if byte_count > limits.max_bytes {
        return Err(BrowserError::Protocol {
            code: 0,
            message: format!(
                "snapshot is {byte_count} bytes (limit {} bytes)",
                limits.max_bytes
            ),
        });
    }

    let raw: RawSnapshotPayload = serde_json::from_str(raw_json)?;
    if let Some(error) = raw.error {
        return Err(BrowserError::Protocol {
            code: 0,
            message: error,
        });
    }

    let mut truncated = raw.truncated;
    let mut truncation_reason = raw.truncation_reason;
    let mut dropped_shadow_trees = raw.dropped_shadow_trees;

    let mut elements = Vec::with_capacity(raw.els.len().min(limits.max_elements));
    for (idx, raw_el) in raw.els.into_iter().enumerate() {
        if elements.len() >= limits.max_elements {
            truncated = true;
            if truncation_reason.is_none() {
                truncation_reason = Some(format!(
                    "element count exceeded limit {}",
                    limits.max_elements
                ));
            }
            break;
        }
        if raw_el.sd > limits.max_shadow_depth {
            truncated = true;
            dropped_shadow_trees = dropped_shadow_trees.saturating_add(1);
            if truncation_reason.is_none() {
                truncation_reason = Some(format!(
                    "shadow element depth {} exceeded limit {}",
                    raw_el.sd, limits.max_shadow_depth
                ));
            }
            continue;
        }

        let id = u32::try_from(idx + 1).map_err(|_| BrowserError::Protocol {
            code: 0,
            message: "snapshot element id overflowed u32".into(),
        })?;
        let element = decode_element(
            id,
            raw_el,
            &raw.style_props,
            &raw.pseudo_props,
            &raw.strings,
        )?;
        elements.push(element);
    }

    let stats = SnapshotStats {
        element_count: elements.len(),
        byte_count,
        elapsed_ms: raw.elapsed_ms,
        dropped_shadow_trees,
    };

    Ok(SnapshotDom {
        version: raw.v,
        hostname: raw.hostname,
        quirks: raw.quirks,
        inner_width: raw.inner_width,
        inner_height: raw.inner_height,
        scroll_x: raw.scroll_x,
        scroll_y: raw.scroll_y,
        document_element_id: non_zero_id(raw.document_element),
        body_id: non_zero_id(raw.body),
        body_inner_text: raw.body_inner_text,
        linked_css: raw.linked_css,
        pretty_wrap: raw.pretty_wrap,
        style_props: raw.style_props,
        pseudo_props: raw.pseudo_props,
        strings: raw.strings,
        elements,
        hits: raw.hits,
        stats,
        truncated,
        truncation_reason,
    })
}

fn decode_element(
    id: u32,
    raw: RawElement,
    style_props: &[String],
    pseudo_props: &[String],
    strings: &[String],
) -> Result<SnapshotElement> {
    let namespace = match raw.n {
        None | Some(0) => XHTML_NS.to_owned(),
        Some(1) => SVG_NS.to_owned(),
        Some(2) => MATHML_NS.to_owned(),
        Some(_) => raw.nu.unwrap_or_default(),
    };

    let mut child_ids = Vec::new();
    let mut own_text = String::new();
    for entry in raw.c {
        if let Some(cid) = entry.as_u64().and_then(|v| u32::try_from(v).ok()) {
            child_ids.push(cid);
        } else if let Some(text) = entry.as_str() {
            own_text.push_str(text);
        } else if let Some(cdata) = entry
            .as_array()
            .and_then(|arr| arr.first())
            .and_then(Value::as_str)
        {
            own_text.push_str(cdata);
        }
    }

    let styles = resolve_style_map(style_props, &raw.s, strings)?;
    let before_styles = match raw.b {
        Some(indices) => Some(resolve_style_map(pseudo_props, &indices, strings)?),
        None => None,
    };
    let after_styles = match raw.f {
        Some(indices) => Some(resolve_style_map(pseudo_props, &indices, strings)?),
        None => None,
    };
    let placeholder_color = match raw.ph {
        Some(index) => Some(resolve_interned(strings, index)?.to_owned()),
        None => None,
    };

    let metrics = raw.m.map_or_default(|m| SnapshotElementMetrics {
        client_width: m[0],
        client_height: m[1],
        client_left: m[2],
        scroll_width: m[3],
        scroll_left: m[4],
        offset_width: m[5],
        offset_height: m[6],
        scroll_height: m[7],
    });

    let visible = match raw.v {
        1 => Some(true),
        0 => Some(false),
        _ => None,
    };

    let media = raw.md.map(|m| SnapshotMediaData {
        natural_width: m.nw,
        natural_height: m.nh,
        video_width: m.vw,
        video_height: m.vh,
        width: m.w,
        height: m.h,
        current_src: m.cur,
        src: m.src,
        complete: m.cp,
        ready_state: m.rs,
    });

    Ok(SnapshotElement {
        id,
        tag: raw.t,
        namespace,
        parent_id: non_zero_id(raw.p),
        shadow_host_id: non_zero_id(raw.sh),
        shadow_depth: raw.sd,
        assigned_slot_id: non_zero_id(raw.assigned_slot),
        text_slot_id: non_zero_id(raw.ts),
        child_ids,
        own_text,
        attributes: raw.a,
        style_indices: raw.s,
        styles,
        before_styles,
        after_styles,
        placeholder_color,
        rect: raw.r.map(rect_from_array),
        metrics,
        visible,
        direct_text_rect: raw.d.map(rect_from_array),
        direct_text_rects: raw.dl.into_iter().map(rect_from_array).collect(),
        last_word_rects: raw.lw.into_iter().map(rect_from_array).collect(),
        states: raw.st,
        animated_properties: raw.an,
        media,
        content_editable: raw.e,
        hidden: raw.h,
    })
}

fn resolve_style_map(
    props: &[String],
    indices: &[usize],
    strings: &[String],
) -> Result<BTreeMap<String, String>> {
    let mut map = BTreeMap::new();
    for (prop, &index) in props.iter().zip(indices.iter()) {
        let value = resolve_interned(strings, index)?;
        map.insert(prop.clone(), value.to_owned());
    }
    Ok(map)
}

fn resolve_interned(strings: &[String], index: usize) -> Result<&str> {
    strings
        .get(index)
        .map(String::as_str)
        .ok_or_else(|| BrowserError::Protocol {
            code: 0,
            message: format!(
                "interned style index {index} out of bounds for pool of length {}",
                strings.len()
            ),
        })
}

const fn non_zero_id(id: u32) -> Option<u32> {
    if id == 0 {
        None
    } else {
        Some(id)
    }
}

const fn rect_from_array(values: [f64; 4]) -> Rect {
    Rect {
        x: values[0],
        y: values[1],
        width: values[2],
        height: values[3],
    }
}
