// Apply EWF1 message frames to the browser node registry.
import { ViewRecovery } from "./foundation-ui-recovery.js";
import { bindLiveMounts } from "./foundation-ui-live.js";
import { bindChartSurface, isChartCanvas, subscribeThemeChanges } from "./foundation-ui-charts.js";
import * as wire from "./foundation-ui-wire.js";
import * as vocab from "./foundation-ui-vocab.js";
import * as registryBehaviours from "./foundation-ui-behaviours.js";
import { NodeRegistry, Patcher } from "./foundation-wasm-ui.js";

const asBytes = input => ArrayBuffer.isView(input)
  ? new Uint8Array(input.buffer, input.byteOffset, input.byteLength)
  : new Uint8Array(input);
const utf8 = new TextDecoder("utf-8", { fatal: true });
const defaultFrameBytes = 4 * 1024 * 1024;

function namedInlineScrollContainers(root) {
  const selector = ".ewe-preserve-inline-scroll[id]";
  const containers = Array.from(root.querySelectorAll?.(selector) ?? []);
  if (root.matches?.(selector)) containers.unshift(root);
  return containers;
}

function preserveInlineScroll(previous, replacement) {
  const oldContainers = namedInlineScrollContainers(previous);
  if (oldContainers.length === 0) return undefined;
  const positions = new Map(oldContainers
    .map(node => [node.id, { scrollLeft: node.scrollLeft, tagName: node.tagName }]));
  const containers = namedInlineScrollContainers(replacement);
  return () => {
    for (const container of containers) {
      const old = positions.get(container.id);
      if (old?.tagName === container.tagName) container.scrollLeft = old.scrollLeft;
    }
  };
}

export function isFrame(input) {
  const b = asBytes(input);
  return b.length >= 8 && b[4] === 69 && b[5] === 87 && b[6] === 70 && b[7] === 49;
}

// Read length-prefixed frames without retaining consumed transport chunks.
class FrameSplitter {
  constructor(limit) {
    this.limit = limit;
    this.prefix = new Uint8Array(4);
    this.used = 0;
    this.frame = null;
  }
  *push(input) {
    const bytes = asBytes(input);
    let cursor = 0;
    while (cursor < bytes.length) {
      const dest = this.frame ?? this.prefix;
      const count = Math.min(dest.length - this.used, bytes.length - cursor);
      dest.set(bytes.subarray(cursor, cursor + count), this.used);
      this.used += count;
      cursor += count;
      if (this.used !== dest.length) continue;
      this.used = 0;
      if (this.frame) {
        this.frame = null;
        if (!isFrame(dest)) throw new Error("Invalid EWF1 identifier");
        yield dest;
      } else {
        const size = new DataView(dest.buffer).getUint32(0, true);
        if (size < 8 || size > this.limit) throw new RangeError("Invalid frame size");
        this.frame = new Uint8Array(size);
      }
    }
  }
  finish() {
    if (this.frame || this.used) throw new Error("Truncated frame");
  }
}

export function splitFrames(input, limit = defaultFrameBytes) {
  const splitter = new FrameSplitter(limit);
  const frames = Array.from(splitter.push(input));
  splitter.finish();
  return frames;
}

export async function* readFrames(body, limit = defaultFrameBytes) {
  const splitter = new FrameSplitter(limit);
  if (!body) throw new Error("Missing frame response body");
  const reader = body.getReader();
  let done = false;
  try {
    while (true) {
      const chunk = await reader.read();
      if (chunk.done) { splitter.finish(); done = true; break; }
      yield* splitter.push(chunk.value);
    }
  } finally {
    try { if (!done) await reader.cancel(); } finally { reader.releaseLock(); }
  }
}

// Raw initial responses use the HTTP message boundary. Action streams carry a length prefix.
export async function readViewResponse(response, limit = defaultFrameBytes) {
  if (!response.ok) throw new Error("View request failed with HTTP " + response.status);
  if (!response.body) throw new Error("Missing view response body");
  const reader = response.body.getReader();
  const chunks = [];
  let size = 0, complete = false;
  try {
    while (true) {
      const {done, value} = await reader.read();
      if (done) { complete = true; break; }
      size += value.byteLength;
      if (size > limit) throw new RangeError("View exceeds frame limit");
      chunks.push(value);
    }
  } finally {
    try { if (!complete) await reader.cancel(); } finally { reader.releaseLock(); }
  }
  const frame = new Uint8Array(size);
  let offset = 0;
  for (const chunk of chunks) { frame.set(chunk, offset); offset += chunk.byteLength; }
  if (!isFrame(frame)) throw new Error("Invalid view frame");
  return frame;
}

export function base64urlEncode(bytes) {
  let binary = "";
  for (const value of bytes) binary += String.fromCharCode(value);
  return btoa(binary).replaceAll("+", "-").replaceAll("/", "_").replace(/=+$/, "");
}

export function base64urlDecode(text) {
  return Uint8Array.from(atob(text.replaceAll("-", "+").replaceAll("_", "/")), c => c.charCodeAt(0));
}

// Generated readers normally trust their buffer. Bound vector lengths before walking them.
class CheckedBuffer extends wire.ByteBuffer {
  check(pos, length) {
    if (pos < 0 || length < 0 || pos + length > this.bytes().length) throw new Error("Truncated frame field");
  }
  readInt8(pos) { this.check(pos, 1); return super.readInt8(pos); }
  readUint8(pos) { this.check(pos, 1); return super.readUint8(pos); }
  readInt16(pos) { this.check(pos, 2); return super.readInt16(pos); }
  readUint16(pos) { this.check(pos, 2); return super.readUint16(pos); }
  readInt32(pos) { this.check(pos, 4); return super.readInt32(pos); }
  readUint32(pos) { this.check(pos, 4); return super.readUint32(pos); }
  __vector_len(pos) {
    const len = super.__vector_len(pos);
    this.check(super.__vector(pos), len);
    return len;
  }
  __string(pos, encoding) {
    const start = pos + this.readInt32(pos);
    this.check(start + 4, this.readInt32(start));
    return super.__string(pos, encoding);
  }
}

function vector(table, field, vtableOffset, Type, stats) {
  const count = table[field + "Length"]();
  const bb = table.bb;
  const offset = bb.__offset(table.bb_pos, vtableOffset);
  if (!offset) return new Type();
  const start = bb.__vector(table.bb_pos + offset);
  bb.check(start, count * Type.BYTES_PER_ELEMENT);
  if ((bb.bytes().byteOffset + start) % Type.BYTES_PER_ELEMENT === 0) {
    if (stats) stats.zeroCopyColumns++;
    return table[field + "Array"]?.() ?? new Type(bb.bytes().buffer, bb.bytes().byteOffset + start, count);
  }
  if (stats) stats.copiedColumns++;
  return Type.from({ length: count }, (_, i) => table[field](i));
}

function problem(code, fields = {}) {
  return Object.assign(new Error(code), { report: { code, ...fields } });
}

const utilityClasses = new WeakMap();
function applyClasses(node, classes) {
  const previous = utilityClasses.get(node) ?? [];
  for (const cls of previous) node.classList.remove(cls);
  const words = (classes ?? "").split(/\s+/).filter(Boolean);
  const shared = words.filter(word => !/^(ios|android|web)-/.test(word));
  const overrides = words.filter(word => word.startsWith("web-")).map(word => word.slice(4));
  const ordered = [...shared, ...overrides];
  const applied = [];
  for (const word of ordered) {
    if (!node.classList.contains(word)) {
      node.classList.add(word);
      applied.push(word);
    }
  }
  node.setAttribute("data-ewe-themed", "");
  for (const [prefix, categories, field] of [
    ["text-", ["color"], "color"], ["text-", ["font-size"], "font-size"],
    ["bg-", ["color"], "background"], ["p-", ["padding", "spacing"], "padding"],
  ]) {
    let value = "";
    for (const word of ordered) {
      const name = word.slice(prefix.length);
      if (!word.startsWith(prefix) || !/^[a-zA-Z0-9_-]+$/.test(name)) continue;
      for (const category of categories) value = "var(--" + category + "-" + name + (value ? "," + value : "") + ")";
    }
    const property = "--ewe-utility-" + field;
    if (value) node.style.setProperty?.(property, value);
    else node.style.removeProperty?.(property);
  }
  if (node.tagName === "INPUT" || node.tagName === "TEXTAREA") {
    node.readOnly = ordered.includes("input-read-only");
    if (parseInputFormat(node)) {
      syncFormattedInputFromRaw(node, node.__eweRawValue ?? node.value ?? "");
    } else {
      node.__eweFormattedInput = false;
    }
  }
  let fillLight = "", fillDark = "";
  let hslaH = "", hslaS = "", hslaL = "";
  let gridCols = "", gridRowh = "", gridGap = "";
  let gridColStart = "", gridRowStart = "", gridW = "", gridH = "";
  for (const word of ordered) {
    if (word.startsWith("color-fill-")) {
      const match = /^color-fill-([0-9a-fA-F]{8})(?:-([0-9a-fA-F]{8}))?$/.exec(word);
      if (match) {
        fillLight = "#" + match[1];
        fillDark = "#" + (match[2] ?? match[1]);
      }
    } else if (word.startsWith("picker-hsla-")) {
      const match = /^picker-hsla-([hsl])-(\d+)$/.exec(word);
      if (match) {
        if (match[1] === "h") hslaH = match[2];
        else if (match[1] === "s") hslaS = match[2] + "%";
        else if (match[1] === "l") hslaL = match[2] + "%";
      }
    } else if (word.startsWith("grid-")) {
      const match = /^grid-(cols|rowh|gap|x|y|w|h)-(\d+)$/.exec(word);
      if (match) {
        const value = Number.parseInt(match[2], 10);
        if (match[1] === "cols") gridCols = String(Math.max(1, value));
        else if (match[1] === "rowh") gridRowh = value + "px";
        else if (match[1] === "gap") gridGap = value + "px";
        else if (match[1] === "x") gridColStart = String(value + 1);
        else if (match[1] === "y") gridRowStart = String(value + 1);
        else if (match[1] === "w") gridW = String(Math.max(1, value));
        else if (match[1] === "h") gridH = String(Math.max(1, value));
      }
    }
  }
  if (fillLight) {
    node.setAttribute("data-ewe-color-fill", "");
    node.style.setProperty?.("--ewe-color-fill-light", fillLight);
    node.style.setProperty?.("--ewe-color-fill-dark", fillDark);
  } else {
    node.removeAttribute("data-ewe-color-fill");
    node.style.removeProperty?.("--ewe-color-fill-light");
    node.style.removeProperty?.("--ewe-color-fill-dark");
  }
  for (const [prop, val] of [
    ["--ewe-hsla-h", hslaH], ["--ewe-hsla-s", hslaS], ["--ewe-hsla-l", hslaL],
    ["--ewe-grid-cols", gridCols], ["--ewe-grid-rowh", gridRowh], ["--ewe-grid-gap", gridGap],
    ["--ewe-grid-col-start", gridColStart], ["--ewe-grid-row-start", gridRowStart],
    ["--ewe-grid-w", gridW], ["--ewe-grid-h", gridH],
  ]) {
    if (val) node.style.setProperty?.(prop, val);
    else node.style.removeProperty?.(prop);
  }
  utilityClasses.set(node, applied);
  syncTintedIconMask(node);
  if (
    node.tagName === "INPUT" &&
    node.type === "range" &&
    (ordered.includes("layout-splitter-horizontal") || ordered.includes("layout-splitter-vertical"))
  ) {
    wireLayoutSplitter(node);
  }
}

// Tint monochrome SVG <img> icons with their computed CSS color via CSS mask-image.
export function syncTintedIconMask(node) {
  if (!node || node.tagName !== "IMG") return;
  const src = node.getAttribute?.("src") ?? "";
  if (src && node.classList?.contains?.("icon-tint")) {
    const safeUrl = src.replace(/["\\\n\r]/g, "\\$&");
    node.setAttribute("data-ewe-icon-mask", "");
    node.style?.setProperty?.("--ewe-icon-mask", `url("${safeUrl}")`);
  } else {
    node.removeAttribute?.("data-ewe-icon-mask");
    node.style?.removeProperty?.("--ewe-icon-mask");
  }
}

// Track optional <label class="ewe-checkbox-label" | "ewe-radio-label" | "ewe-toggle-label"> wrappers around void inputs.
const labeledInputWrappers = new WeakMap();
const codeEditorWrappers = new WeakMap();
const wiredRadioGroups = new WeakSet();
const wiredTabStrips = new WeakSet();
const wiredTimeFields = new WeakSet();
const wiredToolbars = new WeakSet();
const wiredCarouselViewports = new WeakSet();
const carouselWheelState = new WeakMap();
const CAROUSEL_WHEEL_QUIET_MS = 40;
const CAROUSEL_WHEEL_THRESHOLD_PX = 4;
const wiredCodeEditors = new WeakSet();
const wiredLayoutSplitters = new WeakSet();

function readSplitterMeta(node) {
  const cls = String(node.className ?? node.getAttribute?.("class") ?? "")
    .split(/\s+/)
    .filter(Boolean);
  const horizontal = cls.includes("layout-splitter-horizontal");
  const vertical = cls.includes("layout-splitter-vertical");
  const reverse = cls.includes("layout-splitter-reverse");
  const measured = cls.includes("layout-splitter-measured");
  const targetClass = cls.find(c => c.startsWith("splitter-pane-"));
  const targetPaneId = targetClass ? targetClass.slice("splitter-pane-".length) : null;
  return { horizontal, vertical, reverse, measured, targetPaneId };
}

// Handle pointer drag on ResizableGroup and Dock splitters instead of native 1px range tracks.
function wireLayoutSplitter(el) {
  if (!el || wiredLayoutSplitters.has(el) || typeof el.addEventListener !== "function") return;
  wiredLayoutSplitters.add(el);

  el.addEventListener("pointerdown", (event) => {
    if (event.button !== undefined && event.button !== 0) return;
    if (el.disabled) return;
    const meta = readSplitterMeta(el);
    if (!meta.horizontal && !meta.vertical) return;
    event.preventDefault?.();

    const doc = el.ownerDocument ?? globalThis.document;
    const win = doc?.defaultView ?? globalThis;
    const minVal = Number.parseFloat(el.min);
    const maxVal = Number.parseFloat(el.max);
    const lo = Number.isFinite(minVal) ? minVal : 0;
    const hi = Number.isFinite(maxVal) ? maxVal : 10000;
    const pane = meta.targetPaneId && doc?.getElementById ? doc.getElementById(meta.targetPaneId) : null;

    let startValue = Number.parseFloat(el.value);
    if (meta.measured && pane?.getBoundingClientRect) {
      const rect = pane.getBoundingClientRect();
      const extent = meta.horizontal ? rect.width : rect.height;
      if (extent > 0) startValue = Math.round(extent);
    }
    if (!Number.isFinite(startValue)) startValue = lo;
    startValue = Math.max(lo, Math.min(hi, startValue));

    const origin = meta.horizontal ? event.clientX : event.clientY;
    const pointerId = event.pointerId ?? null;
    const savedPaneStyle = pane?.style ? {
      width: pane.style.width,
      height: pane.style.height,
      flexBasis: pane.style.flexBasis,
      flexGrow: pane.style.flexGrow,
      flexShrink: pane.style.flexShrink,
    } : null;
    let lastValue = startValue;
    let active = true;

    el.__eweRangeActive = true;
    el.setAttribute?.("data-dragging", "");
    try {
      if (pointerId !== null && el.setPointerCapture) el.setPointerCapture(pointerId);
    } catch (_) {}

    const applyPreview = (val) => {
      const livePane = meta.targetPaneId && doc?.getElementById ? doc.getElementById(meta.targetPaneId) : null;
      if (!livePane?.style) return;
      if (meta.horizontal) {
        livePane.style.width = val + "px";
        livePane.style.flexBasis = val + "px";
        livePane.style.flexGrow = "0";
        livePane.style.flexShrink = "0";
      } else {
        livePane.style.height = val + "px";
        livePane.style.flexBasis = val + "px";
        livePane.style.flexGrow = "0";
        livePane.style.flexShrink = "0";
      }
    };

    const restorePreview = () => {
      const livePane = meta.targetPaneId && doc?.getElementById ? doc.getElementById(meta.targetPaneId) : null;
      if (!livePane?.style || !savedPaneStyle) return;
      livePane.style.width = savedPaneStyle.width;
      livePane.style.height = savedPaneStyle.height;
      livePane.style.flexBasis = savedPaneStyle.flexBasis;
      livePane.style.flexGrow = savedPaneStyle.flexGrow;
      livePane.style.flexShrink = savedPaneStyle.flexShrink;
    };

    const emitChangeNow = (val) => {
      const target = (el.isConnected ? el : (el.id && doc?.getElementById?.(el.id))) || el;
      target.value = String(val);
      const EventType = win.Event ?? globalThis.Event;
      target.dispatchEvent(new EventType("change", { bubbles: true }));
    };

    const computeValue = (ev) => {
      const coord = meta.horizontal ? ev.clientX : ev.clientY;
      const delta = coord - origin;
      const signed = meta.reverse ? -delta : delta;
      return Math.round(Math.max(lo, Math.min(hi, startValue + signed)));
    };

    const cleanup = () => {
      el.__eweRangeActive = false;
      el.removeAttribute?.("data-dragging");
      try {
        if (pointerId !== null && el.releasePointerCapture) el.releasePointerCapture(pointerId);
      } catch (_) {}
      win.removeEventListener?.("pointermove", onMove, true);
      win.removeEventListener?.("pointerup", finish, true);
      win.removeEventListener?.("pointercancel", cancel, true);
    };

    const onMove = (ev) => {
      if (!active) return;
      if (pointerId !== null && ev.pointerId !== undefined && ev.pointerId !== pointerId) return;
      ev.preventDefault?.();
      const next = computeValue(ev);
      if (next === lastValue) return;
      lastValue = next;
      el.value = String(next);
      applyPreview(next);
    };

    const finish = (ev) => {
      if (!active) return;
      if (pointerId !== null && ev.pointerId !== undefined && ev.pointerId !== pointerId) return;
      active = false;
      const next = computeValue(ev);
      lastValue = next;
      el.value = String(next);
      applyPreview(next);
      cleanup();
      if (next !== startValue) emitChangeNow(next);
    };

    const cancel = (ev) => {
      if (!active) return;
      if (pointerId !== null && ev.pointerId !== undefined && ev.pointerId !== pointerId) return;
      active = false;
      lastValue = startValue;
      el.value = String(startValue);
      restorePreview();
      cleanup();
    };

    win.addEventListener?.("pointermove", onMove, true);
    win.addEventListener?.("pointerup", finish, true);
    win.addEventListener?.("pointercancel", cancel, true);
  });
}
const mountedNode = node =>
  labeledInputWrappers.get(node)?.label ?? codeEditorWrappers.get(node)?.wrap ?? node;

const RUST_KEYWORDS = new Set([
  "as", "async", "await", "break", "const", "continue", "crate", "dyn",
  "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in",
  "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
  "self", "Self", "static", "struct", "super", "trait", "true", "type",
  "unsafe", "use", "where", "while",
]);

function tokenizeRust(source) {
  const spans = [];
  const len = source.length;
  let i = 0;
  while (i < len) {
    const ch = source[i];
    if (ch === "/" && source[i + 1] === "/") {
      const nl = source.indexOf("\n", i);
      const end = nl === -1 ? len : nl;
      spans.push({ start: i, end, kind: "cmt" });
      i = end;
      continue;
    }
    if (ch === "/" && source[i + 1] === "*") {
      let depth = 1;
      let j = i + 2;
      while (j + 1 < len && depth > 0) {
        if (source[j] === "/" && source[j + 1] === "*") {
          depth++;
          j += 2;
        } else if (source[j] === "*" && source[j + 1] === "/") {
          depth--;
          j += 2;
        } else {
          j++;
        }
      }
      const end = depth === 0 ? j : len;
      spans.push({ start: i, end, kind: "cmt" });
      i = end;
      continue;
    }
    if (ch === '"') {
      let j = i + 1;
      let esc = false;
      while (j < len) {
        const c = source[j];
        if (esc) {
          esc = false;
        } else if (c === "\\") {
          esc = true;
        } else if (c === '"') {
          j++;
          break;
        }
        j++;
      }
      spans.push({ start: i, end: j, kind: "str" });
      i = j;
      continue;
    }
    if (ch >= "0" && ch <= "9") {
      let j = i + 1;
      while (j < len && /[0-9a-zA-Z._]/.test(source[j])) j++;
      spans.push({ start: i, end: j, kind: "num" });
      i = j;
      continue;
    }
    if ((ch >= "a" && ch <= "z") || (ch >= "A" && ch <= "Z") || ch === "_") {
      let j = i + 1;
      while (j < len && /[0-9a-zA-Z_]/.test(source[j])) j++;
      const word = source.slice(i, j);
      let kind = null;
      if (RUST_KEYWORDS.has(word)) {
        kind = "kw";
      } else if (ch >= "A" && ch <= "Z") {
        kind = "ty";
      } else {
        let k = j;
        while (k < len && (source[k] === " " || source[k] === "\t")) k++;
        if (source[k] === "(") kind = "fn";
      }
      if (kind) spans.push({ start: i, end: j, kind });
      i = j;
      continue;
    }
    i++;
  }
  return spans;
}

function parseEditorMarks(classList, prefix, textLen) {
  const marks = [];
  for (const cls of classList) {
    if (!cls.startsWith(prefix)) continue;
    const rest = cls.slice(prefix.length);
    const parts = rest.split("-");
    if (prefix === "editor-mark-" && parts.length >= 3) {
      const end = Number.parseInt(parts[parts.length - 1], 10);
      const start = Number.parseInt(parts[parts.length - 2], 10);
      const role = parts.slice(0, -2).join("-");
      if (Number.isFinite(start) && Number.isFinite(end) && end > start && start < textLen) {
        marks.push({ role, start, end: Math.min(end, textLen) });
      }
    } else if (prefix === "editor-match-" && parts.length === 2) {
      const start = Number.parseInt(parts[0], 10);
      const end = Number.parseInt(parts[1], 10);
      if (Number.isFinite(start) && Number.isFinite(end) && end > start && start < textLen) {
        marks.push({ role: "match", start, end: Math.min(end, textLen) });
      }
    }
  }
  marks.sort((a, b) => a.start - b.start);
  return marks;
}

function appendHighlightedText(doc, container, text, spans, withIndentGuides) {
  let cursor = 0;
  if (withIndentGuides) {
    let lead = 0;
    while (lead < text.length && text[lead] === " ") lead++;
    const stops = Math.floor(lead / 4);
    for (let s = 0; s < stops; s++) {
      const guide = doc.createElement("span");
      guide.className = "ewe-indent-guide";
      guide.textContent = "    ";
      container.appendChild(guide);
      cursor += 4;
    }
  }
  for (const span of spans) {
    const s = Math.max(span.start, cursor);
    const e = Math.min(span.end, text.length);
    if (e <= s) continue;
    if (s > cursor) {
      container.appendChild(doc.createTextNode(text.slice(cursor, s)));
    }
    const el = doc.createElement("span");
    el.className = span.cls;
    el.textContent = text.slice(s, e);
    container.appendChild(el);
    cursor = e;
  }
  if (cursor < text.length) {
    container.appendChild(doc.createTextNode(text.slice(cursor)));
  }
}

function syncCodeEditorSurface(doc, ta) {
  let state = codeEditorWrappers.get(ta);
  if (!state) {
    const wrap = doc.createElement("div");
    wrap.className = "ewe-code-editor-wrap";
    const gutter = doc.createElement("div");
    gutter.className = "ewe-editor-gutter";
    gutter.setAttribute("aria-hidden", "true");
    const stage = doc.createElement("div");
    stage.className = "ewe-editor-stage";
    const backdrop = doc.createElement("div");
    backdrop.className = "ewe-editor-backdrop";
    backdrop.setAttribute("aria-hidden", "true");
    if (ta.parentNode) {
      ta.parentNode.insertBefore(wrap, ta);
    }
    stage.appendChild(backdrop);
    stage.appendChild(ta);
    wrap.appendChild(gutter);
    wrap.appendChild(stage);
    state = { wrap, gutter, stage, backdrop };
    codeEditorWrappers.set(ta, state);
  }
  // Sync font size and family classes onto wrapper so gutter and backdrop match textarea metrics.
  state.wrap.className = "ewe-code-editor-wrap";
  for (const cls of ta.classList) {
    if (cls.startsWith("editor-font-") || cls === "editor-code-view" || cls === "editor-decorated-view") {
      state.wrap.classList.add(cls);
    }
  }

  const text = ta.value ?? "";
  const isRust = ta.classList.contains("editor-code-view");
  const isDecorated = ta.classList.contains("editor-decorated-view");
  const caretPos = typeof ta.selectionStart === "number" ? ta.selectionStart : 0;
  const lines = text.split("\n");
  const foldedLines = new Set();
  for (const cls of ta.classList) {
    if (cls.startsWith("editor-folded-line-")) {
      const idx = Number.parseInt(cls.slice("editor-folded-line-".length), 10);
      if (Number.isFinite(idx)) foldedLines.add(idx);
    }
  }
  const allSpans = isRust
    ? tokenizeRust(text).map(s => ({ start: s.start, end: s.end, cls: `ewe-syn-${s.kind}` }))
    : isDecorated
      ? parseEditorMarks(ta.classList, "editor-mark-", text.length).map(m => ({
          start: m.start,
          end: m.end,
          role: m.role,
          cls: `ewe-mark-${m.role}`,
        }))
      : [];

  let activeLine = 0;
  let acc = 0;
  for (let i = 0; i < lines.length; i++) {
    const end = acc + lines[i].length;
    if (caretPos >= acc && caretPos <= end) {
      activeLine = i;
      break;
    }
    acc = end + 1;
  }

  const gutterFrag = doc.createDocumentFragment();
  const backdropFrag = doc.createDocumentFragment();
  let offset = 0;
  for (let i = 0; i < lines.length; i++) {
    const lineText = lines[i];
    const start = offset;
    const end = start + lineText.length;
    offset = end + 1;
    const isActive = i === activeLine;

    const lineSpans = [];
    let rowMark = null;
    for (const sp of allSpans) {
      if (sp.end <= start || sp.start >= end) continue;
      if (sp.role === "plus" || sp.role === "minus" || sp.role === "star") {
        rowMark = sp.role;
      } else {
        lineSpans.push({
          start: Math.max(sp.start, start) - start,
          end: Math.min(sp.end, end) - start,
          cls: sp.cls,
        });
      }
    }

    const gRow = doc.createElement("div");
    gRow.className = "ewe-editor-gutter-line" + (isActive ? " ewe-editor-gutter-active" : "");
    if (rowMark === "plus" || rowMark === "minus" || rowMark === "star") {
      const icon = doc.createElement("span");
      icon.className = `ewe-editor-gutter-mark ewe-editor-gutter-${rowMark}`;
      icon.textContent = rowMark === "plus" ? "+" : rowMark === "minus" ? "−" : "★";
      gRow.appendChild(icon);
    }
    const numSpan = doc.createElement("span");
    numSpan.className = "ewe-editor-gutter-num";
    numSpan.textContent = String(i + 1);
    gRow.appendChild(numSpan);
    gutterFrag.appendChild(gRow);

    const bRow = doc.createElement("div");
    bRow.className = "ewe-editor-line"
      + (isActive ? " ewe-editor-line-active" : "")
      + (rowMark === "plus" ? " ewe-editor-line-added" : "")
      + (rowMark === "minus" ? " ewe-editor-line-removed" : "");
    if (lineText.length === 0) {
      bRow.textContent = " ";
    } else {
      appendHighlightedText(doc, bRow, lineText, lineSpans, isRust);
      if (foldedLines.has(i)) {
        const foldBadge = doc.createElement("span");
        foldBadge.className = "ewe-editor-fold-ellipsis";
        foldBadge.textContent = "  ⋯";
        bRow.appendChild(foldBadge);
      }
    }
    backdropFrag.appendChild(bRow);
  }
  state.gutter.replaceChildren(gutterFrag);
  state.backdrop.replaceChildren(backdropFrag);

  // Size textarea height to fit lines cleanly when full editor panel is shown.
  const lineH = ta.classList.contains("editor-font-20") ? 28 : 20;
  const minH = Math.max(lines.length * lineH + 20, 220);
  state.stage.style.minHeight = `${minH}px`;
  ta.style.minHeight = `${minH}px`;

  if (!wiredCodeEditors.has(ta)) {
    wiredCodeEditors.add(ta);
    const refresh = () => syncCodeEditorSurface(doc, ta);
    ta.addEventListener("input", refresh);
    ta.addEventListener("keyup", refresh);
    ta.addEventListener("click", refresh);
    ta.addEventListener("scroll", () => {
      state.backdrop.scrollTop = ta.scrollTop;
      state.backdrop.scrollLeft = ta.scrollLeft;
      state.gutter.scrollTop = ta.scrollTop;
    });
  }
}

function syncCodeEditorsAndDiffs(doc) {
  if (!doc?.querySelectorAll) return;
  for (const ta of doc.querySelectorAll("textarea.editor-code-surface")) {
    syncCodeEditorSurface(doc, ta);
  }
  // Syntax highlight read-only code lines in Diff and EditorDiff.
  for (const el of doc.querySelectorAll(".editor-diff-code, .diff-line")) {
    // If this is a horizontal container with inline-diff child segments, highlight leaf segments.
    if (el.children.length > 0 && !el.dataset.eweSynText) {
      const leaves = el.querySelectorAll(".editor-font-menlo");
      for (const leaf of leaves) {
        const raw = leaf.textContent ?? "";
        if (leaf.dataset.eweSynText === raw && leaf.childElementCount > 0) continue;
        const spans = tokenizeRust(raw).map(s => ({ start: s.start, end: s.end, cls: `ewe-syn-${s.kind}` }));
        leaf.dataset.eweSynText = raw;
        if (spans.length === 0) continue;
        const frag = doc.createDocumentFragment();
        appendHighlightedText(doc, frag, raw, spans, false);
        leaf.replaceChildren(frag);
      }
      continue;
    }
    const raw = el.textContent ?? "";
    if (el.dataset.eweSynText === raw) continue;
    const spans = tokenizeRust(raw).map(s => ({ start: s.start, end: s.end, cls: `ewe-syn-${s.kind}` }));
    const hasIndent = raw.startsWith("    ");
    el.dataset.eweSynText = raw;
    if (spans.length === 0 && !hasIndent) continue;
    const frag = doc.createDocumentFragment();
    appendHighlightedText(doc, frag, raw, spans, hasIndent);
    el.replaceChildren(frag);
  }
  // Highlight completion match substrings on .editor-completion-match items.
  for (const el of doc.querySelectorAll(".editor-completion-match")) {
    const raw = el.textContent ?? "";
    if (el.dataset.eweMatchText === raw) continue;
    const marks = parseEditorMarks(el.classList, "editor-match-", raw.length)
      .map(m => ({ start: m.start, end: m.end, cls: "ewe-syn-match" }));
    if (marks.length === 0) continue;
    el.dataset.eweMatchText = raw;
    const frag = doc.createDocumentFragment();
    appendHighlightedText(doc, frag, raw, marks, false);
    el.replaceChildren(frag);
  }
  // Ensure EditorDiff minus/plus gutter markers render crisp signs with red/green tint.
  for (const marker of doc.querySelectorAll(".editor-diff-marker")) {
    const cell = marker.closest(".editor-diff-cell");
    if (!cell) continue;
    if (cell.classList.contains("editor-diff-removed")) {
      marker.classList.add("ewe-diff-marker-removed");
      if (marker.tagName !== "IMG" && !marker.textContent.trim()) {
        marker.textContent = "−";
      }
    } else if (cell.classList.contains("editor-diff-added")) {
      marker.classList.add("ewe-diff-marker-added");
      if (marker.tagName !== "IMG" && !marker.textContent.trim()) {
        marker.textContent = "+";
      }
    }
  }
}

function syncToggleLabel(doc, node) {
  if (node.classList.contains("switch-bare") || node.id === "gallery-switch-enabled") {
    syncLabeledInput(doc, node, "", "ewe-toggle-label");
    return;
  }
  const text = node.getAttribute("data-ewe-toggle-text") || node.getAttribute("aria-label") || "";
  syncLabeledInput(doc, node, text, "ewe-toggle-label");
}

function syncCheckboxLabel(doc, node) {
  if (!node.classList.contains("checkbox-show-label")) return;
  const text = node.getAttribute("data-ewe-checkbox-text") || node.getAttribute("aria-label") || "";
  syncLabeledInput(doc, node, text, "ewe-checkbox-label");
}

function popupAnchorId(popup) {
  for (const cls of popup.classList) {
    if (cls.startsWith("popup-anchor-")) {
      const id = cls.slice("popup-anchor-".length);
      if (id && popup.id !== id) return id;
    }
  }
  return null;
}

const ANCHORED_POPOVER_SELECTOR = [
  '.picker-popover[class*="popup-anchor-"]',
  '#color-picker-popup[class*="popup-anchor-"]',
  '.popover[class*="popup-anchor-"]:not(.menu-entries):not(.popup-dropdown):not(.button-demo-menu):not(.accordion-menu):not(.kit-alert-menu):not(.kit-combo-popup):not(.kit-ig-popover-panel)',
].join(', ');

function activeAnchoredPopovers(doc) {
  if (!doc?.querySelectorAll) return [];
  return Array.from(doc.querySelectorAll(ANCHORED_POPOVER_SELECTOR)).filter(
    node => node.isConnected && !node.closest("[hidden]"),
  );
}

function activeDismissiblePopovers(doc) {
  if (!doc?.querySelectorAll) return [];
  return Array.from(
    doc.querySelectorAll(`${ANCHORED_POPOVER_SELECTOR}, .popup-dropdown[class*="popup-anchor-"]`),
  ).filter(node => node.isConnected && !node.closest("[hidden]"));
}

function explicitPopoverEdge(popup) {
  const classes = popup.classList;
  if (classes.contains("popup-top-left")) return "top-left";
  if (classes.contains("popup-top-center")) return "top-center";
  if (classes.contains("popup-top-right")) return "top-right";
  if (classes.contains("popup-bottom-left")) return "bottom-left";
  if (classes.contains("popup-bottom-center")) return "bottom-center";
  if (classes.contains("popup-bottom-right")) return "bottom-right";
  if (classes.contains("popup-left-center")) return "left-center";
  if (classes.contains("popup-right-center")) return "right-center";
  return null;
}

function positionAnchoredPopover(doc, popup) {
  const anchorId = popupAnchorId(popup);
  if (!anchorId) return;
  const anchor = doc.getElementById(anchorId);
  if (!anchor) return;
  const win = doc.defaultView ?? globalThis;
  const vw = win.innerWidth || doc.documentElement?.clientWidth || 1280;
  const vh = win.innerHeight || doc.documentElement?.clientHeight || 900;
  const pad = 8;
  let gap = 8;
  for (const cls of popup.classList) {
    if (cls.startsWith("popup-gap-")) {
      const parsed = Number(cls.slice("popup-gap-".length));
      if (Number.isFinite(parsed) && parsed >= 0) gap = parsed;
    }
  }

  popup.style.position = "fixed";
  popup.style.zIndex = "70";
  popup.style.margin = "0";
  popup.style.right = "auto";
  popup.style.bottom = "auto";

  const ar = anchor.getBoundingClientRect();
  const pr = popup.getBoundingClientRect();
  if (!pr.width && !pr.height) return;

  let minLeft = pad;
  let minTop = pad;
  let maxRight = vw - pad;
  let maxBottom = vh - pad;
  if (popup.classList.contains("popup-bounded")) {
    const pane = anchor.closest(".kit-popover-boundary-pane");
    if (pane) {
      const br = pane.getBoundingClientRect();
      minLeft = Math.max(pad, br.left + pad);
      minTop = Math.max(pad, br.top + pad);
      maxRight = Math.min(vw - pad, br.right - pad);
      maxBottom = Math.min(vh - pad, br.bottom - pad);
    }
  }

  let left;
  let top;
  if (popup.classList.contains("popup-dropdown")) {
    left = popup.classList.contains("popup-top-right") ? ar.right - pr.width : ar.left;
    const belowTop = ar.bottom + gap;
    const aboveTop = ar.top - pr.height - gap;
    top = belowTop + pr.height <= vh - pad || belowTop <= vh - ar.top ? belowTop : aboveTop;
  } else {
    const edge = explicitPopoverEdge(popup);
    switch (edge) {
      case "top-left":
        left = ar.left;
        top = ar.top - pr.height - gap;
        break;
      case "top-center":
        left = ar.left + (ar.width - pr.width) / 2;
        top = ar.top - pr.height - gap;
        break;
      case "top-right":
        left = ar.right - pr.width;
        top = ar.top - pr.height - gap;
        break;
      case "bottom-left":
        left = ar.left;
        top = ar.bottom + gap;
        break;
      case "bottom-center":
        left = ar.left + (ar.width - pr.width) / 2;
        top = ar.bottom + gap;
        break;
      case "bottom-right":
        left = ar.right - pr.width;
        top = ar.bottom + gap;
        break;
      case "left-center":
        left = ar.left - pr.width - gap;
        top = ar.top + (ar.height - pr.height) / 2;
        break;
      case "right-center":
        left = ar.right + gap;
        top = ar.top + (ar.height - pr.height) / 2;
        break;
      default: {
        const rightSpace = vw - pad - (ar.right + gap);
        const leftSpace = ar.left - gap - pad;
        if (rightSpace >= pr.width) {
          left = ar.right + gap;
          top = ar.top;
        } else if (leftSpace >= pr.width) {
          left = ar.left - pr.width - gap;
          top = ar.top;
        } else {
          left = ar.left;
          const belowTop = ar.bottom + gap;
          const aboveTop = ar.top - pr.height - gap;
          top = belowTop + pr.height <= vh - pad || ar.top < vh - ar.bottom ? belowTop : aboveTop;
        }
      }
    }
  }

  const maxLeft = Math.max(minLeft, maxRight - pr.width);
  const maxTop = Math.max(minTop, maxBottom - pr.height);
  left = Math.max(minLeft, Math.min(left, maxLeft));
  top = Math.max(minTop, Math.min(top, maxTop));
  popup.style.left = Math.round(left) + "px";
  popup.style.top = Math.round(top) + "px";
}

function syncPopupLoaders(doc) {
  if (!doc?.querySelectorAll) return;
  for (const popup of doc.querySelectorAll(".popup-loading")) {
    if (!popup.isConnected || popup.closest("[hidden]")) continue;
    if (popup.dataset.ewePopupLoadScheduled === "true") continue;
    let delayMs = null;
    for (const cls of popup.classList) {
      if (cls.startsWith("popup-delay-ms-")) {
        const parsed = Number(cls.slice("popup-delay-ms-".length));
        if (Number.isFinite(parsed) && parsed >= 0) {
          delayMs = parsed;
          break;
        }
      }
    }
    if (delayMs === null) continue;
    popup.dataset.ewePopupLoadScheduled = "true";
    setTimeout(() => {
      if (!popup.isConnected || !popup.classList.contains("popup-loading")) return;
      const trigger = popup.querySelector(".popup-load-trigger");
      if (!trigger || trigger.disabled || !trigger.hasAttribute("primal:onclick")) return;
      const base = trigger.getAttribute("value") || trigger.value || trigger.id;
      if (!base) return;
      const nextValue = base.startsWith("loaded:") ? base : `loaded:${base}`;
      const previous = trigger.value;
      trigger.value = nextValue;
      try {
        trigger.click();
      } finally {
        trigger.value = previous;
      }
    }, delayMs);
  }
}

function delayTokenMs(el, prefix, fallback) {
  for (const cls of el.classList) {
    if (cls.startsWith(prefix)) {
      const parsed = Number(cls.slice(prefix.length));
      if (Number.isFinite(parsed) && parsed >= 0) return parsed;
    }
  }
  return fallback;
}

const hoverCardStates = new WeakMap();

function openHoverCardSet(doc) {
  if (!doc.__eweOpenHoverCards) {
    doc.__eweOpenHoverCards = new Set();
  }
  return doc.__eweOpenHoverCards;
}

function positionHoverCard(doc, card) {
  const anchorId = popupAnchorId(card);
  if (!anchorId) return;
  const anchor = doc.getElementById(anchorId);
  if (!anchor || !anchor.isConnected) return;
  const win = doc.defaultView ?? globalThis;
  const vw = win.innerWidth || doc.documentElement?.clientWidth || 1280;
  const vh = win.innerHeight || doc.documentElement?.clientHeight || 900;
  const pad = 8;
  const gap = delayTokenMs(card, "popup-gap-", 4);

  card.style.position = "fixed";
  card.style.zIndex = "75";
  card.style.margin = "0";
  card.style.right = "auto";
  card.style.bottom = "auto";
  card.style.transform = "none";

  const ar = anchor.getBoundingClientRect();
  const pr = card.getBoundingClientRect();
  if ((!ar.width && !ar.height) || (!pr.width && !pr.height)) return;

  const edge = explicitPopoverEdge(card) || "top-center";
  let left;
  let top;
  switch (edge) {
    case "top-left":
      left = ar.left;
      top = ar.top - pr.height - gap;
      break;
    case "top-center":
      left = ar.left + (ar.width - pr.width) / 2;
      top = ar.top - pr.height - gap;
      break;
    case "top-right":
      left = ar.right - pr.width;
      top = ar.top - pr.height - gap;
      break;
    case "bottom-left":
      left = ar.left;
      top = ar.bottom + gap;
      break;
    case "bottom-center":
      left = ar.left + (ar.width - pr.width) / 2;
      top = ar.bottom + gap;
      break;
    case "bottom-right":
      left = ar.right - pr.width;
      top = ar.bottom + gap;
      break;
    case "left-center":
      left = ar.left - pr.width - gap;
      top = ar.top + (ar.height - pr.height) / 2;
      break;
    case "right-center":
      left = ar.right + gap;
      top = ar.top + (ar.height - pr.height) / 2;
      break;
    default:
      left = ar.left + (ar.width - pr.width) / 2;
      top = ar.top - pr.height - gap;
      break;
  }

  const maxLeft = Math.max(pad, vw - pad - pr.width);
  const maxTop = Math.max(pad, vh - pad - pr.height);
  left = Math.max(pad, Math.min(left, maxLeft));
  top = Math.max(pad, Math.min(top, maxTop));
  card.style.left = Math.round(left) + "px";
  card.style.top = Math.round(top) + "px";
}

function closeHoverCard(doc, card) {
  const state = hoverCardStates.get(card);
  if (state) {
    if (state.openTimer) {
      clearTimeout(state.openTimer);
      state.openTimer = null;
    }
    if (state.closeTimer) {
      clearTimeout(state.closeTimer);
      state.closeTimer = null;
    }
    state.open = false;
  }
  delete card.dataset.hoverCardOpen;
  openHoverCardSet(doc).delete(card);
}

function disposeHoverCard(doc, card) {
  const state = hoverCardStates.get(card);
  if (state) {
    state.cardAbort?.abort();
    state.anchorAbort?.abort();
    if (state.openTimer) {
      clearTimeout(state.openTimer);
      state.openTimer = null;
    }
    if (state.closeTimer) {
      clearTimeout(state.closeTimer);
      state.closeTimer = null;
    }
    state.open = false;
    hoverCardStates.delete(card);
  }
  if (card?.dataset) delete card.dataset.hoverCardOpen;
  if (doc) openHoverCardSet(doc).delete(card);
}

function openHoverCard(doc, card) {
  if (!card.isConnected || card.closest("[hidden]")) {
    closeHoverCard(doc, card);
    return;
  }
  const openSet = openHoverCardSet(doc);
  for (const other of Array.from(openSet)) {
    if (other !== card) closeHoverCard(doc, other);
  }
  const state = hoverCardStates.get(card);
  if (state) {
    if (state.openTimer) {
      clearTimeout(state.openTimer);
      state.openTimer = null;
    }
    if (state.closeTimer) {
      clearTimeout(state.closeTimer);
      state.closeTimer = null;
    }
    state.open = true;
  }
  positionHoverCard(doc, card);
  card.dataset.hoverCardOpen = "true";
  openSet.add(card);
}

function syncHoverCards(doc) {
  if (!doc?.querySelectorAll) return;
  const openSet = openHoverCardSet(doc);
  for (const card of Array.from(openSet)) {
    if (!card.isConnected) {
      disposeHoverCard(doc, card);
    } else if (card.closest("[hidden]")) {
      closeHoverCard(doc, card);
    } else {
      positionHoverCard(doc, card);
    }
  }
  for (const card of doc.querySelectorAll('.hover-card.desktop-overlay-trigger[class*="popup-anchor-"]')) {
    if (!card.isConnected || card.closest("[hidden]")) continue;
    const anchorId = popupAnchorId(card);
    if (!anchorId) continue;
    const anchor = doc.getElementById(anchorId);
    if (!anchor) continue;
    card.dataset.hoverCardManaged = "true";
    let state = hoverCardStates.get(card);
    if (!state) {
      const cardAbort = new AbortController();
      state = {
        open: false,
        openTimer: null,
        closeTimer: null,
        anchor: null,
        cardAbort,
        anchorAbort: null,
      };
      hoverCardStates.set(card, state);
      const cancelClose = () => {
        if (state.closeTimer) {
          clearTimeout(state.closeTimer);
          state.closeTimer = null;
        }
      };
      const scheduleClose = () => {
        if (state.openTimer) {
          clearTimeout(state.openTimer);
          state.openTimer = null;
        }
        if (!state.open || state.closeTimer) return;
        const closeMs = delayTokenMs(card, "hover-close-delay-", 300);
        state.closeTimer = setTimeout(() => {
          state.closeTimer = null;
          closeHoverCard(doc, card);
        }, closeMs);
      };
      state.cancelClose = cancelClose;
      state.scheduleClose = scheduleClose;
      state.scheduleOpen = () => {
        cancelClose();
        if (state.open || state.openTimer) return;
        const openMs = delayTokenMs(card, "tooltip-delay-", 600);
        if (openMs <= 0) {
          openHoverCard(doc, card);
        } else {
          state.openTimer = setTimeout(() => {
            state.openTimer = null;
            openHoverCard(doc, card);
          }, openMs);
        }
      };
      const cardOpts = { signal: cardAbort.signal };
      card.addEventListener("mouseenter", cancelClose, cardOpts);
      card.addEventListener("mouseleave", scheduleClose, cardOpts);
      card.addEventListener("focusin", cancelClose, cardOpts);
      card.addEventListener("focusout", event => {
        const next = event.relatedTarget;
        if (next && (card.contains(next) || (state.anchor && state.anchor.contains(next)))) return;
        scheduleClose();
      }, cardOpts);
    }
    if (state.anchor !== anchor) {
      state.anchorAbort?.abort();
      const anchorAbort = new AbortController();
      state.anchor = anchor;
      state.anchorAbort = anchorAbort;
      const anchorOpts = { signal: anchorAbort.signal };
      anchor.addEventListener("mouseenter", state.scheduleOpen, anchorOpts);
      anchor.addEventListener("mouseleave", state.scheduleClose, anchorOpts);
      anchor.addEventListener("focusin", () => openHoverCard(doc, card), anchorOpts);
      anchor.addEventListener("focusout", event => {
        const next = event.relatedTarget;
        if (next && (card.contains(next) || anchor.contains(next))) return;
        state.scheduleClose();
      }, anchorOpts);
    }
  }
}

function syncAnchoredPopovers(doc) {
  for (const popup of activeAnchoredPopovers(doc)) {
    positionAnchoredPopover(doc, popup);
  }
  syncHoverCards(doc);
  syncPopupLoaders(doc);
}

function dismissAnchoredPopover(doc, popup) {
  const anchorId = popupAnchorId(popup);
  const anchor = anchorId ? doc.getElementById(anchorId) : null;
  if (
    (popup.classList.contains("dismiss-on-trigger") || popup.classList.contains("popup-dropdown")) &&
    anchor &&
    !anchor.disabled
  ) {
    anchor.click();
    return true;
  }
  const escapeBtn = Array.from(popup.querySelectorAll(".popup-escape-dismiss")).find(
    btn => !btn.disabled && btn.hasAttribute("primal:onclick"),
  );
  if (escapeBtn) {
    escapeBtn.click();
    return true;
  }
  if (popup.matches?.(":popover-open")) {
    popup.hidePopover();
    return true;
  }
  return false;
}

function installAnchoredPopoverWiring(doc) {
  if (!doc?.addEventListener || doc.__eweAnchoredPopoverWiring) return;
  doc.__eweAnchoredPopoverWiring = true;
  const win = doc.defaultView ?? globalThis;
  const reposition = () => syncAnchoredPopovers(doc);
  doc.addEventListener("scroll", reposition, true);
  win.addEventListener?.("resize", reposition);
  doc.addEventListener("contextmenu", event => {
    const target = event.target instanceof Element ? event.target : null;
    const trigger = target?.closest?.(".context-trigger");
    if (!trigger || trigger.disabled || trigger.getAttribute("aria-disabled") === "true") return;
    if (!trigger.hasAttribute("primal:onclick")) return;
    event.preventDefault();
    const base = trigger.getAttribute("value") || trigger.value || trigger.id;
    if (!base) return;
    const nextValue = base.startsWith("context:") ? base : `context:${base}`;
    const previous = trigger.value;
    trigger.value = nextValue;
    try {
      trigger.click();
    } finally {
      trigger.value = previous;
    }
  });
  doc.addEventListener("click", event => {
    const popovers = activeDismissiblePopovers(doc);
    if (popovers.length === 0) return;
    const target = event.target instanceof Element ? event.target : null;
    if (target?.closest('[primal\\:onclick], button, a, input, select, textarea')) return;
    for (const popup of popovers) {
      if (popup.classList.contains("panel-locked")) continue;
      if (popup.contains(event.target)) continue;
      const anchorId = popupAnchorId(popup);
      const anchor = anchorId ? doc.getElementById(anchorId) : null;
      if (anchor && anchor.contains(event.target)) continue;
      dismissAnchoredPopover(doc, popup);
    }
  });
  doc.addEventListener("keydown", event => {
    if (event.key !== "Escape") return;
    const openHoverCards = openHoverCardSet(doc);
    if (openHoverCards.size > 0) {
      for (const card of Array.from(openHoverCards)) {
        closeHoverCard(doc, card);
      }
      event.preventDefault();
      return;
    }
    const popovers = activeDismissiblePopovers(doc);
    const top = popovers.at(-1);
    if (top && dismissAnchoredPopover(doc, top)) {
      event.preventDefault();
    }
  });
}

function syncRadioGroups(doc) {
  if (!doc?.querySelectorAll) return;
  for (const group of doc.querySelectorAll(".ewe-radio-group")) {
    if (!group.getAttribute("role")) group.setAttribute("role", "radiogroup");
    const inputs = Array.from(group.querySelectorAll('input[type="radio"]'));
    if (inputs.length === 0) continue;
    const groupName = group.id || group.getAttribute("data-radio-group") || "ewe-radio-group";
    const enabled = inputs.filter(input => !input.disabled && input.getAttribute("aria-disabled") !== "true");
    const active = enabled.find(input => input.checked) ?? enabled[0] ?? null;
    for (const input of inputs) {
      if (input.name !== groupName) input.name = groupName;
      input.tabIndex = input === active ? 0 : -1;
    }
    if (!wiredRadioGroups.has(group)) {
      wiredRadioGroups.add(group);
      group.addEventListener("keydown", event => {
        if (!["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft"].includes(event.key)) return;
        const target = event.target;
        if (!(target?.tagName === "INPUT" && target.type === "radio" && group.contains(target))) return;
        const currentInputs = Array.from(group.querySelectorAll('input[type="radio"]'));
        const currentEnabled = currentInputs.filter(
          input => !input.disabled && input.getAttribute("aria-disabled") !== "true",
        );
        const index = currentEnabled.indexOf(target);
        if (index < 0 || currentEnabled.length === 0) return;
        event.preventDefault();
        const delta = event.key === "ArrowDown" || event.key === "ArrowRight" ? 1 : -1;
        const next = currentEnabled[(index + delta + currentEnabled.length) % currentEnabled.length];
        for (const input of currentInputs) input.tabIndex = input === next ? 0 : -1;
        next.focus({ preventScroll: true });
        next.click();
      });
    }
  }
}

function syncToolbars(doc) {
  if (!doc?.querySelectorAll) return;
  for (const bar of doc.querySelectorAll('.ewe-toolbar[role="toolbar"]')) {
    if (wiredToolbars.has(bar)) continue;
    wiredToolbars.add(bar);
    bar.addEventListener("keydown", event => {
      if (!["ArrowRight", "ArrowLeft", "Home", "End"].includes(event.key)) return;
      const target = event.target instanceof Element ? event.target : null;
      if (!target || !bar.contains(target) || target.closest(".popup-dropdown")) return;
      if (target.tagName === "INPUT" || target.tagName === "TEXTAREA") return;
      const controls = Array.from(bar.querySelectorAll('button, input, [role="button"]')).filter(
        el =>
          !el.disabled &&
          el.getAttribute("aria-disabled") !== "true" &&
          !el.closest(".popup-dropdown"),
      );
      const index = controls.indexOf(target);
      if (index < 0 || controls.length === 0) return;
      event.preventDefault();
      let nextIndex = index;
      if (event.key === "ArrowRight") nextIndex = (index + 1) % controls.length;
      else if (event.key === "ArrowLeft") nextIndex = (index - 1 + controls.length) % controls.length;
      else if (event.key === "Home") nextIndex = 0;
      else if (event.key === "End") nextIndex = controls.length - 1;
      const next = controls[nextIndex];
      if (next) next.focus({ preventScroll: true });
    });
  }
}

function syncTimeFields(doc) {
  if (!doc?.querySelectorAll) return;
  for (const group of doc.querySelectorAll(".time-segments")) {
    if (wiredTimeFields.has(group)) continue;
    wiredTimeFields.add(group);
    group.addEventListener("keydown", event => {
      const target = event.target;
      if (!(target && target.classList?.contains("time-segment") && group.contains(target))) return;
      if (target.disabled || target.getAttribute("aria-disabled") === "true") return;
      const segments = Array.from(group.querySelectorAll(".time-segment")).filter(
        el => !el.disabled && el.getAttribute("aria-disabled") !== "true",
      );
      const index = segments.indexOf(target);
      if (index < 0) return;

      const dispatchSegmentValue = nextValue => {
        const previous = target.value;
        target.value = nextValue;
        try {
          target.click();
        } finally {
          target.value = previous;
        }
      };

      if (event.key === "ArrowUp" || event.key === "ArrowDown") {
        event.preventDefault();
        const dir = event.key === "ArrowUp" ? "up" : "down";
        const base = (target.value || "").split(":")[0];
        if (base) dispatchSegmentValue(`${base}:${dir}`);
        return;
      }

      if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
        event.preventDefault();
        const delta = event.key === "ArrowRight" ? 1 : -1;
        const next = segments[index + delta];
        if (next) next.focus({ preventScroll: true });
        return;
      }

      if (target.classList.contains("time-period-segment") && /^[aApP]$/.test(event.key)) {
        event.preventDefault();
        const period = event.key.toLowerCase() === "a" ? "am" : "pm";
        dispatchSegmentValue(`period:${period}`);
      }
    });
  }
}

function tabStripButtons(strip) {
  const buttons = [];
  for (const child of strip.children) {
    if (child.tagName === "BUTTON") {
      buttons.push(child);
    } else if (child.classList?.contains("button-with-content")) {
      const trigger = child.querySelector("button.button-with-content-trigger");
      if (trigger) buttons.push(trigger);
    }
  }
  return buttons;
}

function isTabButtonEnabled(button) {
  return !button.disabled
    && button.getAttribute("aria-disabled") !== "true"
    && !button.closest("[hidden], [inert]");
}

function isTabButtonSelected(button) {
  return button.getAttribute("aria-pressed") === "true"
    || button.getAttribute("aria-selected") === "true"
    || button.getAttribute("data-checked") === "true"
    || button.hasAttribute("data-checked")
    || button.getAttribute("checked") === "true";
}

function syncTabStrips(doc) {
  if (!doc?.querySelectorAll) return;
  for (const strip of doc.querySelectorAll(".tabs-strip")) {
    const buttons = tabStripButtons(strip);
    if (buttons.length === 0) continue;
    const enabled = buttons.filter(isTabButtonEnabled);
    const active = enabled.find(btn => btn === doc.activeElement)
      ?? enabled.find(isTabButtonSelected)
      ?? enabled[0]
      ?? null;
    for (const button of buttons) {
      button.tabIndex = button === active ? 0 : -1;
    }
    if (!wiredTabStrips.has(strip)) {
      wiredTabStrips.add(strip);
      strip.addEventListener("keydown", event => {
        if (event.altKey || event.ctrlKey || event.metaKey) return;
        if (!["ArrowRight", "ArrowLeft", "Home", "End"].includes(event.key)) return;
        const target = event.target?.closest?.("button");
        if (!target || !strip.contains(target)) return;
        const currentButtons = tabStripButtons(strip);
        const currentEnabled = currentButtons.filter(isTabButtonEnabled);
        const index = currentEnabled.indexOf(target);
        if (index < 0 || currentEnabled.length === 0) return;
        event.preventDefault();
        const dir = doc.defaultView?.getComputedStyle?.(strip)?.direction
          || strip.getAttribute("dir")
          || "ltr";
        const rtl = dir === "rtl";
        let nextIndex;
        if (event.key === "Home") {
          nextIndex = 0;
        } else if (event.key === "End") {
          nextIndex = currentEnabled.length - 1;
        } else {
          const forward = event.key === "ArrowRight" ? !rtl : rtl;
          const delta = forward ? 1 : -1;
          nextIndex = (index + delta + currentEnabled.length) % currentEnabled.length;
        }
        const next = currentEnabled[nextIndex];
        for (const button of currentButtons) {
          button.tabIndex = button === next ? 0 : -1;
        }
        next.focus({ preventScroll: true });
      });
    }
  }
}

function findCarouselControl(viewport, selector) {
  const group = viewport.closest(".carousel-controls-x, .carousel-controls-y")
    ?? viewport.closest(".carousel-horizontal, .carousel-vertical")
    ?? viewport.parentElement;
  return group ? group.querySelector(selector) : null;
}

function isCarouselControlEnabled(button) {
  if (!button) return false;
  if (button.disabled) return false;
  if (button.getAttribute("aria-disabled") === "true") return false;
  if (button.closest("[hidden], [inert]")) return false;
  return true;
}

function syncCarouselViewports(doc) {
  if (!doc?.querySelectorAll) return;
  for (const viewport of doc.querySelectorAll(".carousel-viewport")) {
    if (wiredCarouselViewports.has(viewport)) continue;
    wiredCarouselViewports.add(viewport);
    viewport.addEventListener("wheel", event => {
      if (event.ctrlKey || event.metaKey || event.altKey) return;
      const vertical = viewport.classList.contains("carousel-track-vertical");
      const dir = doc.defaultView?.getComputedStyle?.(viewport)?.direction
        || viewport.getAttribute("dir")
        || "ltr";
      const rtl = dir === "rtl";
      const scale = event.deltaMode === 1
        ? 16
        : event.deltaMode === 2
          ? Math.max(1, vertical ? viewport.clientHeight : viewport.clientWidth)
          : 1;
      const dx = event.deltaX * scale;
      const dy = event.deltaY * scale;
      const primary = vertical ? dy : (rtl ? -dx : dx);
      const cross = vertical ? dx : dy;
      if (primary === 0) return;
      if (Math.abs(primary) < Math.abs(cross) || (!vertical && Math.abs(primary) === Math.abs(cross))) {
        return;
      }

      const now = typeof performance !== "undefined" ? performance.now() : Date.now();
      let state = carouselWheelState.get(viewport);
      if (!state) {
        state = { lastAt: -Infinity, lastDir: 0, lastConsumed: false, accum: 0, accumAt: -Infinity };
        carouselWheelState.set(viewport, state);
      }

      const forward = primary > 0;
      const sign = forward ? 1 : -1;
      const button = findCarouselControl(viewport, forward ? ".carousel-next" : ".carousel-previous");
      const canMove = isCarouselControlEnabled(button);

      if (sign === state.lastDir && now - state.lastAt < CAROUSEL_WHEEL_QUIET_MS) {
        state.lastAt = now;
        if (state.lastConsumed) {
          event.preventDefault();
          event.stopPropagation();
        }
        return;
      }

      if (now - state.accumAt > 120 || (state.accum !== 0 && Math.sign(state.accum) !== sign)) {
        state.accum = 0;
      }
      state.accum += primary;
      state.accumAt = now;
      if (Math.abs(state.accum) < CAROUSEL_WHEEL_THRESHOLD_PX) {
        if (canMove) {
          event.preventDefault();
          event.stopPropagation();
        }
        return;
      }
      state.accum = 0;

      state.lastAt = now;
      state.lastDir = sign;
      state.lastConsumed = canMove;
      if (!canMove) {
        return;
      }

      event.preventDefault();
      event.stopPropagation();
      button.click();
    }, { passive: false });
  }
}

function syncLabeledInput(doc, input, text, labelClass) {
  const existing = labeledInputWrappers.get(input);
  if (!text) {
    if (existing) {
      const { label } = existing;
      if (label.parentNode) label.parentNode.insertBefore(input, label);
      label.remove();
      labeledInputWrappers.delete(input);
    }
    return;
  }
  if (existing) {
    existing.label.className = labelClass;
    existing.span.textContent = text;
    return;
  }
  const label = doc.createElement("label");
  label.className = labelClass;
  if (input.hasAttribute("hidden")) label.setAttribute("hidden", "");
  const span = doc.createElement("span");
  span.textContent = text;
  const extraChildren = Array.from(input.childNodes);
  if (input.parentNode) input.parentNode.insertBefore(label, input);
  label.appendChild(input);
  label.appendChild(span);
  for (const child of extraChildren) label.appendChild(child);
  labeledInputWrappers.set(input, { label, span, labelClass });
}

// Portable marks use unit coordinates and straight red, green, blue and alpha bytes.
const DEFAULT_COLOR_WHEEL_CONFIG = Object.freeze({
  radiusFraction: 0.48,
  indicatorRadiusFraction: 0.056,
  dragThrottleMs: 0,
});

function hsvToRgbBytes(hueDeg, sat, val) {
  const h = ((hueDeg % 360) + 360) % 360;
  const c = val * sat;
  const x = c * (1 - Math.abs(((h / 60) % 2) - 1));
  const m = val - c;
  let r1 = 0, g1 = 0, b1 = 0;
  if (h < 60) [r1, g1, b1] = [c, x, 0];
  else if (h < 120) [r1, g1, b1] = [x, c, 0];
  else if (h < 180) [r1, g1, b1] = [0, c, x];
  else if (h < 240) [r1, g1, b1] = [0, x, c];
  else if (h < 300) [r1, g1, b1] = [x, 0, c];
  else [r1, g1, b1] = [c, 0, x];
  return [
    Math.round(Math.max(0, Math.min(1, r1 + m)) * 255),
    Math.round(Math.max(0, Math.min(1, g1 + m)) * 255),
    Math.round(Math.max(0, Math.min(1, b1 + m)) * 255),
  ];
}

const wheelBackdropCache = new Map();
function colorWheelBackdrop(doc, w, h, radiusFraction) {
  const key = w + "x" + h;
  const cached = wheelBackdropCache.get(key);
  if (cached) return cached;
  const off = doc.createElement("canvas");
  off.width = w;
  off.height = h;
  const ctx = off.getContext("2d");
  const img = ctx.createImageData(w, h);
  const data = img.data;
  const cx = w / 2;
  const cy = h / 2;
  const radius = Math.min(w, h) * radiusFraction;
  for (let py = 0; py < h; py++) {
    const dy = py + 0.5 - cy;
    for (let px = 0; px < w; px++) {
      const dx = px + 0.5 - cx;
      const dist = Math.hypot(dx, dy);
      const edgeAlpha = Math.max(0, Math.min(1, radius + 0.75 - dist));
      if (edgeAlpha <= 0) continue;
      const sat = Math.min(1, dist / Math.max(1, radius));
      const hue = ((Math.atan2(dy, dx) * 180) / Math.PI + 90 + 360) % 360;
      const [r, g, b] = hsvToRgbBytes(hue, sat, 1);
      const idx = (py * w + px) * 4;
      data[idx] = r;
      data[idx + 1] = g;
      data[idx + 2] = b;
      data[idx + 3] = Math.round(edgeAlpha * 255);
    }
  }
  ctx.putImageData(img, 0, 0);
  if (wheelBackdropCache.size > 16) wheelBackdropCache.clear();
  wheelBackdropCache.set(key, off);
  return off;
}

function readWheelStateFromDrawing(canvas, drawing, config) {
  const raw = typeof canvas.value === "string" ? canvas.value : "";
  const parts = raw.split(",");
  if (parts.length === 2) {
    const hue = Number(parts[0]);
    const sat = Number(parts[1]);
    if (Number.isFinite(hue) && Number.isFinite(sat)) {
      const clampedHue = ((hue % 360) + 360) % 360;
      const clampedSat = Math.max(0, Math.min(100, sat));
      const angle = (clampedHue * Math.PI) / 180 - Math.PI / 2;
      const radius = (clampedSat / 100) * config.radiusFraction;
      return {
        hue: clampedHue,
        sat: clampedSat,
        nx: 0.5 + radius * Math.cos(angle),
        ny: 0.5 + radius * Math.sin(angle),
      };
    }
  }
  const fill = drawing.marks.find(m => m.name === "wheel-indicator-fill");
  if (fill && fill.commands.length > 0) {
    let minX = 1, maxX = 0, minY = 1, maxY = 0;
    for (const c of fill.commands) {
      if (c.verb === wire.DrawingVerb.Close) continue;
      if (c.x < minX) minX = c.x;
      if (c.x > maxX) maxX = c.x;
      if (c.y < minY) minY = c.y;
      if (c.y > maxY) maxY = c.y;
    }
    const nx = (minX + maxX) / 2;
    const ny = (minY + maxY) / 2;
    const dx = nx - 0.5;
    const dy = ny - 0.5;
    const hue = ((Math.atan2(dy, dx) * 180) / Math.PI + 90 + 360) % 360;
    const sat = Math.min(100, (Math.hypot(dx, dy) / config.radiusFraction) * 100);
    return { hue, sat, nx, ny };
  }
  return { hue: 0, sat: 0, nx: 0.5, ny: 0.5 };
}

function bindColorWheelSurface(canvas, drawing, config = DEFAULT_COLOR_WHEEL_CONFIG) {
  const host = canvas.ownerDocument.defaultView ?? globalThis;
  const doc = canvas.ownerDocument;
  canvas.style.cursor = "crosshair";
  canvas.style.touchAction = "none";

  let state = readWheelStateFromDrawing(canvas, drawing, config);
  const fillMark = drawing.marks.find(m => m.name === "wheel-indicator-fill");
  let fillColor = fillMark ? ("#" + fillMark.color.toString(16).padStart(8, "0")) : null;
  let dragging = false;
  let activePointer = null;
  let lastDispatched = "";
  let lastDispatchAt = 0;
  let throttleTimer = null;
  let pendingEmitMicrotask = false;
  let rafId = 0;

  const syncDataset = () => {
    canvas.setAttribute("data-wheel-x", state.nx.toFixed(4));
    canvas.setAttribute("data-wheel-y", state.ny.toFixed(4));
  };
  syncDataset();

  const paintWheel = () => {
    rafId = 0;
    if (!canvas.isConnected) return;
    const { width, height } = canvas.getBoundingClientRect();
    if (!width || !height) return;
    const scale = host.devicePixelRatio || 1;
    const w = Math.round(width * scale);
    const h = Math.round(height * scale);
    if (canvas.width !== w) canvas.width = w;
    if (canvas.height !== h) canvas.height = h;
    const ctx = canvas.getContext("2d");
    ctx.clearRect(0, 0, w, h);

    const backdrop = colorWheelBackdrop(doc, w, h, config.radiusFraction);
    ctx.drawImage(backdrop, 0, 0);

    const side = Math.min(w, h);
    const tx = state.nx * w;
    const ty = state.ny * h;
    const thumbRadius = Math.max(4 * scale, side * config.indicatorRadiusFraction);
    const [r, g, b] = hsvToRgbBytes(state.hue, state.sat / 100, 1);
    const innerFill = dragging || !fillColor ? `rgb(${r}, ${g}, ${b})` : fillColor;

    ctx.save();
    ctx.beginPath();
    ctx.arc(tx, ty, thumbRadius, 0, Math.PI * 2);
    ctx.shadowColor = "rgba(0, 0, 0, 0.35)";
    ctx.shadowBlur = 4 * scale;
    ctx.shadowOffsetY = 1 * scale;
    ctx.fillStyle = innerFill;
    ctx.fill();
    ctx.restore();

    ctx.beginPath();
    ctx.arc(tx, ty, thumbRadius, 0, Math.PI * 2);
    ctx.lineWidth = Math.max(2, 2.5 * scale);
    ctx.strokeStyle = "#ffffff";
    ctx.stroke();

    ctx.beginPath();
    ctx.arc(tx, ty, thumbRadius + Math.max(1, 1.25 * scale), 0, Math.PI * 2);
    ctx.lineWidth = Math.max(0.75, 0.9 * scale);
    ctx.strokeStyle = "rgba(0, 0, 0, 0.28)";
    ctx.stroke();
  };

  const schedulePaint = () => {
    if (rafId) return;
    if (host.requestAnimationFrame) rafId = host.requestAnimationFrame(paintWheel);
    else { rafId = 1; queueMicrotask(paintWheel); }
  };

  const emitChange = (immediate) => {
    const payload = `${Math.round(state.hue)},${Math.round(state.sat)}`;
    if (payload === lastDispatched) return;
    const fire = () => {
      throttleTimer = null;
      lastDispatchAt = Date.now();
      lastDispatched = payload;
      const target = (canvas.isConnected ? canvas : doc.getElementById(canvas.id)) ?? canvas;
      target.value = payload;
      const EventType = host.Event ?? globalThis.Event;
      target.dispatchEvent(new EventType("change", { bubbles: true }));
    };
    if (immediate) {
      if (throttleTimer !== null) { host.clearTimeout(throttleTimer); throttleTimer = null; }
      fire();
      return;
    }
    const elapsed = Date.now() - lastDispatchAt;
    if (elapsed >= config.dragThrottleMs) {
      fire();
    } else if (throttleTimer === null) {
      throttleTimer = host.setTimeout(fire, config.dragThrottleMs - elapsed);
    }
  };

  const updateFromEvent = (event, shouldEmit, immediate) => {
    const target = (canvas.isConnected ? canvas : doc.getElementById(canvas.id)) ?? canvas;
    const rect = target.getBoundingClientRect();
    if (!rect.width || !rect.height) return;
    const rawDx = (event.clientX - rect.left) / rect.width - 0.5;
    const rawDy = (event.clientY - rect.top) / rect.height - 0.5;
    const maxR = config.radiusFraction;
    const dist = Math.hypot(rawDx, rawDy);
    const clampedDist = Math.min(dist, maxR);
    const scaleBack = dist > 1e-6 ? clampedDist / dist : 0;
    const dx = rawDx * scaleBack;
    const dy = rawDy * scaleBack;
    const hue = ((Math.atan2(dy, dx) * 180) / Math.PI + 90 + 360) % 360;
    const sat = Math.max(0, Math.min(100, (clampedDist / maxR) * 100));
    state = { hue, sat, nx: 0.5 + dx, ny: 0.5 + dy };
    fillColor = null;
    syncDataset();
    paintWheel();
    if (shouldEmit) emitChange(immediate);
  };

  const onPointerDown = (event) => {
    if (event.button !== undefined && event.button !== 0) return;
    event.preventDefault();
    dragging = true;
    canvas.__eweWheelDragging = true;
    activePointer = event.pointerId ?? null;
    lastDispatchAt = Date.now();
    try {
      if (activePointer !== null && canvas.setPointerCapture) canvas.setPointerCapture(activePointer);
    } catch (_) {}
    updateFromEvent(event, false, false);
  };

  const onPointerMove = (event) => {
    if (!dragging) return;
    if (activePointer !== null && event.pointerId !== undefined && event.pointerId !== activePointer) return;
    updateFromEvent(event, false, false);
    if (!pendingEmitMicrotask) {
      pendingEmitMicrotask = true;
      queueMicrotask(() => {
        if (!pendingEmitMicrotask) return;
        pendingEmitMicrotask = false;
        emitChange(true);
      });
    }
  };

  const finishDrag = (event) => {
    if (!dragging) return;
    if (activePointer !== null && event.pointerId !== undefined && event.pointerId !== activePointer) return;
    pendingEmitMicrotask = false;
    updateFromEvent(event, true, true);
    dragging = false;
    canvas.__eweWheelDragging = false;
    try {
      if (activePointer !== null && canvas.releasePointerCapture) canvas.releasePointerCapture(activePointer);
    } catch (_) {}
    activePointer = null;
  };

  canvas.addEventListener("pointerdown", onPointerDown);
  canvas.addEventListener("pointermove", onPointerMove);
  canvas.addEventListener("pointerup", finishDrag);
  canvas.addEventListener("pointercancel", finishDrag);

  const observer = new host.ResizeObserver(schedulePaint);
  const unsubTheme = subscribeThemeChanges(doc, schedulePaint);
  observer.observe(canvas);
  queueMicrotask(paintWheel);

  return {
    disconnect() {
      canvas.__eweWheelDragging = false;
      if (rafId && host.cancelAnimationFrame) host.cancelAnimationFrame(rafId);
      if (throttleTimer !== null) host.clearTimeout(throttleTimer);
      canvas.removeEventListener("pointerdown", onPointerDown);
      canvas.removeEventListener("pointermove", onPointerMove);
      canvas.removeEventListener("pointerup", finishDrag);
      canvas.removeEventListener("pointercancel", finishDrag);
      observer.disconnect();
      unsubTheme();
    },
  };
}

const portableDrawings = new WeakMap();
function bindPortableDrawing(canvas, drawing) {
  const names = new Set();
  const unit = n => n >= 0 && n <= 1;
  if (canvas.tagName !== "CANVAS" || ![wire.DrawingFit.Contain, wire.DrawingFit.Stretch].includes(drawing.fit)) {
    throw problem("BadFrame");
  }
  for (const mark of drawing.marks) {
    if (!mark.name || !/^[a-z_][a-z0-9_-]*$/i.test(mark.name) || names.has(mark.name) || !unit(mark.strokeWidth)) throw problem("BadFrame");
    names.add(mark.name);
    let open = false, segment = false;
    for (const c of mark.commands) {
      if (c.verb !== wire.DrawingVerb.Close && (!unit(c.x) || !unit(c.y))) throw problem("BadFrame");
      if (c.verb === wire.DrawingVerb.Move) open = true;
      else if (!open) throw problem("BadFrame");
      else if (c.verb === wire.DrawingVerb.Close) open = false;
      else if (c.verb === wire.DrawingVerb.Line) segment = true;
      else if (c.verb === wire.DrawingVerb.Cubic && [c.controlX,c.controlY,c.nextControlX,c.nextControlY].every(unit)) segment = true;
      else throw problem("BadFrame");
    }
    if (!segment) throw problem("BadFrame");
  }
  portableDrawings.get(canvas)?.disconnect();
  if (canvas.classList?.contains("color-sheet-wheel") || drawing.marks.some(m => m.name === "wheel-indicator-ring")) {
    portableDrawings.set(canvas, bindColorWheelSurface(canvas, drawing, DEFAULT_COLOR_WHEEL_CONFIG));
    return;
  }
  const host = canvas.ownerDocument.defaultView ?? globalThis;
  // Delegate interactive charts to the shared chart engine; keep plain icons lightweight.
  if (isChartCanvas(canvas)) {
    portableDrawings.set(canvas, bindChartSurface(canvas, drawing, wire));
    return;
  }
  let delegated = null;
  let rafId = 0;
  const paintIcon = () => {
    rafId = 0;
    if (!canvas.isConnected) return;
    if (isChartCanvas(canvas)) {
      observer.disconnect();
      unsubTheme();
      delegated = bindChartSurface(canvas, drawing, wire);
      portableDrawings.set(canvas, delegated);
      return;
    }
    const { width, height } = canvas.getBoundingClientRect();
    if (!width || !height) return;
    const scale = host.devicePixelRatio || 1;
    const w = Math.round(width * scale), h = Math.round(height * scale);
    if (canvas.width !== w) canvas.width = w;
    if (canvas.height !== h) canvas.height = h;
    const ctx = canvas.getContext("2d");
    ctx.clearRect(0, 0, w, h);
    const side = Math.min(w, h);
    const contain = drawing.fit === wire.DrawingFit.Contain;
    const dx = contain ? side : w, dy = contain ? side : h;
    const x = v => (w - dx) / 2 + v * dx;
    const y = v => (h - dy) / 2 + v * dy;
    const tint = host.getComputedStyle?.(canvas)?.getPropertyValue("--ewe-drawing-color")?.trim() || "";
    for (const mark of drawing.marks) {
      ctx.beginPath();
      for (const c of mark.commands) {
        switch (c.verb) {
          case wire.DrawingVerb.Move: ctx.moveTo(x(c.x), y(c.y)); break;
          case wire.DrawingVerb.Line: ctx.lineTo(x(c.x), y(c.y)); break;
          case wire.DrawingVerb.Cubic: ctx.bezierCurveTo(x(c.controlX), y(c.controlY), x(c.nextControlX), y(c.nextControlY), x(c.x), y(c.y)); break;
          case wire.DrawingVerb.Close: ctx.closePath(); break;
        }
      }
      const alpha = (mark.color & 0xff) / 255;
      const color = tint || ("#" + mark.color.toString(16).padStart(8, "0"));
      const prevAlpha = ctx.globalAlpha;
      if (tint && alpha < 1) ctx.globalAlpha = prevAlpha * alpha;
      if (mark.strokeWidth) {
        ctx.strokeStyle = color;
        ctx.lineWidth = side * mark.strokeWidth;
        ctx.stroke();
      } else {
        ctx.fillStyle = color;
        ctx.fill();
      }
      ctx.globalAlpha = prevAlpha;
    }
  };
  const schedule = () => {
    if (rafId) return;
    if (host.requestAnimationFrame) rafId = host.requestAnimationFrame(paintIcon);
    else { rafId = 1; queueMicrotask(paintIcon); }
  };
  const observer = new host.ResizeObserver(schedule);
  const unsubTheme = subscribeThemeChanges(canvas.ownerDocument, schedule);
  portableDrawings.set(canvas, {
    disconnect() {
      canvas.__eweWheelDragging = false;
      if (rafId && host.cancelAnimationFrame) host.cancelAnimationFrame(rafId);
      observer.disconnect();
      unsubTheme();
      delegated?.disconnect();
    },
  });
  observer.observe(canvas);
  queueMicrotask(paintIcon);
}

// The virtual list sends a zero-based row range with an exclusive end.
const viewportBindings = new WeakMap();
const viewportState = new WeakMap();

function parseViewportSettings(node) {
  const settings = Array.from(node.classList ?? []).find(word => word.startsWith("virtual-viewport-"));
  if (!settings) return null;
  const [height, total, start, end, limit] = settings.slice("virtual-viewport-".length).split("-").map(Number);
  if (![height, total, start, end, limit].every(Number.isSafeInteger) || !height || !total || !limit || start > end || end > total) {
    return null;
  }
  return { height, total, start, end, limit };
}

function parseViewportJump(node, settings) {
  const token = Array.from(node.classList ?? []).find(word => word.startsWith("virtual-jump-"));
  if (!token) return null;
  if (token.startsWith("virtual-jump-bottom-")) {
    const viewH = node.clientHeight || settings.limit * settings.height;
    return { token, targetTop: Math.max(0, settings.total * settings.height - viewH) };
  }
  if (token.startsWith("virtual-jump-center-")) {
    const row = Number(token.slice("virtual-jump-center-".length).split("-")[0]);
    if (!Number.isSafeInteger(row)) return null;
    const viewH = node.clientHeight || settings.limit * settings.height;
    return { token, targetTop: Math.max(0, row * settings.height - Math.max(0, (viewH - settings.height) / 2)) };
  }
  const row = Number(token.slice("virtual-jump-".length).split("-")[0]);
  if (!Number.isSafeInteger(row)) return null;
  return { token, targetTop: row * settings.height };
}

function syncViewportMetrics(node, settings) {
  node.setAttribute("data-ewe-viewport", "");
  node.style.setProperty("--ewe-row-height", settings.height + "px");
  node.style.setProperty("--ewe-viewport-height", settings.limit * settings.height + "px");
  node.style.setProperty("--ewe-before", settings.start * settings.height + "px");
  node.style.setProperty("--ewe-after", (settings.total - settings.end) * settings.height + "px");
}

function bindViewport(node) {
  const host = node.ownerDocument.defaultView ?? globalThis;
  const state = { previous: undefined, initialized: false, appliedJump: null };
  viewportState.set(node, state);
  const update = () => {
    const settings = parseViewportSettings(node);
    if (!settings || !node.clientHeight || node.hasAttribute("disabled")) return;
    const { height, total, start, end, limit } = settings;
    if (!state.initialized) {
      syncViewportMetrics(node, settings);
      const jump = parseViewportJump(node, settings);
      if (jump) {
        node.scrollTop = jump.targetTop;
        state.appliedJump = jump.token;
      } else if (node.scrollTop === 0 && start > 0) {
        node.scrollTop = start * height;
      }
      state.previous = start + ":" + end;
      state.initialized = true;
    }
    const first = Math.min(total - 1, Math.floor(Math.max(0, node.scrollTop) / height));
    const last = Math.min(total, first + limit, Math.ceil((node.scrollTop + node.clientHeight) / height));
    const value = first + ":" + last;
    if (first >= last || state.previous === value) return;
    state.previous = value;
    node.dispatchEvent(new host.CustomEvent("viewport", { detail: value }));
  };
  const observer = new host.ResizeObserver(update);
  observer.observe(node);
  node.addEventListener("scroll", update);
  viewportBindings.set(node, () => {
    observer.disconnect();
    node.removeEventListener("scroll", update);
    node.removeAttribute("data-ewe-viewport");
    for (const key of ["row-height", "viewport-height", "before", "after"]) node.style.removeProperty("--ewe-" + key);
    viewportState.delete(node);
    viewportBindings.delete(node);
  });
}

const propStyles = { PADDING: "padding", SPACING: "gap", WIDTH: "width", HEIGHT: "height" };
function applyProp(node, id, type, value) {
  if (!value || wire.PropValue[type] !== vocab.PROP_KIND[id]) throw problem("BadFrame");
  const prop = wire.PropId[id];
  const v = value.v;
  if (Object.hasOwn(propStyles, prop)) {
    node.style[propStyles[prop]] = v.unit === wire.LengthUnit.Auto ? "auto" :
      String(v.value) + (v.unit === wire.LengthUnit.Percent ? "%" : "px");
    return;
  }
  switch (prop) {
    case "DRAWING": bindPortableDrawing(node, value); break;
    case "ID": node.setAttribute("id", v); break;
    case "LANG": node.setAttribute("lang", v); break;
    case "DIR": node.setAttribute("dir", v); break;
    case "ALIGN": node.style.alignItems = ["flex-start", "center", "flex-end", "stretch"][v]; break;
    case "AXIS": node.style.flexDirection = v === wire.Axis.Horizontal ? "row" : "column"; break;
    case "FONT": node.style.font = "var(--ewe-font-" + value.id + ")"; break;
    case "COLOR": case "BACKGROUND":
      node.style[prop === "COLOR" ? "color" : "backgroundColor"] = "var(--ewe-color-" + value.id + ")"; break;
    case "ENABLED": case "HIDDEN": {
      const attr = prop === "HIDDEN" ? "hidden" : "disabled";
      const hidden = prop === "HIDDEN";
      if (hidden ? v : !v) node.setAttribute(attr, "");
      else node.removeAttribute(attr);
      if (hidden) {
        const wrapper = labeledInputWrappers.get(node);
        if (wrapper) {
          if (v) wrapper.label.setAttribute("hidden", "");
          else wrapper.label.removeAttribute("hidden");
        }
      }
      break;
    }
    case "UTILITY_CLASSES": applyClasses(node, v); break;
    case "A11Y_LABEL": node.setAttribute("aria-label", v ?? ""); break;
    case "SOURCE": {
      let src = v ?? "";
      if (src && !src.includes("/") && !/^[a-zA-Z][a-zA-Z0-9+.-]*:/.test(src)) {
        src = "/explorer-media/" + (src.endsWith(".svg") ? src : src + ".svg");
      }
      node.setAttribute("src", src);
      syncTintedIconMask(node);
      break;
    }
    case "PLACEHOLDER": node.setAttribute("placeholder", v ?? ""); break;
    case "VALUE":
      if (node.tagName === "INPUT" || node.tagName === "TEXTAREA") {
        syncFormattedInputFromRaw(node, v ?? "");
      } else {
        node.value = v ?? "";
      }
      break;
    case "CHECKED":
      node.checked = v;
      if (node.tagName === "BUTTON") node.setAttribute("aria-pressed", String(v));
      break;
    case "INDETERMINATE": node.indeterminate = v; break;
    case "EXPANDED": node.setAttribute("aria-expanded", String(v)); break;
    case "RANGE_MIN": node.setAttribute("min", v); break;
    case "RANGE_MAX": node.setAttribute("max", v); break;
    case "RANGE_STEP": node.setAttribute("step", v); break;
    case "SLIDER_SCALE": node.setAttribute("data-slider-scale", v); break;
    default: throw problem("UnknownOp");
  }
}

function dispatchEvent(target, name, detail) {
  const EventType = target.ownerDocument?.defaultView?.CustomEvent ?? globalThis.CustomEvent;
  target.dispatchEvent?.(EventType ? new EventType(name, { bubbles: true, detail }) : { type: name, detail, bubbles: true });
}

// Find the nearest ancestor that names a form. A bottom sheet names a form.
function namedForm(node) {
  const sheet = node?.closest?.(".ewe-bottom-sheet");
  if (sheet) return sheet;
  let parent = node?.parentElement ?? null;
  while (parent) {
    if (parent.classList?.contains?.("ewe-bottom-sheet") || parent.hasAttribute?.("id")) return parent;
    parent = parent.parentElement;
  }
  return null;
}

// A submit button can use the value of one enabled sibling field in its form.
export function sheetSubmitField(button) {
  if (!button.classList?.contains("ewe-submit-button") || !namedForm(button)) return null;
  const fields = Array.from(button.parentElement.children).filter(node =>
    node.tagName === "INPUT" && !node.disabled && !node.hidden && node.hasAttribute("primal:onsubmit"));
  return fields.length === 1 ? fields[0] : null;
}

// Send one submit gesture to the input that owns the action.
function submitInput(input) {
  if (!input || input.disabled) return;
  const EventType = input.ownerDocument.defaultView.Event;
  input.dispatchEvent(new EventType("submit", { cancelable: true }));
}

// A sheet forwards a submit gesture to the input that owns the action.
function wireBottomSheet(sheet, options) {
  sheet.addEventListener("keydown", event => {
    const input = event.target;
    if (event.key !== "Enter" || event.isComposing || input.closest(".ewe-bottom-sheet") !== sheet) return;
    if (input.tagName !== "INPUT" || !input.hasAttribute("primal:onsubmit")) return;
    event.preventDefault();
    if (!event.repeat) submitInput(input);
  }, options);
  sheet.addEventListener("click", event => {
    const button = event.target.closest?.('button.ewe-submit-button');
    if (!button || button.closest(".ewe-bottom-sheet") !== sheet || button.hasAttribute("primal:onclick")) return;
    submitInput(sheetSubmitField(button));
  }, options);
}

// A named form forwards a submit gesture from its siblings to its one field.
function installNamedFormWiring(doc) {
  if (!doc?.addEventListener || doc.__eweNamedFormWiring) return;
  doc.__eweNamedFormWiring = true;
  doc.addEventListener("keydown", event => {
    const input = event.target;
    if (event.key !== "Enter" || event.isComposing) return;
    if (input.tagName !== "INPUT" || !input.hasAttribute("primal:onsubmit")) return;
    if (input.closest(".ewe-bottom-sheet") || !namedForm(input)) return;
    event.preventDefault();
    if (!event.repeat) submitInput(input);
  });
  doc.addEventListener("click", event => {
    const button = event.target.closest?.('button.ewe-submit-button');
    if (!button || button.hasAttribute("primal:onclick") || button.closest(".ewe-bottom-sheet")) return;
    if (!namedForm(button)) return;
    submitInput(sheetSubmitField(button));
  });
}

function gridRectOverlaps(a, b) {
  return a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
}

function gridSortedIndices(items, compact) {
  const order = items.map((_, ix) => ix);
  if (compact === "horizontal") {
    order.sort((a, b) => (items[a].x - items[b].x) || (items[a].y - items[b].y));
  } else {
    order.sort((a, b) => (items[a].y - items[b].y) || (items[a].x - items[b].x));
  }
  return order;
}

function gridFirstCollision(items, among, rect, skip) {
  for (const other of among) {
    if (other !== skip && gridRectOverlaps(rect, items[other])) return other;
  }
  return -1;
}

function gridAnyCollision(items, rect, skip) {
  for (let other = 0; other < items.length; other += 1) {
    if (other !== skip && gridRectOverlaps(rect, items[other])) return true;
  }
  return false;
}

function gridCollisions(items, order, ix) {
  const rect = items[ix];
  const hits = [];
  for (const other of order) {
    if (other !== ix && gridRectOverlaps(rect, items[other])) hits.push(other);
  }
  return hits;
}

function gridCompactItem(items, placed, ix, compact, columns) {
  if (compact === "vertical") {
    let floor = 0;
    for (const p of placed) {
      const end = items[p].y + items[p].h;
      if (end > floor) floor = end;
    }
    items[ix].y = Math.min(items[ix].y, floor);
    for (;;) {
      while (items[ix].y > 0) {
        const probe = { x: items[ix].x, y: items[ix].y - 1, w: items[ix].w, h: items[ix].h };
        if (gridFirstCollision(items, placed, probe, ix) !== -1) break;
        items[ix].y -= 1;
      }
      const other = gridFirstCollision(items, placed, items[ix], ix);
      if (other !== -1) items[ix].y = items[other].y + items[other].h;
      else break;
    }
  } else if (compact === "horizontal") {
    for (;;) {
      while (items[ix].x > 0) {
        const probe = { x: items[ix].x - 1, y: items[ix].y, w: items[ix].w, h: items[ix].h };
        if (gridFirstCollision(items, placed, probe, ix) !== -1) break;
        items[ix].x -= 1;
      }
      if (items[ix].x + items[ix].w > columns) {
        items[ix].x = 0;
        items[ix].y += 1;
        continue;
      }
      const other = gridFirstCollision(items, placed, items[ix], ix);
      if (other !== -1) {
        items[ix].x = items[other].x + items[other].w;
        if (items[ix].x + items[ix].w > columns) {
          items[ix].x = 0;
          items[ix].y += 1;
        }
      } else {
        break;
      }
    }
  }
}

function gridSettle(items, columns, compact, priority) {
  const cols = Math.max(1, columns);
  if (compact !== "free") {
    const placed = [];
    for (let ix = 0; ix < items.length; ix += 1) {
      if (items[ix].pinned) placed.push(ix);
    }
    for (const ix of gridSortedIndices(items, compact)) {
      if (items[ix].pinned) continue;
      gridCompactItem(items, placed, ix, compact, cols);
      placed.push(ix);
    }
    return;
  }
  const placed = [];
  for (let ix = 0; ix < items.length; ix += 1) {
    if (items[ix].pinned) placed.push(ix);
  }
  if (priority !== null && priority >= 0 && !items[priority].pinned) {
    placed.push(priority);
  }
  for (const ix of gridSortedIndices(items, "free")) {
    if (placed.includes(ix)) continue;
    let other = gridFirstCollision(items, placed, items[ix], ix);
    while (other !== -1) {
      items[ix].y = items[other].y + items[other].h;
      other = gridFirstCollision(items, placed, items[ix], ix);
    }
    placed.push(ix);
  }
}

function createGridPush(compact, len) {
  const moved = new Array(len).fill(false);
  const moveElement = (items, ix, x, y, userAction) => {
    if (items[ix].pinned) return;
    const oldX = items[ix].x;
    const oldY = items[ix].y;
    const nextX = x === null ? oldX : x;
    const nextY = y === null ? oldY : y;
    if (nextX === oldX && nextY === oldY) return;
    items[ix].x = nextX;
    items[ix].y = nextY;
    moved[ix] = true;
    const order = gridSortedIndices(items, compact);
    const movingBack = compact === "horizontal" ? oldX >= nextX : oldY >= nextY;
    if (movingBack) order.reverse();
    for (const other of gridCollisions(items, order, ix)) {
      if (moved[other]) continue;
      if (items[other].pinned) away(items, other, ix, userAction);
      else away(items, ix, other, userAction);
    }
  };
  const away = (items, obstacle, mover, userAction) => {
    const horizontal = compact === "horizontal";
    if (userAction) {
      const o = items[obstacle];
      const m = items[mover];
      const probe = {
        x: horizontal ? Math.max(0, o.x - m.w) : m.x,
        y: horizontal ? m.y : Math.max(0, o.y - m.h),
        w: m.w,
        h: m.h,
      };
      let blocked = false;
      for (let other = 0; other < items.length; other += 1) {
        if (other !== mover && other !== obstacle && gridRectOverlaps(probe, items[other])) {
          blocked = true;
          break;
        }
      }
      if (!blocked && !gridRectOverlaps(probe, o)) {
        moveElement(items, mover, horizontal ? probe.x : null, horizontal ? null : probe.y, false);
        return;
      }
    }
    const o = items[obstacle];
    moveElement(items, mover, horizontal ? o.x + o.w : null, horizontal ? null : o.y + o.h, false);
  };
  return { moved, moveElement };
}

function cloneGridItems(origItems) {
  return origItems.map(item => ({
    x: item.x,
    y: item.y,
    w: item.w,
    h: item.h,
    minW: item.minW,
    minH: item.minH,
    maxW: item.maxW,
    maxH: item.maxH,
    pinned: item.pinned,
  }));
}

function simulateGridMove(origItems, idx, col, row, cols, compact, preventCollision) {
  const next = cloneGridItems(origItems);
  const clampedCol = Math.max(0, Math.min(Math.max(0, cols - next[idx].w), col));
  const clampedRow = Math.max(0, row);
  if (preventCollision) {
    const probe = { x: clampedCol, y: clampedRow, w: next[idx].w, h: next[idx].h };
    if (gridAnyCollision(next, probe, idx)) return cloneGridItems(origItems);
  }
  createGridPush(compact, next.length).moveElement(next, idx, clampedCol, clampedRow, true);
  gridSettle(next, cols, compact, idx);
  return next;
}

function simulateGridResize(origItems, idx, rawW, rawH, cols, compact, preventCollision) {
  const next = cloneGridItems(origItems);
  const item = next[idx];
  const maxW = Math.max(1, Math.min(item.maxW, Math.max(0, cols - item.x)));
  const maxH = Math.max(1, item.maxH);
  const minW = Math.min(item.minW, maxW);
  const minH = Math.min(item.minH, maxH);
  const clampedW = Math.max(minW, Math.min(maxW, rawW));
  const clampedH = Math.max(minH, Math.min(maxH, rawH));
  const startW = item.w;
  const startH = item.h;
  const fitsPinned = (w, h) => {
    const probe = { x: item.x, y: item.y, w, h };
    for (let other = 0; other < next.length; other += 1) {
      if (other !== idx && next[other].pinned && gridRectOverlaps(probe, next[other])) {
        return false;
      }
    }
    return true;
  };
  let chosen = null;
  for (const [w, h] of [[clampedW, clampedH], [clampedW, startH], [startW, clampedH]]) {
    if (fitsPinned(w, h)) {
      chosen = [w, h];
      break;
    }
  }
  if (!chosen) return cloneGridItems(origItems);
  item.w = chosen[0];
  item.h = chosen[1];
  if (preventCollision && gridAnyCollision(next, item, idx)) {
    return cloneGridItems(origItems);
  }
  const push = createGridPush(compact, next.length);
  push.moved[idx] = true;
  for (const other of gridCollisions(next, gridSortedIndices(next, compact), idx)) {
    push.moveElement(next, other, null, item.y + item.h, false);
  }
  gridSettle(next, cols, compact, idx);
  return next;
}

function clearGridPendingCommit(canvas) {
  const pending = canvas?.__eweGridPendingCommit;
  if (!pending) return;
  canvas.__eweGridPendingCommit = null;
  if (pending.timer) clearTimeout(pending.timer);
  canvas.classList.add("grid-settling");
  canvas.classList.remove("grid-dragging");
  canvas.style.minHeight = "";
  for (const tile of canvas.querySelectorAll(".grid-layout-tile")) {
    tile.style.transform = "";
    for (const cls of tile.classList) {
      if (cls.startsWith("grid-w-")) {
        const w = Number.parseInt(cls.slice("grid-w-".length), 10);
        if (Number.isFinite(w)) tile.style.setProperty("--ewe-grid-w", String(Math.max(1, w)));
      } else if (cls.startsWith("grid-h-")) {
        const h = Number.parseInt(cls.slice("grid-h-".length), 10);
        if (Number.isFinite(h)) tile.style.setProperty("--ewe-grid-h", String(Math.max(1, h)));
      }
    }
  }
  // Force style flush while transitions are disabled so tiles hand off with 0px jump.
  void canvas.offsetHeight;
  canvas.classList.remove("grid-settling");
}

function installGridLayoutWiring(doc) {
  if (!doc?.addEventListener || doc.__eweGridLayoutWiring) return;
  doc.__eweGridLayoutWiring = true;
  const win = doc.defaultView ?? globalThis;
  const classInt = (el, prefix, fallback) => {
    for (const cls of el.classList) {
      if (cls.startsWith(prefix)) {
        const parsed = Number.parseInt(cls.slice(prefix.length), 10);
        if (Number.isFinite(parsed)) return parsed;
      }
    }
    return fallback;
  };
  const classStr = (el, prefix) => {
    for (const cls of el.classList) {
      if (cls.startsWith(prefix)) return cls.slice(prefix.length);
    }
    return "";
  };
  const parsePx = value => {
    const parsed = Number.parseFloat(value);
    return Number.isFinite(parsed) ? parsed : 0;
  };
  let activeDrag = null;
  const releaseCapture = drag => {
    if (!drag?.captureEl || drag.pointerId === null) return;
    try {
      if (drag.captureEl.hasPointerCapture?.(drag.pointerId)) {
        drag.captureEl.releasePointerCapture(drag.pointerId);
      }
    } catch {
      // Synthetic or CDP events may not hold native pointer capture.
    }
  };
  const restoreDragVisuals = drag => {
    if (!drag) return;
    releaseCapture(drag);
    drag.canvas.classList.remove("grid-dragging");
    drag.canvas.style.minHeight = "";
    drag.tile.classList.remove("grid-tile-dragging");
    for (const item of drag.origItems) {
      item.el.style.transform = "";
    }
    if (drag.mode === "resize") {
      drag.tile.style.setProperty("--ewe-grid-w", String(drag.origW));
      drag.tile.style.setProperty("--ewe-grid-h", String(drag.origH));
    }
    drag.placeholder?.remove();
  };
  const evaluateDrag = (drag, clientX, clientY) => {
    const canvasRect = drag.canvas.getBoundingClientRect();
    const contentLeft = canvasRect.left + drag.contentOffsetX;
    const contentTop = canvasRect.top + drag.contentOffsetY;
    if (drag.mode === "resize") {
      const visualRight = clientX + drag.resizeOffsetX - contentLeft;
      const visualBottom = clientY + drag.resizeOffsetY - contentTop;
      const visualWidth = visualRight - drag.origX * drag.stepX;
      const visualHeight = visualBottom - drag.origY * drag.stepY;
      const rawW = Math.max(1, Math.round((visualWidth + drag.gap) / drag.stepX));
      const rawH = Math.max(1, Math.round((visualHeight + drag.gap) / drag.stepY));
      const preview = simulateGridResize(
        drag.origItems,
        drag.dragIdx,
        rawW,
        rawH,
        drag.cols,
        drag.compact,
        drag.preventCollision
      );
      return {
        target: { x: drag.origX, y: drag.origY, w: rawW, h: rawH },
        preview,
        moveDx: 0,
        moveDy: 0,
      };
    }
    const visualLeft = clientX - contentLeft - drag.grabOffsetX;
    const visualTop = clientY - contentTop - drag.grabOffsetY;
    const targetX = Math.max(0, Math.min(drag.cols - drag.origW, Math.round(visualLeft / drag.stepX)));
    const targetY = Math.max(0, Math.round(visualTop / drag.stepY));
    const preview = simulateGridMove(
      drag.origItems,
      drag.dragIdx,
      targetX,
      targetY,
      drag.cols,
      drag.compact,
      drag.preventCollision
    );
    return {
      target: { x: targetX, y: targetY, w: drag.origW, h: drag.origH },
      preview,
      moveDx: visualLeft - drag.origX * drag.stepX,
      moveDy: visualTop - drag.origY * drag.stepY,
    };
  };
  const applyPreviewVisuals = (drag, state, settleActive) => {
    const preview = state.preview;
    const pDrag = preview[drag.dragIdx];
    let maxRow = 0;
    for (let i = 0; i < preview.length; i += 1) {
      const endRow = preview[i].y + preview[i].h;
      if (endRow > maxRow) maxRow = endRow;
    }
    drag.canvas.style.minHeight = maxRow > 0
      ? `${maxRow * drag.rowHeight + Math.max(0, maxRow - 1) * drag.gap}px`
      : "";
    if (drag.placeholder) {
      drag.placeholder.style.setProperty("--ewe-grid-col-start", String(pDrag.x + 1));
      drag.placeholder.style.setProperty("--ewe-grid-row-start", String(pDrag.y + 1));
      drag.placeholder.style.setProperty("--ewe-grid-w", String(pDrag.w));
      drag.placeholder.style.setProperty("--ewe-grid-h", String(pDrag.h));
    }
    for (let i = 0; i < drag.origItems.length; i += 1) {
      if (i === drag.dragIdx) continue;
      const orig = drag.origItems[i];
      const next = preview[i];
      const tx = (next.x - orig.x) * drag.stepX;
      const ty = (next.y - orig.y) * drag.stepY;
      orig.el.style.transform = tx === 0 && ty === 0
        ? ""
        : `translate3d(${Math.round(tx)}px, ${Math.round(ty)}px, 0)`;
    }
    if (drag.mode === "resize") {
      drag.tile.style.setProperty("--ewe-grid-w", String(pDrag.w));
      drag.tile.style.setProperty("--ewe-grid-h", String(pDrag.h));
      const tx = (pDrag.x - drag.origX) * drag.stepX;
      const ty = (pDrag.y - drag.origY) * drag.stepY;
      drag.tile.style.transform = tx === 0 && ty === 0
        ? ""
        : `translate3d(${Math.round(tx)}px, ${Math.round(ty)}px, 0)`;
    } else if (settleActive) {
      const tx = (pDrag.x - drag.origX) * drag.stepX;
      const ty = (pDrag.y - drag.origY) * drag.stepY;
      drag.tile.style.transform = tx === 0 && ty === 0
        ? ""
        : `translate3d(${Math.round(tx)}px, ${Math.round(ty)}px, 0)`;
    } else {
      drag.tile.style.transform = `translate3d(${Math.round(state.moveDx)}px, ${Math.round(state.moveDy)}px, 0)`;
    }
  };
  const emitCanvasCommand = (canvas, command) => {
    if (!canvas?.hasAttribute("primal:onchange")) return;
    canvas.value = command;
    dispatchEvent(canvas, "change");
  };
  doc.addEventListener("pointerdown", event => {
    if (event.button !== 0 || activeDrag) return;
    const target = event.target instanceof Element ? event.target : null;
    if (!target) return;
    const resizeEl = target.closest?.(".grid-tile-resize");
    const handleEl = resizeEl ? null : target.closest?.(".grid-tile-handle");
    const tile = (resizeEl ?? handleEl ?? target).closest?.(".grid-layout-tile");
    if (!tile) return;
    if (!resizeEl && !handleEl) {
      if (tile.classList.contains("grid-handle-only")) return;
      if (target.closest?.("button, input, textarea, select, a")) return;
    }
    const canvas = tile.parentElement?.classList?.contains("grid-layout-canvas") ? tile.parentElement : null;
    if (!canvas || !canvas.hasAttribute("primal:onchange")) return;
    clearGridPendingCommit(canvas);
    const tileId = classStr(tile, "grid-item-");
    if (!tileId) return;
    const cols = Math.max(1, classInt(canvas, "grid-cols-", 12));
    const rowHeight = Math.max(1, classInt(canvas, "grid-rowh-", 40));
    const gap = Math.max(0, classInt(canvas, "grid-gap-", 12));
    const compact = canvas.classList.contains("grid-compact-horizontal")
      ? "horizontal"
      : canvas.classList.contains("grid-compact-free")
        ? "free"
        : "vertical";
    const preventCollision = canvas.classList.contains("grid-prevent-collision");
    const editable = canvas.classList.contains("grid-editable");
    const oneColumn = canvas.classList.contains("grid-one-column");
    const pinned = tile.classList.contains("grid-pinned");
    const canvasRect = canvas.getBoundingClientRect();
    const canvasStyle = win.getComputedStyle?.(canvas);
    const borderLeft = parsePx(canvasStyle?.borderLeftWidth);
    const borderRight = parsePx(canvasStyle?.borderRightWidth);
    const borderTop = parsePx(canvasStyle?.borderTopWidth);
    const padLeft = parsePx(canvasStyle?.paddingLeft);
    const padRight = parsePx(canvasStyle?.paddingRight);
    const padTop = parsePx(canvasStyle?.paddingTop);
    const contentOffsetX = borderLeft + padLeft;
    const contentOffsetY = borderTop + padTop;
    const contentWidth = Math.max(1, canvasRect.width - borderLeft - borderRight - padLeft - padRight);
    const colWidth = Math.max(1, (contentWidth - gap * Math.max(0, cols - 1)) / cols);
    const stepX = Math.max(1, colWidth + gap);
    const stepY = Math.max(1, rowHeight + gap);
    const origItems = Array.from(canvas.children)
      .filter(el => el.classList?.contains("grid-layout-tile"))
      .map(el => ({
        el,
        id: classStr(el, "grid-item-"),
        x: classInt(el, "grid-x-", 0),
        y: classInt(el, "grid-y-", 0),
        w: Math.max(1, classInt(el, "grid-w-", 1)),
        h: Math.max(1, classInt(el, "grid-h-", 1)),
        minW: Math.max(1, classInt(el, "grid-minw-", 1)),
        minH: Math.max(1, classInt(el, "grid-minh-", 1)),
        maxW: classInt(el, "grid-maxw-", Number.POSITIVE_INFINITY),
        maxH: classInt(el, "grid-maxh-", Number.POSITIVE_INFINITY),
        pinned: el.classList.contains("grid-pinned"),
      }));
    const dragIdx = origItems.findIndex(item => item.el === tile);
    if (dragIdx < 0) return;
    const tileRect = tile.getBoundingClientRect();
    const captureEl = resizeEl ?? handleEl ?? tile;
    const pointerId = typeof event.pointerId === "number" ? event.pointerId : null;
    if (pointerId !== null) {
      try {
        captureEl.setPointerCapture?.(pointerId);
      } catch {
        // Synthetic or CDP pointerdown may not have an active pointer ID.
      }
    }
    const orig = origItems[dragIdx];
    activeDrag = {
      canvas,
      tile,
      tileId,
      dragIdx,
      origItems,
      captureEl,
      pointerId,
      mode: resizeEl ? "resize" : "move",
      originX: event.clientX,
      originY: event.clientY,
      grabOffsetX: event.clientX - tileRect.left,
      grabOffsetY: event.clientY - tileRect.top,
      resizeOffsetX: tileRect.right - event.clientX,
      resizeOffsetY: tileRect.bottom - event.clientY,
      contentOffsetX,
      contentOffsetY,
      moved: false,
      cols,
      rowHeight,
      gap,
      stepX,
      stepY,
      compact,
      preventCollision,
      origX: orig.x,
      origY: orig.y,
      origW: orig.w,
      origH: orig.h,
      canModify: editable && !oneColumn && !pinned,
      placeholder: null,
    };
    event.preventDefault();
  });
  win.addEventListener("pointermove", event => {
    const drag = activeDrag;
    if (!drag) return;
    const dx = event.clientX - drag.originX;
    const dy = event.clientY - drag.originY;
    if (!drag.moved && Math.hypot(dx, dy) >= 3) {
      drag.moved = true;
      if (drag.canModify) {
        drag.canvas.classList.add("grid-dragging");
        drag.tile.classList.add("grid-tile-dragging");
        const ghost = doc.createElement("div");
        ghost.className = "ewe-grid-placeholder";
        drag.canvas.appendChild(ghost);
        drag.placeholder = ghost;
      }
    }
    if (!drag.moved || !drag.canModify) return;
    const state = evaluateDrag(drag, event.clientX, event.clientY);
    applyPreviewVisuals(drag, state, false);
  });
  const finishDrag = event => {
    const drag = activeDrag;
    if (!drag) return;
    activeDrag = null;
    releaseCapture(drag);
    if (!drag.moved || !drag.canModify) {
      restoreDragVisuals(drag);
      if (!drag.moved) drag.tile.focus?.({ preventScroll: true });
      emitCanvasCommand(drag.canvas, `select:${drag.tileId}`);
      return;
    }
    const state = evaluateDrag(drag, event.clientX, event.clientY);
    const changed = state.preview.some((p, i) => {
      const o = drag.origItems[i];
      return p.x !== o.x || p.y !== o.y || p.w !== o.w || p.h !== o.h;
    });
    drag.placeholder?.remove();
    drag.tile.classList.remove("grid-tile-dragging");
    if (!changed) {
      restoreDragVisuals(drag);
    } else {
      // Hold the exact resolved preview layout until the server frame commits it.
      applyPreviewVisuals(drag, state, true);
      const canvas = drag.canvas;
      const timer = setTimeout(() => clearGridPendingCommit(canvas), 600);
      canvas.__eweGridPendingCommit = { timer };
    }
    const command = drag.mode === "resize"
      ? `resize:${drag.tileId}:${state.target.w}:${state.target.h}`
      : `move:${drag.tileId}:${state.target.x}:${state.target.y}`;
    emitCanvasCommand(drag.canvas, command);
  };
  win.addEventListener("pointerup", finishDrag);
  win.addEventListener("pointercancel", () => {
    if (!activeDrag) return;
    restoreDragVisuals(activeDrag);
    activeDrag = null;
  });
  doc.addEventListener("keydown", event => {
    if (event.key === "Escape" && activeDrag) {
      restoreDragVisuals(activeDrag);
      activeDrag = null;
      event.preventDefault();
      event.stopPropagation();
      return;
    }
    if (event.ctrlKey || event.altKey || event.metaKey || event.repeat) return;
    const dirMap = { ArrowLeft: "left", ArrowRight: "right", ArrowUp: "up", ArrowDown: "down" };
    const dir = dirMap[event.key];
    if (!dir) return;
    const tile = event.target instanceof Element ? event.target.closest?.(".grid-layout-tile") : null;
    if (!tile) return;
    const canvas = tile.parentElement?.classList?.contains("grid-layout-canvas") ? tile.parentElement : null;
    if (!canvas || !canvas.hasAttribute("primal:onchange")) return;
    const tileId = classStr(tile, "grid-item-");
    if (!tileId) return;
    event.preventDefault();
    event.stopPropagation();
    emitCanvasCommand(canvas, `key:${event.shiftKey ? "shift-" : ""}${dir}:${tileId}`);
  });
}

function syncGridLayouts(doc) {
  if (!doc?.querySelectorAll) return;
  for (const canvas of doc.querySelectorAll(".grid-layout-canvas")) {
    clearGridPendingCommit(canvas);
  }
  const tiles = doc.querySelectorAll(".grid-layout-tile");
  if (tiles.length === 0) return;
  installGridLayoutWiring(doc);
  for (const tile of tiles) {
    if (!tile.hasAttribute("tabindex")) tile.setAttribute("tabindex", "0");
  }
}

function installToggleButtonWiring(doc) {
  if (!doc?.addEventListener || doc.__eweToggleButtonWiring) return;
  doc.__eweToggleButtonWiring = true;
  doc.addEventListener("click", event => {
    const button = event.target?.closest?.("button.ewe-toggle-button");
    if (!button || button.disabled || button.getAttribute("aria-disabled") === "true") return;
    if (!button.hasAttribute("primal:onchange")) return;
    const next = !(button.checked === true || button.getAttribute("aria-pressed") === "true");
    button.checked = next;
    button.setAttribute("aria-pressed", String(next));
    dispatchEvent(button, "change");
  });
}

function nodeClassWords(node) {
  if (!node) return [];
  if (typeof node.className === "string" && node.className) {
    return node.className.split(/\s+/).filter(Boolean);
  }
  if (node.classList && typeof node.classList[Symbol.iterator] === "function") {
    return Array.from(node.classList);
  }
  return [];
}

function parseInputFormat(node) {
  const words = nodeClassWords(node);
  if (words.includes("phone-input-mask")) return { kind: "phone" };
  for (const cls of words) {
    if (cls === "input-digits") return { kind: "digits" };
    if (cls === "input-alphanumeric") return { kind: "alphanumeric" };
    if (cls === "input-float") return { kind: "float" };
    if (cls.startsWith("input-pattern-")) {
      const pattern = cls.slice("input-pattern-".length);
      if (pattern) return { kind: "pattern", pattern };
    }
    if (cls.startsWith("input-decimal-")) {
      const digits = Number.parseInt(cls.slice("input-decimal-".length), 10);
      if (Number.isFinite(digits) && digits >= 0) return { kind: "decimal", fractionDigits: digits };
    }
  }
  return null;
}

function rawPhoneMask(text) {
  return String(text ?? "").replace(/[^0-9]/g, "").slice(0, 10);
}

function formatPhoneMask(raw) {
  const digits = rawPhoneMask(raw);
  const pattern = "(999)-999-9999";
  let out = "";
  let cursor = 0;
  for (const symbol of pattern) {
    if (cursor >= digits.length) break;
    if (symbol === "9") {
      out += digits[cursor++];
    } else {
      out += symbol;
    }
  }
  return out;
}

function formatDecimal(raw, fractionDigits) {
  if (raw === "") return "";
  let sign = "";
  let unsigned = raw;
  if (unsigned.startsWith("-") || unsigned.startsWith("+")) {
    sign = unsigned[0];
    unsigned = unsigned.slice(1);
  }
  const dot = unsigned.indexOf(".");
  const whole = dot === -1 ? unsigned : unsigned.slice(0, dot);
  const fraction = dot === -1 ? null : unsigned.slice(dot + 1);
  if (!/^[0-9]*$/.test(whole)) return null;
  if (fraction !== null) {
    if (fractionDigits === 0 || fraction.length > fractionDigits || !/^[0-9]*$/.test(fraction)) {
      return null;
    }
  }
  let grouped = sign;
  for (let i = 0; i < whole.length; i++) {
    if (i > 0 && (whole.length - i) % 3 === 0) grouped += ",";
    grouped += whole[i];
  }
  if (fraction !== null) grouped += "." + fraction;
  return grouped;
}

function formatPattern(raw, pattern) {
  if (raw === "") return "";
  let out = "";
  let cursor = 0;
  for (const slot of pattern) {
    if (cursor >= raw.length) break;
    const ch = raw[cursor];
    if (slot === "A") {
      if (!/[A-Za-z]/.test(ch)) return null;
      out += ch;
      cursor++;
    } else if (slot === "9") {
      if (!/[0-9]/.test(ch)) return null;
      out += ch;
      cursor++;
    } else if (slot === "#") {
      if (!/[A-Za-z0-9]/.test(ch)) return null;
      out += ch;
      cursor++;
    } else {
      out += slot;
    }
  }
  return cursor === raw.length ? out : null;
}

function formatInputValue(format, raw) {
  if (!format) return raw;
  if (raw === "") return "";
  switch (format.kind) {
    case "phone":
      return formatPhoneMask(raw);
    case "decimal":
      return formatDecimal(raw, format.fractionDigits);
    case "pattern":
      return formatPattern(raw, format.pattern);
    case "digits":
      return /^[0-9]+$/.test(raw) ? raw : null;
    case "alphanumeric":
      return /^[A-Za-z0-9]+$/.test(raw) ? raw : null;
    case "float":
      return /^[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?$/.test(raw) ? raw : null;
    default:
      return raw;
  }
}

function patternLiteralSet(pattern) {
  const literals = new Set();
  for (const ch of pattern) {
    if (ch !== "A" && ch !== "9" && ch !== "#") literals.add(ch);
  }
  return literals;
}

function unformatInputValue(format, displayed, caret) {
  const text = String(displayed ?? "");
  const limit = Math.max(0, Math.min(typeof caret === "number" ? caret : text.length, text.length));
  if (!format) return { raw: text, rawCaret: limit };
  if (format.kind === "phone") {
    let raw = "";
    let rawCaret = 0;
    for (let i = 0; i < text.length; i++) {
      if (/[0-9]/.test(text[i]) && raw.length < 10) {
        raw += text[i];
        if (i < limit) rawCaret++;
      }
    }
    return { raw, rawCaret };
  }
  if (format.kind === "decimal") {
    let raw = "";
    let rawCaret = 0;
    for (let i = 0; i < text.length; i++) {
      if (text[i] === ",") continue;
      raw += text[i];
      if (i < limit) rawCaret++;
    }
    return { raw, rawCaret };
  }
  if (format.kind === "pattern") {
    const literals = patternLiteralSet(format.pattern);
    let raw = "";
    let rawCaret = 0;
    for (let i = 0; i < text.length; i++) {
      if (literals.has(text[i])) continue;
      raw += text[i];
      if (i < limit) rawCaret++;
    }
    return { raw, rawCaret };
  }
  return { raw: text, rawCaret: limit };
}

function displayCaretFromRaw(format, formatted, rawCaret) {
  if (!format || rawCaret <= 0) return 0;
  if (format.kind === "decimal") {
    let seen = 0;
    for (let i = 0; i < formatted.length; i++) {
      if (formatted[i] === ",") continue;
      seen++;
      if (seen === rawCaret) return i + 1;
    }
    return formatted.length;
  }
  if (format.kind === "phone") {
    let seen = 0;
    for (let i = 0; i < formatted.length; i++) {
      if (!/[0-9]/.test(formatted[i])) continue;
      seen++;
      if (seen === rawCaret) return i + 1;
    }
    return formatted.length;
  }
  if (format.kind === "pattern") {
    const literals = patternLiteralSet(format.pattern);
    let seen = 0;
    for (let i = 0; i < formatted.length; i++) {
      if (literals.has(formatted[i])) continue;
      seen++;
      if (seen === rawCaret) return i + 1;
    }
    return formatted.length;
  }
  return Math.min(rawCaret, formatted.length);
}

function syncFormattedInputFromRaw(node, rawValue) {
  const raw = String(rawValue ?? "");
  const format = parseInputFormat(node);
  if (!format) {
    node.__eweFormattedInput = false;
    node.__eweRawValue = raw;
    node.__eweLastDisplay = raw;
    node.value = raw;
    return;
  }
  const normalizedRaw = format.kind === "phone" ? rawPhoneMask(raw) : raw;
  const formatted = formatInputValue(format, normalizedRaw);
  const display = formatted ?? normalizedRaw;
  node.__eweFormattedInput = true;
  node.__eweRawValue = normalizedRaw;
  node.__eweLastDisplay = display;
  node.value = display;
}

function syncFocusedValueReadouts(doc, preferredActive = null) {
  if (!doc?.querySelectorAll) return;
  const readouts = doc.querySelectorAll(".input-focused-value");
  if (!readouts.length) return;
  const active = preferredActive ?? doc.activeElement;
  const isPublicDraft = Boolean(
    active
    && (active.tagName === "INPUT" || active.tagName === "TEXTAREA")
    && active.classList?.contains?.("input-public-draft")
    && !active.classList?.contains?.("masked-input")
  );
  const draftValue = isPublicDraft
    ? (active.__eweFormattedInput ? (active.__eweRawValue ?? "") : (active.value ?? ""))
    : null;
  for (const readout of readouts) {
    if (readout.dataset && readout.dataset.eweFallbackText === undefined) {
      readout.dataset.eweFallbackText = readout.textContent ?? "";
    }
    const nextText = isPublicDraft
      ? draftValue
      : (readout.dataset?.eweFallbackText ?? readout.textContent ?? "");
    if (readout.textContent !== nextText) readout.textContent = nextText;
  }
}

function inputContextTriggerId(node) {
  for (const cls of nodeClassWords(node)) {
    if (cls.startsWith("input-context-trigger-")) {
      const id = cls.slice("input-context-trigger-".length);
      if (id) return id;
    }
  }
  return null;
}

function installInputWiring(doc) {
  if (!doc?.addEventListener || doc.__eweInputWiring) return;
  doc.__eweInputWiring = true;

  const isEditable = el => Boolean(el && (el.tagName === "INPUT" || el.tagName === "TEXTAREA"));
  const rememberCaret = el => {
    if (!isEditable(el)) return;
    if (typeof el.selectionStart === "number") el.__eweLastCaret = el.selectionStart;
    if (el.__eweLastDisplay === undefined) el.__eweLastDisplay = el.value ?? "";
    if (el.__eweRawValue === undefined) {
      const format = parseInputFormat(el);
      el.__eweRawValue = format ? unformatInputValue(format, el.value, el.value.length).raw : (el.value ?? "");
    }
  };

  for (const evt of ["focusin", "keydown", "pointerup", "select"]) {
    doc.addEventListener(evt, event => rememberCaret(event.target), true);
  }

  doc.addEventListener("input", event => {
    const el = event.target;
    if (!isEditable(el)) return;
    const format = parseInputFormat(el);
    if (format) {
      const prevRaw = el.__eweRawValue ?? "";
      const prevDisplay = el.__eweLastDisplay ?? "";
      const prevCaret = typeof el.__eweLastCaret === "number" ? el.__eweLastCaret : prevDisplay.length;
      const caret = typeof el.selectionStart === "number" ? el.selectionStart : el.value.length;
      const { raw, rawCaret } = unformatInputValue(format, el.value, caret);
      const formatted = formatInputValue(format, raw);
      if (formatted === null || (format.kind === "phone" && raw === prevRaw && el.value !== prevDisplay)) {
        el.value = prevDisplay;
        const restored = Math.min(prevCaret, prevDisplay.length);
        try { el.setSelectionRange?.(restored, restored); } catch { /* ignore */ }
        el.__eweLastCaret = restored;
        event.stopImmediatePropagation?.();
        event.stopPropagation?.();
        return;
      }
      el.__eweFormattedInput = true;
      el.__eweRawValue = raw;
      el.__eweLastDisplay = formatted;
      if (el.value !== formatted) {
        el.value = formatted;
        const nextCaret = displayCaretFromRaw(format, formatted, rawCaret);
        try { el.setSelectionRange?.(nextCaret, nextCaret); } catch { /* ignore */ }
        el.__eweLastCaret = nextCaret;
      } else {
        el.__eweLastCaret = caret;
      }
    }
    if (el.classList?.contains?.("input-public-draft")) {
      syncFocusedValueReadouts(doc, el);
    }
  }, true);

  doc.addEventListener("keydown", event => {
    const el = event.target;
    if (!isEditable(el)) return;
    if (
      event.key === "Escape"
      && !event.altKey && !event.ctrlKey && !event.metaKey && !event.shiftKey
      && el.classList?.contains?.("input-clear-on-escape")
      && !el.disabled && !el.readOnly && el.value !== ""
    ) {
      event.preventDefault();
      event.stopPropagation();
      el.value = "";
      el.__eweRawValue = "";
      el.__eweLastDisplay = "";
      el.__eweLastCaret = 0;
      const EventType = el.ownerDocument?.defaultView?.Event ?? globalThis.Event;
      el.dispatchEvent?.(EventType ? new EventType("input", { bubbles: true }) : { type: "input", bubbles: true });
      syncFocusedValueReadouts(doc);
      return;
    }
    if (event.key === "F10" && event.shiftKey && !event.altKey && !event.ctrlKey && !event.metaKey) {
      const triggerId = inputContextTriggerId(el);
      const trigger = triggerId ? doc.getElementById?.(triggerId) : null;
      if (trigger && !trigger.disabled) {
        event.preventDefault();
        trigger.click();
      }
    }
  });

  doc.addEventListener("contextmenu", event => {
    const el = isEditable(event.target) ? event.target : event.target?.closest?.("input, textarea");
    if (!el || el.disabled) return;
    const triggerId = inputContextTriggerId(el);
    const trigger = triggerId ? doc.getElementById?.(triggerId) : null;
    if (!trigger || trigger.disabled) return;
    event.preventDefault();
    el.focus?.({ preventScroll: true });
    trigger.click();
  });

  doc.addEventListener("focusin", event => syncFocusedValueReadouts(doc, event.target));
  doc.addEventListener("focusout", () => queueMicrotask(() => syncFocusedValueReadouts(doc)));
}

function installTreeWiring(doc) {
  if (!doc?.addEventListener || doc.__eweTreeWiring) return;
  doc.__eweTreeWiring = true;

  const resolveTreeRow = target => {
    if (!target || typeof target.closest !== "function") return null;
    const direct = target.closest?.(".tree-file-row, .tree-item");
    if (direct) return direct;
    const holder = target.closest?.(".button-with-content");
    return holder?.querySelector?.(":scope > .tree-file-row, :scope > .tree-item") ?? null;
  };

  const ownBranchForRow = row => {
    const holder = row.closest(".button-with-content") ?? row;
    const parent = holder.parentElement;
    if (parent?.classList?.contains("tree-branch") && parent.firstElementChild === holder) {
      return parent;
    }
    return null;
  };

  const directChildWithClass = (branch, className) =>
    branch ? Array.from(branch.children).find(el => el.classList?.contains(className)) ?? null : null;

  const visibleTreeRows = tree =>
    Array.from(tree.querySelectorAll(".tree-item")).filter(
      el => !el.hidden && !el.disabled && el.getAttribute("aria-disabled") !== "true",
    );

  const clickWithPrefixedValue = (row, prefix) => {
    if (!row.hasAttribute("primal:onclick")) return;
    const base = row.getAttribute("value") || row.value || row.id;
    if (!base) return;
    const previous = row.value;
    row.value = `${prefix}:${base}`;
    try {
      row.click();
    } finally {
      row.value = previous;
    }
  };

  doc.addEventListener("contextmenu", event => {
    const row = resolveTreeRow(event.target);
    if (!row || row.disabled || row.getAttribute("aria-disabled") === "true") return;
    const branch = ownBranchForRow(row);
    const contextBtn = directChildWithClass(branch, "tree-context");
    if (!contextBtn) return;
    event.preventDefault();
    contextBtn.click();
  });

  doc.addEventListener("keydown", event => {
    const row = resolveTreeRow(event.target);
    if (!row || row.disabled || row.getAttribute("aria-disabled") === "true") return;
    const tree = row.closest(".collection-tree");
    if (!tree) return;

    const key = event.key;
    if (key === "ArrowDown" || key === "ArrowUp") {
      const rows = visibleTreeRows(tree);
      const index = rows.indexOf(row);
      if (index < 0) return;
      const next = key === "ArrowDown" ? rows[index + 1] : rows[index - 1];
      if (next) {
        event.preventDefault();
        next.focus();
      }
      return;
    }

    const isRowExpanded = el =>
      el.getAttribute("aria-expanded") === "true" || el.getAttribute("expanded") === "true";

    if (key === "ArrowRight") {
      const branch = ownBranchForRow(row);
      if (!branch) return;
      if (isRowExpanded(row)) {
        const rows = visibleTreeRows(tree);
        const index = rows.indexOf(row);
        const child = index >= 0 ? rows[index + 1] : null;
        if (child && branch.contains(child)) {
          event.preventDefault();
          child.focus();
        }
      } else {
        const toggle = directChildWithClass(branch, "tree-toggle");
        if (toggle) {
          event.preventDefault();
          toggle.click();
        }
      }
      return;
    }

    if (key === "ArrowLeft") {
      const branch = ownBranchForRow(row);
      if (branch && isRowExpanded(row)) {
        const toggle = directChildWithClass(branch, "tree-toggle");
        if (toggle) {
          event.preventDefault();
          toggle.click();
        }
        return;
      }
      const start = branch ? branch.parentElement : row.parentElement;
      const ancestor = start?.closest?.(".tree-branch");
      const ancestorRow = ancestor ? resolveTreeRow(ancestor.firstElementChild) : null;
      if (ancestorRow && ancestorRow !== row) {
        event.preventDefault();
        ancestorRow.focus();
      }
      return;
    }

    if (key === " " && row.classList.contains("tree-file-row")) {
      event.preventDefault();
      clickWithPrefixedValue(row, "select");
      return;
    }

    if (
      key === "Enter" &&
      row.classList.contains("tree-file-row") &&
      row.getAttribute("aria-pressed") === "true"
    ) {
      event.preventDefault();
      clickWithPrefixedValue(row, "rename");
    }
  });
}

export class FrameApplicator {
  constructor(deps) {
    this.deps = deps;
    this.document = deps.document;
    installNamedFormWiring(this.document);
    installAnchoredPopoverWiring(this.document);
    installToggleButtonWiring(this.document);
    installInputWiring(this.document);
    installTreeWiring(this.document);
    this.registry = deps.registry;
    this.elementListeners = new WeakMap();
    this.bindings = [];
    this.layers = new Set();
    this.containerEvents = new WeakMap();
    this.maxFrameBytes = deps.maxFrameBytes ?? defaultFrameBytes;
    this.gapTimeoutMs = deps.gapTimeoutMs ?? 1000;
    this.maxPendingFrames = deps.maxPendingFrames ?? 128;
    this.timer = deps.timer ?? { set: setTimeout, clear: clearTimeout };
    this.schedule = deps.schedule ?? (run => {
      if (this.document.visibilityState === "hidden" || !globalThis.requestAnimationFrame) queueMicrotask(run);
      else globalThis.requestAnimationFrame(run);
    });
    this.stats = { frames: 0, rows: 0, reports: 0, copiedColumns: 0, zeroCopyColumns: 0 };
    this.defaultView = { registry: deps.registry, cursors: new Map(), gaps: new Map() };
    this.viewStates = new Map();
    this.loaders = new Map();
    this.queue = [];
    this.scheduled = false;
    this.cssInstalled = false;
    this.nodeIds = new WeakMap();
    this.origins = new WeakMap();
    this.views = new Map();
    this.sharedKinds = new WeakMap();
    this.drawingTargets = [];
    this.drawingJobs = new Map();
    this.pendingFocus = [];
    this.rangeSliders = new Set();
    this.modalOpenerStack = [];
  }
  bindDrawing(canvas, nodeId) {
    const graphics = this.deps.graphics;
    if (portableDrawings.has(canvas) || !graphics || !canvas.isConnected) return;
    const name = canvas.id || String(nodeId);
    const host = this.document.defaultView;
    let surface, removed = false, observer;
    const enqueue = work => {
      const previous = this.drawingJobs.get(name) ?? Promise.resolve();
      const job = previous.then(work).catch(error => this.report("Graphics", {node:nodeId, detail:error.message}));
      this.drawingJobs.set(name, job);
      job.then(() => { if (this.drawingJobs.get(name) === job) this.drawingJobs.delete(name); });
    };
    const resize = () => {
      if (removed) return;
      const rect = canvas.getBoundingClientRect();
      const scale = host.devicePixelRatio || 1;
      const width = Math.round(rect.width * scale), height = Math.round(rect.height * scale);
      if (canvas.width === width && canvas.height === height && surface) return;
      if (canvas.width !== width) canvas.width = width;
      if (canvas.height !== height) canvas.height = height;
      enqueue(async () => {
        if (removed) return;
        if (surface) await surface.resize(width, height);
        else surface = await graphics.attach(name, canvas);
      });
    };
    resize();
    if (host.ResizeObserver) {
      observer = new host.ResizeObserver(resize);
      observer.observe(canvas);
    }
    this.registerUnmount(canvas, () => {
      removed = true;
      observer?.disconnect();
      enqueue(async () => { if (surface) await surface.remove(); });
    });
  }
  viewOwner(mount) {
    for (let node = mount; node; node = node.parentNode) {
      if (this.viewStates.has(node)) return node;
    }
    return this.deps.viewMount ?? this;
  }
  viewState(mount) {
    return this.viewStates.get(this.viewOwner(mount)) ?? this.defaultView;
  }
  cursor(stream, mount) { return this.viewState(mount).cursors.get(stream); }
  setCursor(stream, sequence, mount) {
    const {gaps, cursors} = this.viewState(mount);
    const gap = gaps.get(stream);
    if (gap) this.timer.clear(gap.timer);
    gaps.delete(stream);
    cursors.set(stream, sequence);
  }
  registerUnmount(node, hook) { Patcher.registerUnmount(node, hook); }
  report(code, fields = {}) {
    this.stats.reports++;
    const report = { code, ...fields };
    if (this.deps.onReport) this.deps.onReport(report);
    else console.error("Frame operation failed", report);
  }
  receive(input, origin) {
    try {
      const bytes = asBytes(input);
      if (bytes.length > this.maxFrameBytes) { this.report("TooLarge"); return false; }
      if (!isFrame(bytes)) throw problem("BadFrame");
      const frame = wire.Frame.getRootAsFrame(new CheckedBuffer(bytes));
      if (frame.kindType() !== wire.FrameKind.FrameMessage) throw problem("BadFrame");
      const msg = frame.kind(new wire.FrameMessage());
      if (!msg) throw problem("BadFrame");
      const count = msg.messagesLength();
      if (count) {
        const bb = msg.bb;
        bb.check(bb.__vector(msg.bb_pos + bb.__offset(msg.bb_pos, 6)), count * 4);
      }
      const seq = frame.sequenceId();
      const stream = frame.streamId();
      if (origin) {
        this.origins.set(msg, origin);
        origin.observeStream?.(stream);
      }
      if (seq === 0n || msg.ack() !== 0n) this.enqueue(msg);
      else this.order(stream, seq, msg);
      return true;
    } catch (error) { this.report("BadFrame", { detail: error.message }); return false; }
  }
  order(stream, seq, msg) {
    const owner = this.viewOwner(this.origins.get(msg)?.viewMount);
    const {cursors, gaps} = this.viewState(owner);
    const cursor = cursors.get(stream);
    if (cursor !== undefined && seq <= cursor) return;
    let gap = gaps.get(stream);
    if (cursor !== undefined && seq > cursor + 1n) {
      if (!gap) {
        gap = { held: new Map(), timer: this.timer.set(() => {
          gaps.delete(stream);
          this.deps.onGap?.({ streamId: stream, ...(this.viewStates.has(owner) ? {view: owner} : {}), resumeFrom: cursors.get(stream) });
        }, this.gapTimeoutMs) };
        gaps.set(stream, gap);
      }
      if (!gap.held.has(seq) && gap.held.size >= this.maxPendingFrames) {
        this.timer.clear(gap.timer);
        gaps.delete(stream);
        this.deps.onGap?.({ streamId: stream, ...(this.viewStates.has(owner) ? {view: owner} : {}), resumeFrom: cursor });
      } else gap.held.set(seq, msg);
      return;
    }
    this.enqueue(msg);
    while (gap?.held.has(seq + 1n)) {
      seq++;
      this.enqueue(gap.held.get(seq));
      gap.held.delete(seq);
    }
    cursors.set(stream, seq);
    if (gap && !gap.held.size) { this.timer.clear(gap.timer); gaps.delete(stream); }
  }
  enqueue(msg) {
    this.queue.push(msg);
    if (!this.scheduled) {
      this.scheduled = true;
      this.schedule(() => this.flush());
    }
  }
  flush() {
    this.scheduled = false;
    for (const msg of this.queue.splice(0)) {
      const previousOrigin = this.origin;
      this.origin = this.origins.get(msg);
      if (this.origin?.active && !this.origin.active()) { this.origin = previousOrigin; continue; }
      const previousRegistry = this.registry;
      this.registry = this.viewState(this.origin?.viewMount).registry;
      const activeBeforeFlush = this.document.activeElement?.id || null;
      this.stats.frames++;
      for (let i = 0; i < msg.messagesLength(); i++) {
        try {
          const m = msg.messages(i);
          if (m.operation()) this.applyUnit(m.operation(), i);
          if (m.data()) this.applyData(m.data());
          if (m.control()) this.applyControl(m.control());
        } catch (e) { this.report(e.report?.code ?? "BadFrame", { unitIndex: i, ...(e.report ?? {}), detail: e.message }); }
      }
      for (const {node, id, index, name, args, shared, registry: nodeRegistry} of this.bindings.splice(0)) {
        if (nodeRegistry.get(id) !== node) continue;
        const registry = this.deps.behaviours ?? registryBehaviours;
        try {
          const applied = shared ? registry.applyBehaviour(node, name, args) : registry.applyWebBehaviour(node, name, args, nodeRegistry);
          if (!applied) this.report("UnknownBehaviour", {unitIndex:index,node:id,name:String(name)});
        } catch (error) { this.report("BadFrame",{unitIndex:index,node:id,detail:error.message}); }
      }
      let newlyOpenedDialog = null;
      const openDialogIds = new Set();
      for (const layer of this.layers) {
        if (!layer.isConnected) continue;
        const hidden = layer.closest("[hidden]") !== null;
        if (layer.tagName === "DIALOG") {
          if (hidden && layer.open) layer.close();
          else if (!hidden) {
            if (layer.id) openDialogIds.add(layer.id);
            if (!layer.open) {
              if (layer.id && !this.modalOpenerStack.some(entry => entry.dialogId === layer.id)) {
                const activeNode = activeBeforeFlush ? this.document.getElementById(activeBeforeFlush) : null;
                if (activeBeforeFlush && (!activeNode || !layer.contains(activeNode))) {
                  this.modalOpenerStack.push({ dialogId: layer.id, openerId: activeBeforeFlush });
                }
              }
              for (const skipped of layer.querySelectorAll(".skip-tab")) {
                if (!skipped.hasAttribute("tabindex")) skipped.setAttribute("tabindex", "-1");
              }
              for (const scroller of layer.querySelectorAll(".kit-scrollbar-scroll")) {
                if (!scroller.hasAttribute("tabindex")) scroller.setAttribute("tabindex", "0");
                if (!scroller.__eweScrollKeys) {
                  scroller.__eweScrollKeys = true;
                  scroller.addEventListener("keydown", event => {
                    if (event.key === "Home") {
                      event.preventDefault();
                      scroller.scrollTop = 0;
                    } else if (event.key === "End") {
                      event.preventDefault();
                      scroller.scrollTop = scroller.scrollHeight;
                    }
                  });
                }
              }
              for (const selectable of layer.querySelectorAll(".selectable-document [id]")) {
                if (!selectable.hasAttribute("tabindex")) selectable.setAttribute("tabindex", "0");
                if (!selectable.__eweSelectableWired) {
                  selectable.__eweSelectableWired = true;
                  selectable.addEventListener("mousedown", () => selectable.focus({ preventScroll: true }));
                  selectable.addEventListener("keydown", event => {
                    if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "a") {
                      event.preventDefault();
                      const range = this.document.createRange();
                      range.selectNodeContents(selectable);
                      const selection = this.document.defaultView?.getSelection?.();
                      if (selection) {
                        selection.removeAllRanges();
                        selection.addRange(range);
                      }
                    }
                  });
                }
              }
              layer.showModal();
              newlyOpenedDialog = layer;
            }
          }
        } else {
          const open = layer.matches(":popover-open");
          if (hidden && open) layer.hidePopover();
          else if (!hidden && !open) layer.showPopover();
        }
      }
      let restoreOpenerId = null;
      while (this.modalOpenerStack.length > 0) {
        const top = this.modalOpenerStack[this.modalOpenerStack.length - 1];
        if (openDialogIds.has(top.dialogId)) break;
        this.modalOpenerStack.pop();
        restoreOpenerId = top.openerId;
      }
      if (restoreOpenerId) {
        const opener = this.document.getElementById(restoreOpenerId);
        if (opener && !opener.disabled && !opener.closest("[hidden], [inert]")) {
          opener.focus({ preventScroll: true });
        }
      } else if (newlyOpenedDialog && newlyOpenedDialog.isConnected && newlyOpenedDialog.open) {
        const candidate = Array.from(
          newlyOpenedDialog.querySelectorAll(
            "input:not(:disabled), textarea:not(:disabled), select:not(:disabled), button:not(:disabled):not(.skip-tab), [tabindex='0']"
          )
        ).find(node =>
          node.closest("dialog") === newlyOpenedDialog && !node.closest("[hidden], [inert]")
        );
        if (candidate && this.document.activeElement !== candidate) {
          candidate.focus({ preventScroll: true });
        }
      }
      for (const [canvas, nodeId] of this.drawingTargets.splice(0)) this.bindDrawing(canvas, nodeId);
      for (const group of this.rangeSliders) {
        if (!group.isConnected) continue;
        const inputs = Array.from(group.children).filter(child => child.tagName === "INPUT" && child.type === "range");
        if (inputs.length !== 2) continue;
        const [lower, upper] = inputs;
        const groupMin = Number(group.getAttribute("min") ?? 0);
        const groupMax = Number(group.getAttribute("max") ?? 100);
        const span = Math.max(1, groupMax - groupMin);
        const lowVal = Number(lower.value);
        const highVal = Number(upper.value);
        const lowPct = Math.max(0, Math.min(100, ((lowVal - groupMin) / span) * 100));
        const highPct = Math.max(0, Math.min(100, ((highVal - groupMin) / span) * 100));
        group.style.setProperty("--ewe-range-low", lowPct + "%");
        group.style.setProperty("--ewe-range-high", highPct + "%");
        const lowMax = Number(lower.getAttribute("max") ?? groupMax);
        const upMin = Number(upper.getAttribute("min") ?? groupMin);
        lower.style.left = "0%";
        lower.style.width = Math.max(0, Math.min(100, ((lowMax - groupMin) / span) * 100)) + "%";
        upper.style.left = Math.max(0, Math.min(100, ((upMin - groupMin) / span) * 100)) + "%";
        upper.style.width = Math.max(0, Math.min(100, ((groupMax - upMin) / span) * 100)) + "%";
      }
      syncRadioGroups(this.document);
      syncTabStrips(this.document);
      syncTimeFields(this.document);
      syncToolbars(this.document);
      syncCarouselViewports(this.document);
      syncAnchoredPopovers(this.document);
      syncCodeEditorsAndDiffs(this.document);
      syncGridLayouts(this.document);
      syncFocusedValueReadouts(this.document);
      for (const target of this.pendingFocus.splice(0)) {
        if (!target.isConnected || target.closest("[hidden], [inert]")) continue;
        const focusable = target.matches("input, textarea, select, button, [tabindex]")
          ? target
          : target.querySelector("input, textarea, select, button, [tabindex]");
        if (focusable && !focusable.disabled && this.document.activeElement !== focusable) {
          focusable.focus({ preventScroll: true });
        }
      }
      this.registry = previousRegistry;
      this.origin = previousOrigin;
      this.deps.onApplied?.();
    }
  }
  node(id, staged = false) {
    const n = this.registry.get(id);
    if (n) return n;
    if (staged && this.registry.pending.has(id)) return this.registry.expectOrStaged(id);
    throw problem("UnknownNode", { node: id });
  }
  applyUnit(op, index) {
    const read = (key, enumType, handler) => {
      const id = op[key + "Type"]();
      if (!id) return false;
      const name = enumType[id];
      if (!wire[name]) throw problem("UnknownOp", { field: key });
      const reader = op[key](new wire[name]());
      if (!reader) throw problem("BadFrame");
      handler.call(this, name, reader, index);
      this.stats.rows++;
      return true;
    };
    const ui = read("ui", wire.UiOperation, this.applyUiReader);
    const web = read("web", wire.WebOperation, this.applyWebReader);
    if (op.columnar()) this.applyColumnar(op.columnar(), index);
    if (op.mobileType()) this.report("UnsupportedPlatformOp", { unitIndex: index, field: "mobile" });
    else if (!ui && !web && !op.columnar()) this.report("UnknownOp", { unitIndex: index });
  }
  applyUiReader(name, reader, index) {
    if (name === "ReplaceSubtree") {
      const root = this.node(reader.nodeId());
      for (const child of Array.from(root.childNodes)) { this.discard(child); root.removeChild(child); }
      this.applyNested(reader, index);
    } else if (name === "Place") this.place(reader, index);
    else this.applyUi(name, reader.unpack(), index);
  }
  applyNested(reader, index) {
    for (let i = 0; i < reader.operationsLength(); i++) this.applyUnit(reader.operations(i), index);
  }
  // A named field keeps its element, text, focus, and selection when a swap has the same input name.
  preserveNamedInput(target, replacement) {
    const editable = node => node?.tagName === "INPUT" || node?.tagName === "TEXTAREA";
    if (!editable(target) || target.tagName !== replacement?.tagName) return false;
    const name = target.getAttribute("id");
    if (!name || name !== replacement.getAttribute("id")) return false;
    for (const attribute of Array.from(replacement.attributes ?? [])) {
      if (attribute.name !== "value" && attribute.name !== "primal-id") target.setAttribute(attribute.name, attribute.value);
    }
    if (target !== this.document.activeElement) {
      if (replacement.__eweFormattedInput !== undefined) {
        target.__eweFormattedInput = replacement.__eweFormattedInput;
        target.__eweRawValue = replacement.__eweRawValue;
        target.__eweLastDisplay = replacement.__eweLastDisplay;
      }
      if (replacement.value !== target.value) target.value = replacement.value;
    }
    target.className = replacement.className;
    if (target === this.document.activeElement) {
      target.__eweFormattedInput = Boolean(parseInputFormat(target));
    }
    for (const [prop, field] of [["disabled", "disabled"], ["hidden", "hidden"], ["checked", "checked"], ["readOnly", "readOnly"]]) {
      if (prop in target && replacement[field] !== target[field]) target[prop] = replacement[field];
    }
    const nextWrapper = labeledInputWrappers.get(replacement);
    if (nextWrapper) {
      syncLabeledInput(this.document, target, nextWrapper.span.textContent, nextWrapper.labelClass);
    }
    this.discard(replacement);
    return true;
  }
  discard(node) {
    disposeHoverCard(this.document, node);
    this.rangeSliders.delete(node);
    labeledInputWrappers.delete(node);
    portableDrawings.get(node)?.disconnect();
    portableDrawings.delete(node);
    viewportBindings.get(node)?.();
    if (this.layers.delete(node)) {
      if (node.tagName === "DIALOG" && node.open) node.close();
      else if (node.hasAttribute("popover") && node.matches(":popover-open")) node.hidePopover();
    }
    this.containerEvents.get(node)?.abort();
    this.containerEvents.delete(node);
    for (const child of Array.from(node.childNodes ?? [])) this.discard(child);
    Patcher.releaseScope(node);
    registryBehaviours.disposeBehaviours(node);
    this.deps.onUnmount?.(node);
    (this.deps.dispatcher ?? this.deps.runtime?.dispatcher)?.off?.(node);
    const id = this.nodeIds.get(node) ?? node.getAttribute?.("primal-id");
    if (id != null && this.registry.get(Number(id)) === node) {
      this.registry.unregister(Number(id));
    }
    for (const [name, handler] of this.elementListeners.get(node) ?? []) {
      node.removeEventListener(name, handler);
    }
    this.elementListeners.delete(node);
    this.nodeIds.delete(node);
  }
  selectorQuery(selector) {
    const text = selector.text;
    const escape = this.document.defaultView?.CSS?.escape ?? globalThis.CSS?.escape;
    if (selector.kind === wire.SelectorKind.Id) return "#" + escape(text);
    if (selector.kind === wire.SelectorKind.Class) return "." + escape(text);
    if (selector.kind === wire.SelectorKind.Query) return text;
    throw problem("UnknownOp");
  }
  resolve(selector) {
    if (!selector) return null;
    if (selector.kind === wire.SelectorKind.NodeId) return this.registry.get(selector.nodeId);
    if (selector.kind === wire.SelectorKind.Id) return this.document.getElementById(selector.text);
    return this.document.querySelector(this.selectorQuery(selector));
  }
  registerView(name, root) {
    if (!/^[A-Za-z_][A-Za-z0-9_-]*$/.test(name) || !root || this.views.has(name) || [...this.views.values()].includes(root))
      throw problem("DuplicateView", {detail: name});
    const primary = root === this.deps.viewMount || (!this.deps.viewMount && this.views.size === 0);
    const state = primary ? this.defaultView : {registry: new NodeRegistry(), cursors: new Map(), gaps: new Map()};
    this.viewStates.set(root, state);
    this.views.set(name, root);
    return () => {
      if (this.views.get(name) !== root) return;
      const previous = this.registry;
      this.registry = state.registry;
      try {
        for (const child of Array.from(root.childNodes)) { this.discard(child); child.remove(); }
      } finally {
        this.registry = previous;
        for (const gap of state.gaps.values()) this.timer.clear(gap.timer);
        state.gaps.clear();
        state.cursors.clear();
        this.loaders.get(root)?.close();
        this.loaders.delete(root);
        this.views.delete(name);
        this.viewStates.delete(root);
      }
    };
  }
  registerLoader(root, load, options = {}) {
    if (this.loaders.get(root)?.active) throw new Error("View already has a loader");
    const recovery = new ViewRecovery(load, (bytes, expired) => {
      if (!isFrame(bytes) || bytes.byteLength > this.maxFrameBytes) throw new Error("Invalid view snapshot");
      const frame = wire.Frame.getRootAsFrame(new CheckedBuffer(asBytes(bytes)));
      const body = frame.kindType() === wire.FrameKind.FrameMessage && frame.kind(new wire.FrameMessage());
      if (!body || !body.messagesLength()) throw new Error("Expected a full view");
      for (let index = 1; index < body.messagesLength(); index++) {
        const message = body.messages(index);
        if (!message.data() || message.operation() || message.control()) throw new Error("Expected snapshot data");
      }
      const operation = body.messages(0).operation();
      const place = operation?.uiType() === wire.UiOperation.Place && operation.ui(new wire.Place());
      if (!place || place.kind() !== wire.PlacementKind.FullView) throw new Error("Expected a full view");
      const doc = this.deps.snapshotDocument?.() ?? this.document.implementation.createHTMLDocument("");
      const detached = doc.createElement("main");
      doc.body.appendChild(detached);
      const issues = [];
      const probe = new FrameApplicator({document:doc, registry:new NodeRegistry().seedDocument(doc),
        viewMount:detached, schedule:run => run(), maxFrameBytes:this.maxFrameBytes, onReport:error => issues.push(error)});
      if (!probe.receive(bytes) || issues.length) throw new Error("Invalid snapshot content");
      const cursors = new Map();
      for (let i = 0; i < place.operationsLength(); i++) {
        const op = place.operations(i);
        if (op.uiType() !== wire.UiOperation.LiveMount) continue;
        const mount = op.ui(new wire.LiveMount());
        if (mount.kind() !== wire.LiveKind.Stream || mount.transport() === wire.LiveTransport.Local ||
            (mount.transport() === wire.LiveTransport.Sse && mount.sharing() === wire.ConnectionSharing.Shared)) continue;
        if (cursors.has(mount.channelId()) && cursors.get(mount.channelId()) !== mount.resumeFrom()) throw new Error("Conflicting stream cursors");
        cursors.set(mount.channelId(), mount.resumeFrom());
      }
      for (const stream of expired) if (!cursors.has(stream)) throw new Error("Snapshot is missing the expired stream");
      const state = this.viewState(root);
      for (const gap of state.gaps.values()) this.timer.clear(gap.timer);
      state.gaps.clear();
      state.cursors.clear();
      for (const [stream, cursor] of cursors) this.setCursor(stream,cursor,root);
      if (!this.receive(bytes, {viewMount:root})) throw new Error("Invalid view snapshot");
      this.flush();
    }, options);
    this.loaders.set(root,recovery);
    return recovery;
  }
  registerElement(name, tag, node) {
    const valid = /^[A-Za-z_][A-Za-z0-9_-]*$/;
    if (!valid.test(name) || !valid.test(tag) || tag.toLowerCase() === "view") throw problem("InvalidName");
    let root = node;
    while (root.parentNode && ![...this.views.values(),this.deps.viewMount].includes(root)) root = root.parentNode;
    const other = this.namedElements(root).get(name);
    if (other && other !== node) throw problem("DuplicateName", {detail:name});
    node.setAttribute("id",name);
    this.sharedKinds.set(node,tag);
  }
  receivingView(supplied = this.origin?.viewMount) {
    if (supplied) {
      for (let node = supplied; node; node = node.parentNode) {
        if (node === this.deps.viewMount || [...this.views.values()].includes(node)) return node;
      }
      return supplied;
    }
    const roots = new Set(this.views.values());
    if (this.deps.viewMount) roots.add(this.deps.viewMount);
    if (roots.size > 1) throw problem("AmbiguousView");
    return roots.values().next().value;
  }
  namedElements(root) {
    const names = new Map(), pending = [root];
    const otherViews = new Set(this.views.values());
    while (pending.length) {
      const node = pending.pop();
      if (!node || (node !== root && otherViews.has(node))) continue;
      const name = node.getAttribute?.("id");
      if (name) {
        if (names.has(name)) throw problem("DuplicateName", {detail:name});
        names.set(name,node);
      }
      for (const child of node.children ?? []) pending.push(child);
    }
    return names;
  }
  placementTarget(selector, parent, scope) {
    if (!selector) return null;
    const kinds = wire.SelectorKind;
    if (selector.kind === kinds.NodeId) {
      const node = this.registry.get(selector.nodeId);
      return node && (!parent || node.parentNode === parent) ? node : null;
    }
    if (selector.kind === kinds.View) return this.views.get(selector.text);
    if (selector.kind === kinds.Receiving) return this.receivingView();
    if (selector.kind === kinds.Id || selector.kind === kinds.TypedId) {
      const typed = selector.kind === kinds.TypedId;
      const parts = typed ? selector.text?.split("#") : [null,selector.text];
      if (parts?.length !== 2 || (typed && !/^[A-Za-z_][A-Za-z0-9_-]*$/.test(parts[0]))) throw problem("InvalidName");
      const [tag, name] = parts;
      if (!/^[A-Za-z_][A-Za-z0-9_-]*$/.test(name)) throw problem("InvalidName");
      const root = scope ?? this.receivingView() ?? this.document.body;
      const node = this.namedElements(root).get(name);
      if (!node || (parent && node.parentNode !== parent)) return null;
      if (typed) {
        const compact = text => text?.replace(/[-_]/g,"").toLowerCase();
        const expected = compact(tag) === "sheet" ? "bottomsheet" : compact(tag);
        if (compact(this.sharedKinds.get(node) ?? node.localName) !== expected)
          throw problem("WrongTargetKind", {detail:selector.text});
      }
      return node;
    }
    const query = this.selectorQuery(selector);
    const matches = parent ? Array.from(parent.children).filter(node => node.matches(query)) :
      this.document.querySelectorAll(query);
    return matches.length === 1 ? matches[0] : null;
  }
  validatePlacementNames(reader, scope, outgoing) {
    const names = this.namedElements(scope);
    for (const [name,node] of names) if (outgoing?.some(root => root === node || root.contains?.(node))) names.delete(name);
    const check = name => {
      if (!name || !/^[A-Za-z_][A-Za-z0-9_-]*$/.test(name)) throw problem("InvalidName");
      if (names.has(name)) throw problem("DuplicateName", {detail:name});
      names.set(name,true);
    };
    for (let i = 0; i < reader.operationsLength(); i++) {
      const unit = reader.operations(i);
      if (unit.uiType() === wire.UiOperation.SetProp) {
        const prop = unit.ui(new wire.SetProp());
        if (prop.prop() === wire.PropId.ID) check(prop.value(new wire.TextValue())?.v());
      }
      const batch = unit.columnar();
      if (!batch) continue;
      const bytes = batch.blobBytesArray() ?? new Uint8Array();
      for (let row = 0; row < batch.opCodesLength(); row++) {
        if (batch.opCodes(row) !== wire.UiOperation.SetProp || (batch.argA(row) & 0xffff) !== wire.PropId.ID) continue;
        const start = batch.blobAOff(row), end = batch.blobAOff(row + 1);
        if (start > end || end > bytes.length) throw problem("BadFrame");
        check(utf8.decode(bytes.subarray(start,end)));
      }
    }
  }
  place(reader, index) {
    const target = reader.target();
    const root = target?.kind() === wire.SelectorKind.View ? this.views.get(target.text()) : this.origin?.viewMount;
    const previous = this.registry;
    this.registry = this.viewState(root).registry;
    try { this.applyPlacement(reader, index); }
    finally { this.registry = previous; }
  }
  preserveInteractiveControls(mountTarget, mountReplacement) {
    if (!mountTarget?.querySelectorAll || !mountReplacement?.querySelectorAll) return null;
    const dispatcher = this.deps.dispatcher ?? this.deps.runtime?.dispatcher;
    const replacementById = new Map();
    if (mountReplacement.getAttribute?.("id")) {
      replacementById.set(mountReplacement.getAttribute("id"), mountReplacement);
    }
    for (const node of mountReplacement.querySelectorAll("[id]")) {
      const id = node.getAttribute?.("id");
      if (id) replacementById.set(id, node);
    }
    const selector = 'canvas.color-sheet-wheel[id], input[type="range"][id], [data-ewe-viewport][id]';
    const candidates = [];
    if (mountTarget.matches?.(selector)) {
      candidates.push(mountTarget);
    }
    candidates.push(...mountTarget.querySelectorAll(selector));
    const preservedEntries = [];
    for (const oldEl of candidates) {
      const id = oldEl.getAttribute?.("id");
      if (!id) continue;
      const isWheel = oldEl.tagName === "CANVAS" && oldEl.__eweWheelDragging === true;
      const isRange = oldEl.tagName === "INPUT" && oldEl.type === "range"
        && (oldEl === this.document.activeElement || oldEl.__eweRangeActive === true || oldEl.matches?.(":active"));
      const isViewport = oldEl.hasAttribute?.("data-ewe-viewport");
      if (!isWheel && !isRange && !isViewport) continue;
      const newEl = replacementById.get(id);
      if (!newEl || newEl.tagName !== oldEl.tagName) continue;
      if (isViewport && !parseViewportSettings(newEl)) continue;
      preservedEntries.push({
        oldEl,
        newEl,
        isWheel,
        isRange,
        isViewport,
        savedScrollTop: isViewport ? oldEl.scrollTop : 0,
        savedScrollLeft: isViewport ? oldEl.scrollLeft : 0,
        hadFocus: oldEl === this.document.activeElement,
      });
    }
    if (!preservedEntries.length) return null;

    // Build an in-place ancestor spine so preserved controls never disconnect from the document.
    const spineMap = new Map();
    const preservedInfo = new Map();
    let canPatchInPlace = true;
    for (const entry of preservedEntries) {
      preservedInfo.set(entry.oldEl, entry);
      let o = entry.oldEl;
      let n = entry.newEl;
      while (o && n) {
        if (o.tagName !== n.tagName) { canPatchInPlace = false; break; }
        if (spineMap.has(o) && spineMap.get(o) !== n) { canPatchInPlace = false; break; }
        spineMap.set(o, n);
        if (o === mountTarget && n === mountReplacement) break;
        if (o === mountTarget || n === mountReplacement) { canPatchInPlace = false; break; }
        o = o.parentNode;
        n = n.parentNode;
      }
      if (!o || !n || !canPatchInPlace) { canPatchInPlace = false; break; }
    }

    const syncPreservedNode = (oldNode, newNode, info) => {
      const oldId = Number(this.nodeIds.get(oldNode) ?? oldNode.getAttribute?.("primal-id"));
      const newId = Number(newNode.getAttribute?.("primal-id"));
      for (const attr of Array.from(oldNode.attributes ?? [])) {
        if (info?.isWheel && (attr.name === "data-wheel-x" || attr.name === "data-wheel-y")) continue;
        if (info?.isRange && attr.name === "value") continue;
        if (info?.isViewport && attr.name === "data-ewe-viewport") continue;
        if (!newNode.hasAttribute(attr.name)) {
          oldNode.removeAttribute(attr.name);
          if (attr.name.startsWith("primal:on")) {
            dispatcher?.off?.(oldNode, attr.name.slice("primal:on".length));
          }
        }
      }
      for (const attr of Array.from(newNode.attributes ?? [])) {
        if (info?.isWheel && (attr.name === "data-wheel-x" || attr.name === "data-wheel-y")) continue;
        if (info?.isRange && attr.name === "value") continue;
        if (oldNode.getAttribute(attr.name) !== attr.value) {
          oldNode.setAttribute(attr.name, attr.value);
        }
      }
      if (info?.isViewport) {
        const settings = parseViewportSettings(oldNode);
        if (settings) {
          syncViewportMetrics(oldNode, settings);
        }
        for (const child of Array.from(oldNode.childNodes)) {
          this.discard(child);
          child.remove();
        }
        while (newNode.firstChild) {
          oldNode.appendChild(newNode.firstChild);
        }
        if (settings) {
          const state = viewportState.get(oldNode);
          const jump = parseViewportJump(oldNode, settings);
          if (jump && jump.token !== state?.appliedJump) {
            oldNode.scrollTop = jump.targetTop;
            if (state) {
              state.appliedJump = jump.token;
              state.previous = settings.start + ":" + settings.end;
              state.initialized = true;
            }
          } else {
            const maxTop = Math.max(0, settings.total * settings.height - (oldNode.clientHeight || 0));
            const targetTop = Math.min(info.savedScrollTop, maxTop);
            if (Math.abs(oldNode.scrollTop - targetTop) > 0.5) {
              oldNode.scrollTop = targetTop;
            }
            if (oldNode.scrollLeft !== info.savedScrollLeft) {
              oldNode.scrollLeft = info.savedScrollLeft;
            }
            if (state) {
              state.initialized = true;
              if (!state.previous) state.previous = settings.start + ":" + settings.end;
            }
          }
        }
      }
      if (info?.isRange) {
        for (const prop of ["--ewe-hsla-h", "--ewe-hsla-s", "--ewe-hsla-l"]) {
          const val = newNode.style?.getPropertyValue?.(prop);
          if (val) oldNode.style?.setProperty?.(prop, val);
          else oldNode.style?.removeProperty?.(prop);
        }
        oldNode.disabled = newNode.disabled;
      }
      if (Number.isFinite(oldId) && this.registry.get(oldId) === oldNode) {
        this.registry.unregister(oldId);
      }
      if (Number.isFinite(newId)) {
        this.registry.register(newId, oldNode);
        this.nodeIds.set(oldNode, newId);
      }
      if (this.sharedKinds.has(newNode)) {
        this.sharedKinds.set(oldNode, this.sharedKinds.get(newNode));
      }
      if (utilityClasses.has(newNode)) {
        utilityClasses.set(oldNode, utilityClasses.get(newNode));
      }
      for (const binding of this.bindings) {
        if (binding.node === newNode) binding.node = oldNode;
      }
      for (let i = 0; i < this.pendingFocus.length; i++) {
        if (this.pendingFocus[i] === newNode) this.pendingFocus[i] = oldNode;
      }
      if (info) {
        this.drawingTargets = this.drawingTargets.filter(([target]) => target !== newNode);
      }
      dispatcher?.scanAndWire?.(oldNode);
    };

    const preservedFocus = preservedEntries.filter(e => e.hadFocus).map(e => e.oldEl);
    const restoreFocus = () => {
      if (!canPatchInPlace) {
        for (const entry of preservedEntries) {
          if (!entry.isViewport || !entry.oldEl.isConnected) continue;
          const settings = parseViewportSettings(entry.oldEl);
          const state = viewportState.get(entry.oldEl);
          const jump = settings ? parseViewportJump(entry.oldEl, settings) : null;
          if (jump && jump.token !== state?.appliedJump) {
            entry.oldEl.scrollTop = jump.targetTop;
            if (state) state.appliedJump = jump.token;
          } else {
            const maxTop = settings
              ? Math.max(0, settings.total * settings.height - (entry.oldEl.clientHeight || 0))
              : entry.savedScrollTop;
            entry.oldEl.scrollTop = Math.min(entry.savedScrollTop, maxTop);
            entry.oldEl.scrollLeft = entry.savedScrollLeft;
          }
        }
      }
      for (const el of preservedFocus) {
        if (el.isConnected && !el.disabled && this.document.activeElement !== el) {
          el.focus({ preventScroll: true });
        }
      }
    };

    if (canPatchInPlace) {
      const patchSpine = (oldNode, newNode) => {
        const info = preservedInfo.get(oldNode) ?? null;
        syncPreservedNode(oldNode, newNode, info);
        if (info) {
          this.discard(newNode);
          return;
        }
        const newToOld = new Map();
        for (const oc of Array.from(oldNode.childNodes)) {
          if (spineMap.has(oc)) newToOld.set(spineMap.get(oc), oc);
        }
        let oldCursor = oldNode.firstChild;
        for (const nc of Array.from(newNode.childNodes)) {
          if (newToOld.has(nc)) {
            const oc = newToOld.get(nc);
            while (oldCursor && oldCursor !== oc) {
              const next = oldCursor.nextSibling;
              if (!spineMap.has(oldCursor)) {
                this.discard(oldCursor);
                oldCursor.remove();
              }
              oldCursor = next;
            }
            oldCursor = oc.nextSibling;
            patchSpine(oc, nc);
          } else {
            while (oldCursor && !spineMap.has(oldCursor)) {
              const next = oldCursor.nextSibling;
              this.discard(oldCursor);
              oldCursor.remove();
              oldCursor = next;
            }
            oldNode.insertBefore(nc, oldCursor);
          }
        }
        while (oldCursor) {
          const next = oldCursor.nextSibling;
          if (!spineMap.has(oldCursor)) {
            this.discard(oldCursor);
            oldCursor.remove();
          }
          oldCursor = next;
        }
        this.discard(newNode);
      };
      patchSpine(mountTarget, mountReplacement);
      return { patchedInPlace: true, restoreFocus };
    }

    for (const entry of preservedEntries) {
      syncPreservedNode(entry.oldEl, entry.newEl, entry);
      entry.newEl.replaceWith(entry.oldEl);
      this.discard(entry.newEl);
    }
    return { patchedInPlace: false, restoreFocus };
  }
  applyPlacement(reader, index) {
    const kind = wire.PlacementKind[reader.kind()];
    if (kind === "FullView") {
      const mount = this.receivingView();
      if (!mount || mount.isConnected === false) throw problem("UnknownNode", { detail: "Missing receiving view mount" });
      this.validatePlacementNames(reader, mount, Array.from(mount.childNodes));
      for (const node of Array.from(mount.childNodes)) { this.discard(node); node.remove(); }
      this.applyNested(reader, index);
      mount.appendChild(mountedNode(this.node(reader.rootNode(), true)));
      return;
    }
    const selector = reader.target()?.unpack();
    const scope = selector?.kind === wire.SelectorKind.View ? this.views.get(selector.text) : this.receivingView() ?? this.document.body;
    const target = this.placementTarget(selector, null, scope);
    const missing = value => [wire.SelectorKind.Id, wire.SelectorKind.View, wire.SelectorKind.TypedId, wire.SelectorKind.Receiving].includes(value?.kind)
      ? "MissingTarget" : "UnknownNode";
    if (!target) throw problem(missing(selector), { detail: "Placement needs one target" });
    const childSelector = reader.child()?.unpack();
    const child = childSelector && this.placementTarget(childSelector, target, scope);
    if (childSelector && (!child || child.parentNode !== target)) throw problem(missing(childSelector), { detail: "Placement child missing" });
    this.validatePlacementNames(reader, scope, kind === "Swap" ? [target] : []);
    if (kind === "Remove") { const mountTarget = mountedNode(target); this.discard(mountTarget); mountTarget.remove(); return; }
    if (kind === "Swap") {
      this.applyNested(reader, index);
      const replacement = this.node(reader.rootNode(), true);
      // Keep the focused field, its text, and its selection across a named swap.
      if (this.preserveNamedInput(target, replacement)) return;
      const focused = this.document.activeElement;
      let nextFocus;
      if (focused?.tagName === "BUTTON" && focused.id && target.contains(focused) &&
          [wire.SelectorKind.Id, wire.SelectorKind.TypedId].includes(selector?.kind)) {
        nextFocus = replacement.id === focused.id ? replacement :
          Array.from(replacement.querySelectorAll("[id]")).find(node => node.id === focused.id);
      }
      const restoreInlineScroll = preserveInlineScroll(target, replacement);
      const mountTarget = mountedNode(target);
      const mountReplacement = mountedNode(replacement);
      const preserved = this.preserveInteractiveControls(mountTarget, mountReplacement);
      if (!preserved?.patchedInPlace) {
        this.discard(mountTarget);
        mountTarget.replaceWith(mountReplacement);
      }
      restoreInlineScroll?.();
      preserved?.restoreFocus?.();
      if (this.document.activeElement === this.document.body && nextFocus?.tagName === "BUTTON" &&
          nextFocus.getAttribute("role") === focused.getAttribute("role") &&
          !nextFocus.matches(":disabled") && !nextFocus.closest("[hidden], [inert]")) {
        nextFocus.focus({ preventScroll: true });
      }
      return;
    }
    this.applyNested(reader, index);
    const root = mountedNode(this.node(reader.rootNode(), true));
    switch (kind) {
      case "Append": target.appendChild(root); break;
      case "Swap": mountedNode(target).replaceWith(root); break;
      case "Before": target.insertBefore(root, mountedNode(child) ?? target.firstChild); break;
      case "After": target.insertBefore(root, mountedNode(child)?.nextSibling ?? null); break;
      default: throw problem("UnknownOp");
    }
  }
  applyUi(name, m, index) {
    const d = this.document;
    switch (name) {
      case "CreateNode": {
        if (!this.cssInstalled) {
          const style = d.createElement("style"); style.setAttribute("data-ewe-core", "");
          style.textContent = vocab.CORE_CSS; d.head.appendChild(style); this.cssInstalled = true;
        }
        const kind = vocab.WEB_KINDS[m.kind];
        if (!kind) this.report("UnknownKind", { unitIndex: index, node: m.nodeId });
        const el = d.createElement(kind?.tag ?? "div");
        this.sharedKinds.set(el, wire.NodeKind[m.kind]);
        el.className = kind?.cls ?? "ewe-unknown";
        if (m.kind === wire.NodeKind.DRAWING_SURFACE) this.drawingTargets.push([el, m.nodeId]);
        if (m.kind === wire.NodeKind.SLIDER && typeof el.addEventListener === "function") {
          const win = d.defaultView ?? globalThis;
          const clearRange = () => { el.__eweRangeActive = false; };
          el.addEventListener("pointerdown", () => {
            el.__eweRangeActive = true;
            win.addEventListener?.("pointerup", clearRange, { once: true });
            win.addEventListener?.("pointercancel", clearRange, { once: true });
          });
          el.addEventListener("pointerup", clearRange);
          el.addEventListener("pointercancel", clearRange);
        }
        if (m.kind === wire.NodeKind.RANGE_SLIDER) this.rangeSliders.add(el);
        for (const [attr, value] of kind?.attrs ?? []) el.setAttribute(attr, value);
        el.setAttribute("primal-id", String(m.nodeId));
        if (m.kind === wire.NodeKind.OVERLAY && el.showPopover) {
          el.setAttribute("popover", "manual");
          this.layers.add(el);
        }
        if ([wire.NodeKind.MODAL, wire.NodeKind.CONFIRMATION_DIALOG, wire.NodeKind.BOTTOM_SHEET].includes(m.kind)) {
          const Controller = d.defaultView?.AbortController ?? globalThis.AbortController;
          const controller = new Controller();
          this.containerEvents.set(el, controller);
          const options = { signal: controller.signal };
          if (m.kind !== wire.NodeKind.BOTTOM_SHEET) {
            this.layers.add(el);
            const triggerCancel = () => {
              const cancel = Array.from(el.querySelectorAll('.ewe-cancel-button'))
                .find(node => node.closest("dialog") === el && !node.disabled && !node.closest("[hidden]")
                  && node.hasAttribute("primal:onclick"));
              cancel?.click();
              return Boolean(cancel);
            };
            el.addEventListener("cancel", event => {
              event.preventDefault();
              triggerCancel();
            }, options);
            el.addEventListener("keydown", event => {
              if (event.key === "Tab" && el.open) {
                const selector = 'a[href], button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex]';
                const tabbable = Array.from(el.querySelectorAll(selector)).filter(node => {
                  if (node.tabIndex < 0 || node.closest("[hidden], [inert]")) return false;
                  if (node.closest("dialog") !== el) return false;
                  const r = node.getBoundingClientRect();
                  return r.width > 0 && r.height > 0;
                });
                if (tabbable.length > 0) {
                  const first = tabbable[0];
                  const last = tabbable[tabbable.length - 1];
                  const active = d.activeElement;
                  if (event.shiftKey && (active === first || !el.contains(active))) {
                    event.preventDefault();
                    last.focus({ preventScroll: true });
                  } else if (!event.shiftKey && (active === last || !el.contains(active))) {
                    event.preventDefault();
                    first.focus({ preventScroll: true });
                  }
                }
                return;
              }
              if (event.key !== "Escape") return;
              if (event.target?.closest?.("dialog") !== el) return;
              event.preventDefault();
              event.stopPropagation();
              triggerCancel();
            }, options);
            if (m.kind === wire.NodeKind.MODAL) {
              el.addEventListener("click", event => {
                if (
                  event.target !== el
                  || el.classList.contains("sheet-overlay-locked")
                  || el.classList.contains("alert-dialog")
                ) return;
                const rect = el.getBoundingClientRect();
                const syntheticZero = !event.isTrusted && event.clientX === 0 && event.clientY === 0;
                const outside = syntheticZero
                  || event.clientX < rect.left || event.clientX > rect.right
                  || event.clientY < rect.top || event.clientY > rect.bottom;
                if (!outside) return;
                if (!triggerCancel() && el.open) el.close();
              }, options);
            }
          } else {
            wireBottomSheet(el, options);
          }
        }
        if (m.sharing !== wire.ConnectionSharing.TransportDefault) {
          el.setAttribute("data-connection-shared", String(m.sharing === wire.ConnectionSharing.Shared));
        }
        if (m.keepAlive) el.setAttribute("data-connection-keep-alive", "true");
        this.origin?.onMount?.(m.nodeId, el);
        this.registry.register(m.nodeId, el);
        break;
      }
      case "SetText": {
        const node = this.node(m.nodeId);
        const kind = this.sharedKinds.get(node);
        if (kind === "CHECKBOX" || kind === "RADIO") {
          const text = m.text ?? "";
          if (kind === "CHECKBOX") {
            if (text) node.setAttribute("data-ewe-checkbox-text", text);
            else node.removeAttribute("data-ewe-checkbox-text");
          }
          syncLabeledInput(d, node, text, kind === "RADIO" ? "ewe-radio-label" : "ewe-checkbox-label");
          break;
        }
        if (kind === "TOGGLE") {
          const text = m.text ?? "";
          if (text) node.setAttribute("data-ewe-toggle-text", text);
          else node.removeAttribute("data-ewe-toggle-text");
          syncToggleLabel(d, node);
          break;
        }
        for (const child of Array.from(node.childNodes)) this.discard(child);
        node.textContent = m.text ?? ""; break;
      }
      case "SetProp": {
        const node = this.node(m.nodeId);
        applyProp(node, m.prop, m.valueType, m.value);
        if (m.prop === wire.PropId.A11Y_LABEL && this.sharedKinds.get(node) === "RADIO") {
          syncLabeledInput(d, node, m.value?.v ?? "", "ewe-radio-label");
        }
        if (this.sharedKinds.get(node) === "CHECKBOX" &&
            (m.prop === wire.PropId.A11Y_LABEL || m.prop === wire.PropId.UTILITY_CLASSES)) {
          syncCheckboxLabel(d, node);
        }
        if (this.sharedKinds.get(node) === "TOGGLE" &&
            (m.prop === wire.PropId.A11Y_LABEL || m.prop === wire.PropId.UTILITY_CLASSES || m.prop === wire.PropId.ID)) {
          syncToggleLabel(d, node);
        }
        if (m.prop === wire.PropId.UTILITY_CLASSES && node.classList.contains("focus-on-update")) {
          this.pendingFocus.push(node);
        }
        break;
      }
      case "AppendChild": {
        const parent = this.node(m.parentId);
        const container = labeledInputWrappers.get(parent)?.label ?? parent;
        container.appendChild(mountedNode(this.node(m.childId, true)));
        break;
      }
      case "InsertBefore": {
        const parent = this.node(m.parentId);
        const container = labeledInputWrappers.get(parent)?.label ?? parent;
        const before = mountedNode(this.node(m.beforeId));
        container.insertBefore(mountedNode(this.node(m.childId, true)), before);
        break;
      }
      case "Remove": {
        const node = this.node(m.nodeId);
        const mountTarget = mountedNode(node);
        this.discard(mountTarget);
        mountTarget.remove();
        this.registry.unregister(m.nodeId);
        break;
      }
      case "BindAction": case "UnbindAction": {
        const el = this.node(m.nodeId);
        const kind = this.sharedKinds.get(el);
        const liveEdit = m.event === wire.EventId.CHANGE
          && ["SEARCH_INPUT", "TEXT_INPUT", "TEXTAREA"].includes(kind);
        const events = m.event === wire.EventId.CHANGE && kind === "SLIDER"
          ? ["input", "change"]
          : [liveEdit ? "input" : vocab.WEB_EVENTS[m.event]];
        const dispatcher = this.deps.dispatcher ?? this.deps.runtime?.dispatcher;
        for (const event of events) {
          if (!event) throw problem("UnknownOp");
          if (m.event === wire.EventId.SCROLL_VIEWPORT) {
            viewportBindings.get(el)?.();
            if (name === "BindAction") bindViewport(el);
          }
          const attr = "primal:on" + event;
          if (name === "BindAction") { el.setAttribute(attr, m.action); dispatcher?.scanAndWire?.(el); }
          else { el.removeAttribute(attr); dispatcher?.off?.(el, event); }
        }
        break;
      }
      case "AttachState": this.node(m.rootNode).setAttribute("primal::state", base64urlEncode(m.state ?? [])); break;
      case "UiBehaviour":
        this.bindings.push({registry: this.registry, node:this.node(m.nodeId),id:m.nodeId,index,name:m.behaviour,args:m.args,shared:true});
        break;
      case "LiveMount": {
        const el = d.createElement(m.kind === wire.LiveKind.Stream ? "mount-stream" : "mount-data");
        const transport = ["local", "sse", "websocket", "fetch"][m.transport];
        for (const [key, value] of Object.entries({ api: m.endpoint, transport, protocol: "frame",
          "data-channel-id": m.channelId, "data-resume-from": m.resumeFrom, "primal-id": m.nodeId })) el.setAttribute(key, String(value));
        if (m.sharing !== wire.ConnectionSharing.TransportDefault) {
          el.setAttribute("data-connection-shared", String(m.sharing === wire.ConnectionSharing.Shared));
        }
        if (m.keepAlive) el.setAttribute("data-connection-keep-alive", "true");
        this.origin?.onMount?.(m.nodeId, el);
        this.registry.register(m.nodeId, el); break;
      }
      default: throw problem("UnknownOp", { field: "ui" });
    }
  }
  applyWebReader(name, reader, index) {
    const m = reader.unpack();
    const d = this.document;
    const id = m.nodeId;
    const resolveName = (id, custom, names) => {
      const value = id ? names[id - 1] : custom;
      if (!value) throw problem("BadFrame");
      return value;
    };
    const property = () => resolveName(m.nameId, m.customName, vocab.ATTR_NAMES);
    switch (name) {
      case "WebElement": {
        const el = d.createElement(resolveName(m.tagId, m.customTag, vocab.TAG_NAMES));
        if (m.className) el.className = m.className;
        this.origin?.onMount?.(id, el);
        this.nodeIds.set(el, id); this.registry.stage(id, el); break;
      }
      case "WebText": {
        const node = d.createTextNode(m.content ?? "");
        this.origin?.onMount?.(id, node);
        this.nodeIds.set(node, id); this.registry.stage(id, node); break;
      }
      case "WebRegisterNode": this.registry.applyRegister(id, d); break;
      case "WebUnregisterNode": this.registry.unregister(id); break;
      case "WebReplaceNode": {
        const old = this.node(m.oldId), next = this.node(m.newId, true);
        this.discard(old); old.replaceWith(next);
        this.registry.unregister(m.oldId); this.registry.register(m.newId, next); break;
      }
      case "WebDetachChild": this.node(m.parentId).removeChild(this.node(m.childId)); break;
      case "WebSetAttribute": case "WebRemoveAttribute": {
        const attr = resolveName(m.attrId, m.customAttr, vocab.ATTR_NAMES);
        if (attr.toLowerCase() === "primal::state") throw problem("BadFrame");
        if (name === "WebSetAttribute") this.node(id).setAttribute(attr, m.value ?? "");
        else this.node(id).removeAttribute(attr);
        break;
      }
      case "HtmlMorph": {
        const target = this.resolve(m.target);
        if (!target) throw problem("Morph");
        if (m.action === wire.MorphAction.ReplaceChildren && this.deps.morph && d.createRange) {
          const previous = Array.from(target.querySelectorAll("*"));
          this.deps.morph(target, d.createRange().createContextualFragment(m.content), d);
          const removed = new Set(previous.filter(n => !target.contains(n)));
          for (const n of removed) if (!removed.has(n.parentNode)) this.discard(n);
        } else {
          switch (m.action) {
            case wire.MorphAction.ReplaceChildren:
              for (const child of Array.from(target.childNodes ?? [])) this.discard(child);
              target.innerHTML = m.content;
              break;
            case wire.MorphAction.ReplaceElement:
              target.insertAdjacentHTML("afterend", m.content);
              this.discard(target);
              target.remove();
              break;
            case wire.MorphAction.InsertBefore: target.insertAdjacentHTML("beforebegin", m.content); break;
            case wire.MorphAction.InsertAfter: target.insertAdjacentHTML("afterend", m.content); break;
            case wire.MorphAction.AppendSibling:
              (target.parentNode ?? target.parent)?.insertAdjacentHTML("beforeend", m.content);
              break;
            default: throw problem("Morph");
          }
        }
        break;
      }
      case "ScriptNode": {
        const el = d.createElement("script");
        el.setAttribute("primal:script", ""); el.setAttribute("scoped", "");
        // The hydrator runs the body in the parent scope.
        el.type = "application/primal-script";
        el.textContent = m.body;
        const parent = this.node(m.parentId);
        parent.appendChild(el);
        this.deps.hydrate?.(parent, d); break;
      }
      case "WebBehaviour": {
        this.bindings.push({registry: this.registry, node:this.node(id),id,index,name:m.custom,args:m.args,shared:false});
        break;
      }
      case "WebProperty": {
        let value = m.value;
        try { value = JSON.parse(value); } catch { /* A plain string is a valid property. */ }
        this.node(id)[property()] = value;
        break;
      }
      case "WebStyle": this.node(id).style[property()] = m.value; break;
      case "WebAddClass": this.node(id).classList.add(m.className); break;
      case "WebRemoveClass": this.node(id).classList.remove(m.className); break;
      case "WebAddListener": case "WebRemoveListener": {
        const node = this.node(id), event = property();
        let listeners = this.elementListeners.get(node);
        if (!listeners) this.elementListeners.set(node, listeners = new Map());
        if (name === "WebAddListener" && !listeners.has(event)) {
          const deliver = this.origin?.onEvent ?? this.deps.onEvent;
          const handler = value => deliver?.(event, id, value, node);
          listeners.set(event, handler);
          node.addEventListener(event, handler);
        } else if (name === "WebRemoveListener" && listeners.has(event)) {
          node.removeEventListener(event, listeners.get(event));
          listeners.delete(event);
        }
        break;
      }
      default: throw problem("UnknownOp", {field:"web"});
    }
  }
  applyColumnar(batch, index) {
    const codes = batch.opCodesArray() ?? [];
    const cols = ["nodeIds", "argA", "argB", "blobAOff", "blobBOff"].map((name, i) =>
      vector(batch, name, 6 + 2*i, Uint32Array, this.stats));
    const [nodes, args, values, starts, second] = cols;
    const bytes = batch.blobBytesArray() ?? new Uint8Array();
    if (cols.some((v,i) => v.length !== codes.length + Number(i >= 3)) ||
        starts[0] !== 0 || starts.at(-1) !== bytes.length ||
        (second[0] !== 0 && second[0] !== bytes.length)) throw problem("BadFrame");
    const bits = new DataView(new ArrayBuffer(4));
    for (let i = 0; i < codes.length; i++) {
      try {
        if (starts[i] > starts[i+1] || starts[i+1] > bytes.length || second[i] !== second[i+1]) throw problem("BadFrame");
        const blob = bytes.subarray(starts[i], starts[i+1]);
        const name = wire.UiOperation[codes[i]];
        const nodeId = nodes[i], a = args[i], b = values[i];
        const m = { nodeId };
        switch (name) {
          case "CreateNode": m.kind = a; break;
          case "SetText": m.text = utf8.decode(blob); break;
          case "SetProp": {
            m.prop = a & 0xffff;
            const kind = vocab.PROP_KIND[m.prop];
            m.valueType = wire.PropValue[kind];
            bits.setUint32(0, b, true);
            switch (kind) {
              case "Text": m.value = {v: utf8.decode(blob)}; break;
              case "Length": m.value = {v: {value: bits.getFloat32(0, true), unit: a >>> 16}}; break;
              case "ColorToken": case "FontToken": m.value = {id: b}; break;
              case "Bool": m.value = {v: Boolean(b)}; break;
              case "Axis": case "Alignment": m.value = {v: b}; break;
              default: throw problem("BadFrame");
            }
            break;
          }
          case "InsertBefore": case "AppendChild": Object.assign(m, {parentId: nodeId, childId: a, beforeId: b}); break;
          case "Remove": break;
          case "BindAction": m.action = utf8.decode(blob); m.event = a; break;
          case "UnbindAction": m.event = a; break;
          case "AttachState": m.rootNode = nodeId; m.state = blob; break;
          default: throw problem("UnknownOp", {field: "columnar"});
        }
        this.applyUi(name, m, index); this.stats.rows++;
      } catch (e) { this.report(e.report?.code ?? "BadFrame", {unitIndex: index, ...(e.report ?? {}), row: i}); }
    }
  }
  applyData(data) {
    const table = data.table();
    let detail;
    if (table) {
      const columns = [];
      const types = { I32: [wire.I32s, Int32Array], I64: [wire.I64s, BigInt64Array],
        F64: [wire.F64s, Float64Array], Bool: [wire.Bools, Uint8Array], Utf8: [wire.Strings] };
      for (let i = 0; i < table.columnsLength(); i++) {
        const col = table.columns(i);
        const type = types[wire.ColumnData[col.dataType()]];
        if (!type) throw problem("BadFrame");
        const values = col.data(new type[0]());
        const items = type[1] ? vector(values, "values", 4, type[1]) :
          Array.from({length: values.valuesLength()}, (_, j) => values.values(j));
        columns.push({name: col.name(), data: items, validity: col.validityArray()});
      }
      detail = {kind: "table", table: {rows: table.rows(), columns}};
    } else {
      const blob = data.arrow() ?? data.msgpack();
      if (!blob) throw problem("BadFrame");
      detail = {kind: data.arrow() ? "arrow-ipc" : "messagepack", bytes: blob.bytesArray()};
    }
    const target = data.targetNode() ? this.node(data.targetNode()) : this.receivingView();
    dispatchEvent(target || this.document, "ewe:data", detail);
  }
  applyControl(control) {
    if (control.caps()) this.deps.onCaps?.(control.caps().unpack());
    for (const [field, code] of [["stateExpired", "StateExpired"], ["updateRequired", "UpdateRequired"]]) {
      if (control[field]()) this.deps.onError?.({ ...control[field]().unpack(), code });
    }
    if (control.error()) {
      const error = control.error().unpack();
      const detail = { ...error, code: wire.ErrorCode[error.code] };
      this.deps.onError?.(detail); dispatchEvent(this.document, "ewe:error", detail);
    }
  }
}

export function installFrameRuntime(wasmUi, options = {}) {
  const doc = options.document ?? globalThis.document;
  const runtime = wasmUi.Patcher.runtime;
  if (runtime.frames?.document === doc) return runtime.frames;
  if (runtime.document && runtime.document !== doc) runtime.dispatcher = null;
  runtime.frames = new FrameApplicator({document: doc, registry: wasmUi.Patcher.ensureRegistry(doc),
    morph: wasmUi.MorphDom.morph, hydrate: wasmUi.Hydrator.hydrate, runtime, onApplied: wasmUi.Patcher.markApplied,
    ...options });
  bindLiveMounts(runtime, runtime.frames);
  wasmUi.Hydrator.behaviourMarkers = registryBehaviours.hydrateMarkers;
  if (doc.body) registryBehaviours.hydrateMarkers(doc.body);
  syncCarouselViewports(doc);
  syncGridLayouts(doc);
  wasmUi.ProtocolHandler.frameHook = {isFrame, splitFrames, readFrames, readViewResponse, maxFrameBytes: runtime.frames.maxFrameBytes};
  return runtime.frames;
}

globalThis.EweFrames = {installFrameRuntime};
