// Interactive chart renderer, offscreen base-layer cache, hit-testing, keyboard
// guides, Replay entrance animations, and floating tooltips for Web parity.

const TAU = Math.PI * 2;
const REDUCE_MOTION_QUERY = "(prefers-reduced-motion: reduce)";
const DARK_SCHEME_QUERY = "(prefers-color-scheme: dark)";

// One shared document-level theme and color-scheme watcher replaces per-canvas observers.
const themeRegistries = new WeakMap();

export function subscribeThemeChanges(doc, callback) {
  if (!doc) return () => {};
  let registry = themeRegistries.get(doc);
  if (!registry) {
    const callbacks = new Set();
    const notify = () => {
      for (const fn of callbacks) {
        try { fn(); } catch (_) {}
      }
    };
    const host = doc.defaultView ?? globalThis;
    let observer = null;
    if (host.MutationObserver && doc.documentElement) {
      observer = new host.MutationObserver(notify);
      observer.observe(doc.documentElement, {
        attributes: true,
        attributeFilter: ["data-theme", "class"],
      });
      if (doc.body) {
        observer.observe(doc.body, {
          attributes: true,
          attributeFilter: ["class"],
          subtree: false,
        });
      }
    }
    let media = null;
    const onMedia = () => notify();
    if (host.matchMedia) {
      media = host.matchMedia(DARK_SCHEME_QUERY);
      media.addEventListener?.("change", onMedia);
    }
    registry = { callbacks, observer, media, onMedia };
    themeRegistries.set(doc, registry);
  }
  registry.callbacks.add(callback);
  return () => {
    registry.callbacks.delete(callback);
    if (registry.callbacks.size === 0) {
      registry.observer?.disconnect();
      registry.media?.removeEventListener?.("change", registry.onMedia);
      themeRegistries.delete(doc);
    }
  };
}

function isDarkMode(canvas) {
  const doc = canvas.ownerDocument;
  const host = doc?.defaultView ?? globalThis;
  const rootTheme = doc?.documentElement?.getAttribute("data-theme");
  const opposite = Boolean(doc?.querySelector?.(".gallery-opposite"));
  let dark = rootTheme === "dark"
    ? true
    : rootTheme === "light"
      ? false
      : Boolean(host.matchMedia?.(DARK_SCHEME_QUERY)?.matches);
  if (opposite) dark = !dark;
  return dark;
}

function prefersReducedMotion(canvas) {
  const host = canvas.ownerDocument?.defaultView ?? globalThis;
  return Boolean(host.matchMedia?.(REDUCE_MOTION_QUERY)?.matches);
}

// Parse a 32-bit RGBA integer into r, g, b, a (0..255).
function unpackRgba(u32) {
  const n = u32 >>> 0;
  return {
    r: (n >>> 24) & 255,
    g: (n >>> 16) & 255,
    b: (n >>> 8) & 255,
    a: n & 255,
  };
}

function packRgba(r, g, b, a) {
  return (
    ((Math.max(0, Math.min(255, Math.round(r))) << 24) >>> 0) |
    ((Math.max(0, Math.min(255, Math.round(g))) << 16) >>> 0) |
    ((Math.max(0, Math.min(255, Math.round(b))) << 8) >>> 0) |
    (Math.max(0, Math.min(255, Math.round(a))) >>> 0)
  ) >>> 0;
}

function rgbaCss(u32, opacityScale = 1) {
  const { r, g, b, a } = unpackRgba(u32);
  const alpha = Math.max(0, Math.min(1, (a / 255) * opacityScale));
  return `rgba(${r},${g},${b},${alpha.toFixed(4)})`;
}

function parseCssColor(raw) {
  if (!raw) return null;
  const s = raw.trim();
  if (!s) return null;
  if (s.startsWith("#")) {
    const hex = s.slice(1);
    if (hex.length === 6) {
      return ((parseInt(hex, 16) << 8) | 0xff) >>> 0;
    }
    if (hex.length === 8) {
      return parseInt(hex, 16) >>> 0;
    }
    if (hex.length === 3) {
      const r = parseInt(hex[0] + hex[0], 16);
      const g = parseInt(hex[1] + hex[1], 16);
      const b = parseInt(hex[2] + hex[2], 16);
      return packRgba(r, g, b, 255);
    }
  }
  const m = /^rgba?\(\s*([\d.]+)\s*[,\s]\s*([\d.]+)\s*[,\s]\s*([\d.]+)(?:\s*[,/]\s*([\d.]+%?))?\s*\)$/.exec(s);
  if (m) {
    let a = 255;
    if (m[4] !== undefined) {
      a = m[4].endsWith("%") ? (parseFloat(m[4]) / 100) * 255 : parseFloat(m[4]) * 255;
    }
    return packRgba(parseFloat(m[1]), parseFloat(m[2]), parseFloat(m[3]), a);
  }
  return null;
}

function rgbToHsla(u32) {
  const { r: r8, g: g8, b: b8, a: a8 } = unpackRgba(u32);
  const r = r8 / 255, g = g8 / 255, b = b8 / 255;
  const max = Math.max(r, g, b), min = Math.min(r, g, b);
  const l = (max + min) / 2;
  let h = 0, s = 0;
  if (max !== min) {
    const d = max - min;
    s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
    switch (max) {
      case r: h = ((g - b) / d + (g < b ? 6 : 0)) / 6; break;
      case g: h = ((b - r) / d + 2) / 6; break;
      case b: h = ((r - g) / d + 4) / 6; break;
    }
  }
  return { h, s, l, a: a8 / 255 };
}

function hslaToCss(c) {
  return `hsla(${(c.h * 360).toFixed(2)},${(c.s * 100).toFixed(2)}%,${(c.l * 100).toFixed(2)}%,${Math.max(0, Math.min(1, c.a)).toFixed(4)})`;
}

function mixHsla(a, b, t) {
  return {
    h: a.h + (b.h - a.h) * t,
    s: a.s + (b.s - a.s) * t,
    l: a.l + (b.l - a.l) * t,
    a: a.a + (b.a - a.a) * t,
  };
}

function readNum(style, prop) {
  const v = style?.getPropertyValue(prop)?.trim();
  if (!v) return null;
  const n = parseFloat(v);
  return Number.isFinite(n) ? n : null;
}

function readStr(style, prop) {
  return style?.getPropertyValue(prop)?.trim() || "";
}

function rgbaLuma(u32) {
  const { r, g, b } = unpackRgba(u32);
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function compositeOver(fgU32, bgU32) {
  const fg = unpackRgba(fgU32);
  const bg = unpackRgba(bgU32);
  const a = fg.a / 255;
  return packRgba(
    fg.r * a + bg.r * (1 - a),
    fg.g * a + bg.g * (1 - a),
    fg.b * a + bg.b * (1 - a),
    255,
  );
}

function readSurfaceBackground(canvas, dark) {
  const host = canvas.ownerDocument?.defaultView ?? globalThis;
  let el = canvas;
  for (let depth = 0; el && depth < 6; depth++, el = el.parentElement) {
    const bg = parseCssColor(host.getComputedStyle?.(el)?.backgroundColor);
    if (bg !== null && (bg & 255) >= 200) {
      return bg;
    }
  }
  return dark ? packRgba(36, 36, 41, 255) : packRgba(255, 255, 255, 255);
}

// Keep chart net lines and plot grid rules clearly legible on both Light and Dark cards.
function ensureGridContrast(colorU32, surfaceBg, dark, kind) {
  if (colorU32 === null || colorU32 === undefined) return colorU32;
  const bg = surfaceBg ?? (dark ? packRgba(36, 36, 41, 255) : packRgba(255, 255, 255, 255));
  const bgLuma = rgbaLuma(bg);
  const blendedLuma = rgbaLuma(compositeOver(colorU32, bg));
  const signedDelta = dark ? (blendedLuma - bgLuma) : (bgLuma - blendedLuma);
  if (kind === "radar") {
    if (signedDelta >= 38) return colorU32;
    return dark ? packRgba(244, 244, 247, 92) : packRgba(71, 85, 105, 92);
  }
  if (signedDelta >= 22) return colorU32;
  return dark ? packRgba(244, 244, 247, 46) : packRgba(71, 85, 105, 46);
}

function readChartStyle(canvas, dark) {
  const host = canvas.ownerDocument?.defaultView ?? globalThis;
  const style = host.getComputedStyle?.(canvas);
  const intervals = readNum(style, "--ewe-plot-grid-intervals");
  const gridColor = parseCssColor(readStr(style, "--ewe-plot-grid-color"));
  const gridAxisRaw = readNum(style, "--ewe-plot-grid-axis");
  return {
    surfaceBg: readSurfaceBackground(canvas, dark),
    tint: parseCssColor(readStr(style, "--ewe-drawing-color")),
    drawingGridColor: parseCssColor(readStr(style, "--ewe-drawing-grid-color")),
    gridIntervals: intervals && intervals > 0 ? Math.round(intervals) : 0,
    gridDashed: readStr(style, "--ewe-plot-grid-dashed") === "true",
    gridTop: Math.max(0, readNum(style, "--ewe-plot-grid-top") ?? 0),
    gridBottom: Math.max(0, readNum(style, "--ewe-plot-grid-bottom") ?? 0),
    gridVertical: readStr(style, "--ewe-plot-grid-direction") === "vertical",
    gridAxis: gridAxisRaw !== null ? Math.round(gridAxisRaw) : null,
    gridColor,
    gridAxisColor: parseCssColor(readStr(style, "--ewe-plot-grid-axis-color")) ?? gridColor,
    strokeWidth: readNum(style, "--ewe-plot-stroke-width"),
    dotRadius: readNum(style, "--ewe-plot-dot-radius"),
    insetLeft: Math.max(0, readNum(style, "--ewe-plot-inset-left") ?? 0),
    insetTop: Math.max(0, readNum(style, "--ewe-plot-inset-top") ?? 0),
    insetBottom: Math.max(0, readNum(style, "--ewe-plot-inset-bottom") ?? 0),
    barCorners: readStr(style, "--ewe-bar-corners"),
    barRadius: Math.max(0, readNum(style, "--ewe-bar-radius") ?? 0),
    barGradient: readStr(style, "--ewe-bar-gradient"),
    barEndColor: parseCssColor(readStr(style, "--ewe-bar-end-color")),
    ribbonAlpha: readNum(style, "--ewe-ribbon-alpha"),
    ribbonFadedAlpha: readNum(style, "--ewe-ribbon-faded-alpha"),
    stackBandLimit: readNum(style, "--ewe-stack-band-limit"),
    flowTextColor: parseCssColor(readStr(style, "--ewe-flow-text-color")),
    flowMutedColor: parseCssColor(readStr(style, "--ewe-flow-muted-color")),
    flowGrowthColor: parseCssColor(readStr(style, "--ewe-flow-growth-color")),
    flowDeclineColor: parseCssColor(readStr(style, "--ewe-flow-decline-color")),
  };
}

const CHART_CLASS_HINTS = [
  "chart-", "plot-", "bar-grid", "revenue-bars", "signup-bars",
  "shade-across", "shade-down", "shade-round", "shade-diagonal",
  "area-fade", "shared-x-guide", "column-guide", "row-guide",
  "spoke-guide", "flow-guide", "series-guide", "point-guides",
  "session-grid", "device-bands", "visitor-plot", "radar-plot",
  "draw-cycle-", "draw-bottom", "draw-top", "draw-left",
  "draw-right", "draw-sweep", "draw-radial", "draw-reveal",
];

export function isChartCanvas(canvas) {
  if (!canvas || canvas.tagName !== "CANVAS") return false;
  if (canvas.classList.contains("icon") || canvas.classList.contains("decorative-icon")) {
    return false;
  }
  for (const cls of canvas.classList) {
    for (const hint of CHART_CLASS_HINTS) {
      if (cls === hint || cls.startsWith(hint)) return true;
    }
  }
  if (findChartReadingsScope(canvas)) return true;
  return false;
}

function findChartReadingsScope(canvas) {
  let scope = canvas.parentElement;
  for (let depth = 0; scope && depth < 4; depth++, scope = scope.parentElement) {
    if (scope.querySelector?.(".chart-readings")) return scope;
    if (scope.classList?.contains("explorer-chart-case")) return scope;
  }
  return null;
}

function collectLabels(canvas) {
  const labels = new Map();
  const scope = findChartReadingsScope(canvas) ?? canvas.parentElement;
  if (!scope) return labels;
  const nodes = scope.querySelectorAll?.("[id]") ?? [];
  for (const el of nodes) {
    const id = el.getAttribute("id");
    if (!id || el === canvas) continue;
    if (el.children && el.children.length > 0) continue;
    const text = (el.textContent ?? "").trim();
    if (text) labels.set(id, text);
  }
  return labels;
}

function unblockOverlaySiblings(canvas) {
  const scope = canvas.closest?.(".round-plot, .solid-field, .round-label-plane, .radar-plot-232, .radar-plot-204, .acceptance-card, .explorer-chart-case")
    ?? canvas.parentElement;
  if (!scope) return;
  const overlays = scope.querySelectorAll?.(
    ".solid-overlay, .round-center, .round-slot, .radar-slot, .cash-overlay"
  ) ?? [];
  for (const overlay of overlays) {
    if (overlay !== canvas) overlay.style.pointerEvents = "none";
  }
}

function isGridMark(name) {
  return name.includes("-ring-") || name.includes("-axis-");
}

function polar(x, y) {
  return [Math.atan2(x - 0.5, 0.5 - y), Math.hypot(x - 0.5, y - 0.5)];
}

function remEuclid(a, b) {
  return ((a % b) + b) % b;
}

function readSector(commands, wire) {
  if (!commands.length || commands[0].verb !== wire.DrawingVerb.Move) return null;
  const [start, outer] = polar(commands[0].x, commands[0].y);
  let sweep = 0;
  let last = start;
  for (let i = 1; i < commands.length; i++) {
    const c = commands[i];
    if (c.verb === wire.DrawingVerb.Cubic) {
      const [angle] = polar(c.x, c.y);
      sweep += remEuclid(angle - last, TAU);
      last = angle;
    } else if (c.verb === wire.DrawingVerb.Line && sweep > 0) {
      const [, inner] = polar(c.x, c.y);
      return { start, sweep, inner, outer };
    } else {
      return null;
    }
  }
  return null;
}

function sectorMiddle(sector) {
  const angle = sector.start + sector.sweep / 2;
  const radius = (sector.inner + sector.outer) / 2;
  return [0.5 + radius * Math.sin(angle), 0.5 - radius * Math.cos(angle)];
}

function sectorIncludes(sector, bounds, px, py) {
  if (!bounds.w || !bounds.h) return false;
  const [angle, radius] = polar((px - bounds.x) / bounds.w, (py - bounds.y) / bounds.h);
  return radius >= sector.inner && radius <= sector.outer && remEuclid(angle - sector.start, TAU) <= sector.sweep;
}

function readFlowNode(mark, labels, wire) {
  const c = mark.commands;
  if (
    c.length !== 5 ||
    c[0].verb !== wire.DrawingVerb.Move ||
    c[1].verb !== wire.DrawingVerb.Line ||
    c[2].verb !== wire.DrawingVerb.Line ||
    c[3].verb !== wire.DrawingVerb.Line ||
    c[4].verb !== wire.DrawingVerb.Close
  ) return null;
  const amount = labels.get(mark.name + "-amount");
  const title = labels.get(mark.name);
  const reading = amount && title
    ? { title, amount, change: labels.get(mark.name + "-change") ?? null }
    : null;
  const start = [c[0].x, c[0].y];
  const end = [c[2].x, c[2].y];
  const side = start[0] <= 0.2001 ? "left" : end[0] >= 0.7999 ? "right" : "above";
  return { start, end, side, reading, painted: null };
}

function nodeTouches(node, x, y) {
  const eps = 1e-4;
  return Math.min(Math.abs(x - node.start[0]), Math.abs(x - node.end[0])) < eps &&
    y >= node.start[1] - eps && y <= node.end[1] + eps;
}

function isRibbonMark(mark, wire) {
  const c = mark.commands;
  return (
    c.length === 5 &&
    c[0].verb === wire.DrawingVerb.Move &&
    c[1].verb === wire.DrawingVerb.Cubic &&
    c[2].verb === wire.DrawingVerb.Line &&
    c[3].verb === wire.DrawingVerb.Cubic &&
    c[4].verb === wire.DrawingVerb.Close
  );
}

function readStackBand(mark, limit, wire) {
  if (!limit || limit <= 0) return null;
  const c = mark.commands;
  if (
    c.length !== 5 ||
    c[0].verb !== wire.DrawingVerb.Move ||
    c[1].verb !== wire.DrawingVerb.Line ||
    c[2].verb !== wire.DrawingVerb.Line ||
    c[3].verb !== wire.DrawingVerb.Line ||
    c[4].verb !== wire.DrawingVerb.Close
  ) return null;
  return {
    center: (c[0].x + c[1].x) / 2,
    span: Math.abs(c[1].x - c[0].x),
    limit,
  };
}

function isDotMark(mark, wire) {
  const c = mark.commands;
  return (
    mark.strokeWidth === 0 &&
    c.length === 13 &&
    c[0].verb === wire.DrawingVerb.Move &&
    c[3].verb === wire.DrawingVerb.Line &&
    c[6].verb === wire.DrawingVerb.Line &&
    c[9].verb === wire.DrawingVerb.Line &&
    c[12].verb === wire.DrawingVerb.Close
  );
}

function markBounds(commands, wire) {
  let left = 1, top = 1, right = 0, bottom = 0;
  for (const c of commands) {
    if (c.verb === wire.DrawingVerb.Close) continue;
    if (c.x < left) left = c.x;
    if (c.x > right) right = c.x;
    if (c.y < top) top = c.y;
    if (c.y > bottom) bottom = c.y;
  }
  return right >= left && bottom >= top ? { left, top, right, bottom } : null;
}

function markCenter(commands, wire, pointGuides) {
  if (pointGuides) {
    if (
      commands.length === 5 &&
      commands[0].verb === wire.DrawingVerb.Move &&
      commands[1].verb === wire.DrawingVerb.Line &&
      commands[4].verb === wire.DrawingVerb.Close
    ) {
      return [commands[1].x, commands[0].y];
    }
    if (
      commands.length === 13 &&
      commands[0].verb === wire.DrawingVerb.Move &&
      commands[3].verb === wire.DrawingVerb.Line &&
      commands[6].verb === wire.DrawingVerb.Line &&
      commands[9].verb === wire.DrawingVerb.Line &&
      commands[12].verb === wire.DrawingVerb.Close
    ) {
      return [(commands[9].x + commands[3].x) / 2, (commands[6].y + commands[0].y) / 2];
    }
  }
  const b = markBounds(commands, wire);
  return b ? [(b.left + b.right) / 2, (b.top + b.bottom) / 2] : null;
}

function computePlotBounds(canvas, width, height, fit, style, wire) {
  const il = Math.min(style.insetLeft, width);
  const it = Math.min(style.insetTop, height);
  const aw = Math.max(0, width - il);
  const ah = Math.max(0, height - it - style.insetBottom);
  if (fit === wire.DrawingFit.Stretch) {
    return { x: il, y: it, w: aw, h: ah };
  }
  let side = Math.min(aw, ah);
  // Keep round plots inside their parent .round-field so the ring never overlaps the footer heading.
  const field = canvas?.closest?.(".round-field");
  if (field && canvas) {
    const cr = canvas.getBoundingClientRect();
    const fr = field.getBoundingClientRect();
    const overflow = Math.max(0, cr.bottom - fr.bottom);
    if (overflow > 0) {
      side = Math.max(24, side - 2 * (overflow + 8));
    }
  }
  return {
    x: il + (aw - side) / 2,
    y: it + (ah - side) / 2,
    w: side,
    h: side,
  };
}

function buildGuides(canvas, drawing, style, wire) {
  const labels = collectLabels(canvas);
  const has = cls => canvas.classList.contains(cls);
  const radial = has("spoke-guide");
  const flow = has("flow-guide");
  const series = has("series-guide");
  const fade = has("area-fade");
  const pointGuides = fade || has("point-guides");
  const limit = style.stackBandLimit && style.stackBandLimit > 0 ? style.stackBandLimit : null;
  const category = !limit && (has("column-guide") || has("row-guide"));
  const sharedX = has("shared-x-guide");
  const colorValue = has("mark-color-value");
  const rows = has("row-guide");

  let candidates = [];
  for (const mark of drawing.marks) {
    const source = labels.get(mark.name);
    const tip = labels.get(mark.name + "-tooltip");
    if (!source && !tip) continue;
    const sector = tip && !radial ? readSector(mark.commands, wire) : null;
    const node = flow ? readFlowNode(mark, labels, wire) : null;
    const ribbon = flow && isRibbonMark(mark, wire) ? mark.commands : null;
    const location = sector
      ? sectorMiddle(sector)
      : markCenter(mark.commands, wire, pointGuides);
    if (!location) continue;
    candidates.push({
      name: mark.name,
      label: tip ?? source,
      location,
      bounds: markBounds(mark.commands, wire),
      sector,
      node,
      ribbon,
      band: readStackBand(mark, limit, wire),
      radialLimit: null,
      sessionPitch: null,
      category,
      rows,
      series,
      colorValue,
      ink: fade ? ((mark.color | 0xff) >>> 0) : (mark.color >>> 0),
      dots: [],
    });
  }

  if (sharedX && has("session-grid") && candidates.length >= 2) {
    const spacing = Math.abs(candidates[1].location[0] - candidates[0].location[0]);
    for (const c of candidates) c.sessionPitch = spacing;
  }

  const axis = flow
    ? "nodes"
    : sharedX && (series || fade)
      ? "samples"
      : sharedX || has("column-guide")
        ? "horizontal"
        : rows
          ? "vertical"
          : "both";

  if (radial) {
    let maxR = null;
    for (const mark of drawing.marks) {
      if (!mark.name.includes("-axis-")) continue;
      const c1 = mark.commands[1];
      if (c1 && c1.verb === wire.DrawingVerb.Line) {
        const r = Math.hypot(c1.x - 0.5, c1.y - 0.5);
        if (maxR === null || r > maxR) maxR = r;
      }
    }
    const groups = [];
    for (const datum of candidates) {
      const idx = datum.name.lastIndexOf("-");
      if (idx < 0) continue;
      const axisName = datum.name.slice(idx + 1);
      const dot = [datum.location, (datum.ink | 0xff) >>> 0];
      const existing = groups.find(g => g.name.endsWith("-" + axisName));
      if (existing) {
        existing.dots.push(dot);
      } else {
        datum.radialLimit = maxR;
        datum.dots.push(dot);
        groups.push(datum);
      }
    }
    candidates = groups;
  }

  let barPitch = 1;
  if (category && candidates.length >= 2) {
    const axisIdx = rows ? 1 : 0;
    let minStep = Infinity;
    for (let i = 1; i < candidates.length; i++) {
      const step = Math.abs(candidates[i - 1].location[axisIdx] - candidates[i].location[axisIdx]);
      if (step > 1e-5 && step < minStep) minStep = step;
    }
    if (Number.isFinite(minStep)) barPitch = minStep;
  }

  const hasHighlight = radial || axis === "samples";
  return {
    axis,
    candidates,
    sharedX,
    radial,
    flow,
    category,
    rows,
    barPitch,
    hasHighlight,
  };
}

function resolveSelectedDatum(guides, selectedName) {
  if (!guides || !selectedName) return null;
  const base = guides.candidates.find(d => d.name === selectedName);
  if (!base) return null;
  const selected = { ...base, dots: [...base.dots] };
  if (selected.band) {
    selected.dots = [];
    for (const d of guides.candidates) {
      if (Math.abs(d.location[0] - selected.location[0]) < 1e-4) {
        if (!selected.dots.length) selected.label = d.label;
        selected.dots.push([d.location, d.ink]);
      }
    }
  } else if (guides.sharedX) {
    selected.dots = [];
    const parts = [];
    for (const d of guides.candidates) {
      if (Math.abs(d.location[0] - selected.location[0]) < 1e-4) {
        const ink = d.series && (d.ink & 0xff) === 0 ? ((d.ink | 0xff) >>> 0) : d.ink;
        selected.dots.push([d.location, ink]);
        const sep = d.label.indexOf(" · ");
        if (sep !== -1) {
          const seriesName = d.label.slice(0, sep);
          const detail = d.label.slice(sep + 3);
          const colon = detail.lastIndexOf(": ");
          if (colon !== -1) {
            if (!parts.length) parts.push(detail.slice(0, colon));
            parts.push(`${seriesName} ${detail.slice(colon + 2)}`);
            continue;
          }
        }
        if (!d.series || !parts.includes(d.label)) parts.push(d.label);
      }
    }
    selected.label = parts.join("\n");
  }
  return selected;
}

function hitTest(guides, bounds, px, py) {
  const candidates = guides.candidates;
  if (!candidates.length) return null;
  if (px < bounds.x || px > bounds.x + bounds.w || py < bounds.y || py > bounds.y + bounds.h) {
    return null;
  }
  if (guides.axis === "nodes") {
    const nodeHit = candidates.find(d => {
      if (!d.node) return false;
      const r = d.node.painted ?? {
        x: bounds.x + d.node.start[0] * bounds.w,
        y: bounds.y + d.node.start[1] * bounds.h,
        w: (d.node.end[0] - d.node.start[0]) * bounds.w,
        h: (d.node.end[1] - d.node.start[1]) * bounds.h,
      };
      return px >= r.x - 8 && px <= r.x + r.w + 8 && py >= r.y - 4 && py <= r.y + r.h + 4;
    });
    if (nodeHit) return nodeHit;
    const nx = (px - bounds.x) / Math.max(1, bounds.w);
    const ny = (py - bounds.y) / Math.max(1, bounds.h);
    const ribbonHit = candidates.find(d => {
      if (!d.ribbon) return false;
      const c = d.ribbon;
      const x0 = Math.min(c[0].x, c[1].x);
      const x1 = Math.max(c[0].x, c[1].x);
      if (nx < x0 - 0.02 || nx > x1 + 0.02) return false;
      const t = Math.max(0, Math.min(1, (nx - c[0].x) / Math.max(1e-4, c[1].x - c[0].x)));
      const s = t * t * (3 - 2 * t);
      const yTop = c[0].y + (c[1].y - c[0].y) * s;
      const yBot = c[3].y + (c[2].y - c[3].y) * s;
      return ny >= Math.min(yTop, yBot) - 0.03 && ny <= Math.max(yTop, yBot) + 0.03;
    });
    if (ribbonHit) return ribbonHit;
    return null;
  }
  if (candidates[0].radialLimit !== null) {
    const cx = bounds.x + bounds.w / 2;
    const cy = bounds.y + bounds.h / 2;
    const dx = px - cx;
    const dy = py - cy;
    if (Math.hypot(dx, dy) > candidates[0].radialLimit * bounds.w + 10) return null;
    const angle = Math.atan2(dy, dx);
    let best = candidates[0], bestAlign = -Infinity;
    for (const d of candidates) {
      const align = Math.cos(Math.atan2(d.location[1] - 0.5, d.location[0] - 0.5) - angle);
      if (align > bestAlign) { bestAlign = align; best = d; }
    }
    return best;
  }
  if (candidates[0].sector) {
    return candidates.find(d => d.sector && sectorIncludes(d.sector, bounds, px, py)) ?? null;
  }
  if (guides.axis === "samples") {
    let best = candidates[0];
    for (let i = 1; i < candidates.length; i++) {
      const b = candidates[i];
      const ax = bounds.x + best.location[0] * bounds.w;
      const bx = bounds.x + b.location[0] * bounds.w;
      const mid = (ax + bx) / 2;
      if ((bx > ax && px >= mid) || (bx < ax && px < mid)) best = b;
    }
    return best;
  }
  let best = null, bestDist = Infinity;
  for (const d of candidates) {
    const tx = bounds.x + d.location[0] * bounds.w;
    const ty = bounds.y + d.location[1] * bounds.h;
    const dist = guides.axis === "horizontal"
      ? Math.abs(px - tx)
      : guides.axis === "vertical"
        ? Math.abs(py - ty)
        : (px - tx) ** 2 + (py - ty) ** 2;
    if (dist < bestDist) { bestDist = dist; best = d; }
  }
  return best;
}

// Replay entrance animation configuration.
function readEntrance(canvas, drawing, wire) {
  let cycle = null;
  let kind = null;
  for (const cls of canvas.classList) {
    if (cls.startsWith("draw-cycle-")) {
      const n = Number(cls.slice("draw-cycle-".length));
      if (Number.isFinite(n)) cycle = n;
    } else if (
      cls === "draw-bottom" || cls === "draw-top" || cls === "draw-left" ||
      cls === "draw-right" || cls === "draw-sweep" || cls === "draw-radial" ||
      cls === "draw-reveal"
    ) {
      kind = cls;
    }
  }
  if (cycle === null || !kind) return null;
  let origin = [0, 1];
  for (const m of drawing.marks) {
    if (m.commands[0]?.verb === wire.DrawingVerb.Move) {
      origin = [m.commands[0].x, m.commands[0].y];
      break;
    }
  }
  return { cycle, kind, origin };
}

function entranceProgress(elapsedMs, reduced) {
  if (reduced) return 1;
  const t = Math.max(0, Math.min(1, elapsedMs / 1000));
  return 1 - Math.pow(1 - t, 4);
}

function entranceMoves(entrance, markName) {
  if (entrance.kind === "draw-radial") return !isGridMark(markName);
  if (entrance.kind === "draw-sweep") return !markName.endsWith("-leader");
  return true;
}

function entranceTransform(entrance, progress, x, y) {
  if (progress >= 1) return [x, y];
  switch (entrance.kind) {
    case "draw-bottom": {
      const o = entrance.origin[1] > 0.95 ? 1 : entrance.origin[1];
      return [x, o + (y - o) * progress];
    }
    case "draw-top":
      return [x, y * progress];
    case "draw-left":
      return [entrance.origin[0] + (x - entrance.origin[0]) * progress, y];
    case "draw-right":
      return [1 + (x - 1) * progress, y];
    case "draw-radial":
      return [0.5 + (x - 0.5) * progress, 0.5 + (y - 0.5) * progress];
    case "draw-sweep": {
      const dx = x - 0.5, dy = y - 0.5;
      const angle = remEuclid(Math.atan2(dx, -dy), TAU);
      const limit = TAU * progress;
      if (angle <= limit) return [x, y];
      const radius = Math.hypot(dx, dy);
      return [0.5 + Math.sin(limit) * radius, 0.5 - Math.cos(limit) * radius];
    }
    default:
      return [x, y];
  }
}

// Compute Sankey flow caption layout so side labels fit without overlapping ribbons.
function computeFlowLayout(ctx, guides, bounds, style) {
  if (!guides?.flow || !style.flowTextColor) return null;
  const items = [];
  for (const datum of guides.candidates) {
    if (!datum.node?.reading) continue;
    const r = datum.node.reading;
    const lines = [{ kind: "amount", text: r.amount, color: style.flowTextColor }];
    if (r.change) {
      const growth = r.change.startsWith("▲");
      lines.push({
        kind: "change",
        text: r.change,
        color: growth ? (style.flowGrowthColor ?? style.flowTextColor) : (style.flowDeclineColor ?? style.flowTextColor),
      });
    }
    lines.push({ kind: "name", text: r.title, color: style.flowMutedColor ?? style.flowTextColor });
    items.push({ id: datum.name, node: datum.node, lines });
  }
  if (!items.length) return null;

  ctx.save();
  ctx.font = "10px system-ui, -apple-system, sans-serif";
  const width = Math.max(1, bounds.w);
  const cap = width * 0.22;
  let left = 0, right = 0;
  for (const item of items) {
    if (item.node.side === "above") continue;
    for (const line of item.lines) {
      const m = ctx.measureText(line.text).width + 6;
      if (item.node.side === "left") left = Math.min(cap, Math.max(left, m));
      else right = Math.min(cap, Math.max(right, m));
    }
  }
  ctx.restore();

  const nodeW = Math.min(0.6, 10 / width);
  const span = Math.max(0.05, 1 - left / width - right / width - nodeW);
  const edges = new Map();
  for (const item of items) {
    const x = left / width + ((item.node.start[0] - 0.2) / 0.56) * span;
    edges.set(item.node.start[0].toFixed(5), x);
    edges.set(item.node.end[0].toFixed(5), x + nodeW);
    item.node.painted = {
      x: bounds.x + x * bounds.w,
      y: bounds.y + item.node.start[1] * bounds.h,
      w: nodeW * bounds.w,
      h: (item.node.end[1] - item.node.start[1]) * bounds.h,
    };
  }
  return { items, edges };
}

function mapFlowX(layout, x) {
  return layout.edges.get(x.toFixed(5)) ?? x;
}

function paintFlowCaptions(ctx, flowLayout, bounds, opacity) {
  if (!flowLayout || opacity <= 0) return;
  ctx.save();
  ctx.textBaseline = "top";
  ctx.font = "10px system-ui, -apple-system, sans-serif";

  const intersects = (a, b) => a && b && a.l < b.r && a.r > b.l && a.t < b.b && a.b > b.t;

  // Arrange caption blocks first so middle labels tighten cleanly beside nearby figures.
  const blocks = [];
  for (const item of flowLayout.items) {
    const rect = item.node.painted;
    if (!rect) continue;
    const height = item.lines.length * 12;
    const cy = rect.y + rect.h / 2;
    const sideTop = Math.max(bounds.y, Math.min(bounds.y + bounds.h - height, cy - height / 2));
    let anchor, top, available, align;
    if (item.node.side === "left") {
      anchor = rect.x - 6;
      top = sideTop;
      available = Math.max(12, rect.x - bounds.x - 6);
      align = "right";
    } else if (item.node.side === "right") {
      anchor = rect.x + rect.w + 6;
      top = sideTop;
      available = Math.max(12, (bounds.x + bounds.w) - (rect.x + rect.w) - 6);
      align = "left";
    } else {
      anchor = rect.x + rect.w / 2;
      top = Math.max(bounds.y, rect.y - height - 2);
      available = Math.max(
        24,
        Math.min(anchor - bounds.x, (bounds.x + bounds.w) - anchor) * 2,
      );
      align = "center";
    }
    const lineLeft = w => align === "right" ? anchor - w : align === "left" ? anchor : anchor - w / 2;
    const figures = [];
    let nameBox = null;
    let y = top;
    for (const line of item.lines) {
      const w = Math.min(available, ctx.measureText(line.text).width);
      const box = { l: lineLeft(w), t: y, r: lineLeft(w) + w, b: y + 10, w };
      if (line.kind === "name") nameBox = box;
      else figures.push(box);
      y += 12;
    }
    const blk = { item, anchor, top, available, nameWidth: available, align, figures, nameBox };
    if (item.node.side === "above" && blk.nameBox) {
      while (true) {
        let minTop = Infinity;
        for (const placed of blocks) {
          for (const rectBox of placed.figures) {
            if (blk.figures.some(fig => intersects(fig, rectBox))) {
              minTop = Math.min(minTop, rectBox.t);
            }
          }
        }
        if (!Number.isFinite(minTop)) break;
        const shift = blk.nameBox.b + 2 - minTop;
        if (shift <= 0 || blk.top - shift < bounds.y) break;
        blk.top -= shift;
        blk.nameBox.t -= shift;
        blk.nameBox.b -= shift;
        for (const fig of blk.figures) {
          fig.t -= shift;
          fig.b -= shift;
        }
      }
    }
    blocks.push(blk);
  }

  for (let i = 0; i < blocks.length; i++) {
    const blk = blocks[i];
    if (blk.item.node.side !== "above" || !blk.nameBox) continue;
    let limit = blk.available;
    for (let j = 0; j < blocks.length; j++) {
      if (i === j) continue;
      const other = blocks[j];
      for (const fig of other.figures) {
        if (intersects(blk.nameBox, fig)) {
          const half = Math.max(blk.anchor - fig.r, fig.l - blk.anchor);
          limit = Math.min(limit, Math.max(20, half * 2 - 1));
        }
      }
      if (other.nameBox && intersects(blk.nameBox, other.nameBox)) {
        const dist = Math.abs(blk.anchor - (other.nameBox.l + other.nameBox.r) / 2);
        const reserved = Math.min(other.nameBox.w, dist);
        limit = Math.min(limit, Math.max(20, dist * 2 - reserved - 1));
      }
    }
    blk.nameWidth = limit;
  }

  for (const blk of blocks) {
    ctx.textAlign = blk.align;
    let y = blk.top;
    for (const line of blk.item.lines) {
      const maxWidth = line.kind === "name" ? blk.nameWidth : blk.available;
      let fontSize = 10;
      let text = line.text;
      ctx.font = `${fontSize}px system-ui, -apple-system, sans-serif`;
      if (line.kind === "name") {
        if (ctx.measureText(text).width > maxWidth) {
          while (text.length > 0 && ctx.measureText(text + "…").width > maxWidth) {
            text = text.slice(0, -1);
          }
          if (!text.length) {
            y += 12;
            continue;
          }
          text = text + "…";
        }
      } else {
        while (fontSize > 8 && ctx.measureText(text).width > maxWidth) {
          fontSize = Math.max(8, fontSize - 0.25);
          ctx.font = `${fontSize}px system-ui, -apple-system, sans-serif`;
        }
      }
      ctx.fillStyle = rgbaCss(line.color, opacity);
      ctx.fillText(text, blk.anchor, y);
      y += 12;
    }
  }
  ctx.restore();
}

function paintGrid(ctx, bounds, style, dark) {
  if (!style.gridIntervals || !style.gridColor) return;
  const extent = style.gridVertical ? bounds.w : bounds.h;
  const span = style.gridVertical ? bounds.h : bounds.w;
  const length = extent - style.gridTop - style.gridBottom;
  if (length <= 0 || span <= 0) return;

  const axisIdx = style.gridAxis !== null
    ? Math.max(0, Math.min(style.gridIntervals, style.gridAxis))
    : style.gridIntervals;

  ctx.save();
  ctx.lineWidth = 1;
  for (let i = 0; i <= style.gridIntervals; i++) {
    if (i === style.gridIntervals && axisIdx > 0 && axisIdx < style.gridIntervals) continue;
    const fraction = i / style.gridIntervals;
    const rawOffset = Math.min(Math.max(0, extent - 1), style.gridTop + length * fraction);
    const isAxis = i === axisIdx;
    const rawColor = isAxis ? style.gridAxisColor : style.gridColor;
    const color = ensureGridContrast(rawColor, style.surfaceBg, dark, "plot");
    ctx.strokeStyle = rgbaCss(color);
    ctx.setLineDash(style.gridDashed && !isAxis ? [4, 2] : []);
    ctx.beginPath();
    if (style.gridVertical) {
      const px = Math.floor(bounds.x + rawOffset) + 0.5;
      ctx.moveTo(px, bounds.y);
      ctx.lineTo(px, bounds.y + bounds.h);
    } else {
      const py = Math.floor(bounds.y + rawOffset) + 0.5;
      ctx.moveTo(bounds.x, py);
      ctx.lineTo(bounds.x + bounds.w, py);
    }
    ctx.stroke();
  }
  ctx.restore();
}

function roundRectPath(ctx, x, y, w, h, tl, tr, br, bl) {
  ctx.beginPath();
  ctx.moveTo(x + tl, y);
  ctx.lineTo(x + w - tr, y);
  if (tr > 0) ctx.quadraticCurveTo(x + w, y, x + w, y + tr);
  ctx.lineTo(x + w, y + h - br);
  if (br > 0) ctx.quadraticCurveTo(x + w, y + h, x + w - br, y + h);
  ctx.lineTo(x + bl, y + h);
  if (bl > 0) ctx.quadraticCurveTo(x, y + h, x, y + h - bl);
  ctx.lineTo(x, y + tl);
  if (tl > 0) ctx.quadraticCurveTo(x, y, x + tl, y);
  ctx.closePath();
}

function paintBarShading(ctx, mark, bounds, style, colorU32, entrance, progress, wire) {
  const transformPoint = (x, y) => {
    const [tx, ty] = entrance && entranceMoves(entrance, mark.name)
      ? entranceTransform(entrance, progress, x, y)
      : [x, y];
    return [bounds.x + tx * bounds.w, bounds.y + ty * bounds.h];
  };

  if (style.barCorners === "top" || style.barCorners === "all") {
    let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
    for (const c of mark.commands) {
      if (c.verb === wire.DrawingVerb.Close) continue;
      const [px, py] = transformPoint(c.x, c.y);
      if (px < minX) minX = px;
      if (py < minY) minY = py;
      if (px > maxX) maxX = px;
      if (py > maxY) maxY = py;
    }
    if (!Number.isFinite(minX)) return false;
    const bw = Math.max(0, maxX - minX);
    const bh = Math.max(0, maxY - minY);
    const top = Math.min(style.barRadius, bw / 2, bh / 2);
    const bottom = style.barCorners === "all" ? top : 0;
    roundRectPath(ctx, minX, minY, bw, bh, top, top, bottom, bottom);
    ctx.fillStyle = rgbaCss(colorU32);
    ctx.fill();
    return true;
  }

  if (style.barGradient === "across" || style.barGradient === "down" || style.barGradient === "diagonal") {
    const cmds = mark.commands;
    if (cmds.length !== 5 || cmds[0].verb !== wire.DrawingVerb.Move || cmds[2].verb !== wire.DrawingVerb.Line || cmds[4].verb !== wire.DrawingVerb.Close) {
      return false;
    }
    const [ax, ay] = transformPoint(cmds[0].x, cmds[0].y);
    const [bx, by] = transformPoint(cmds[2].x, cmds[2].y);
    let x = Math.min(ax, bx);
    let y = Math.min(ay, by);
    let w = Math.abs(bx - ax);
    let h = Math.abs(by - ay);
    if (style.barGradient === "down") {
      const capped = Math.min(h, 30);
      y += (h - capped) / 2;
      h = capped;
    } else {
      const capped = Math.min(w, 30);
      x += (w - capped) / 2;
      w = capped;
    }
    const r = Math.min(style.barRadius, w / 2, h / 2);
    let grad;
    if (style.barGradient === "across") {
      grad = ctx.createLinearGradient(x, y, x + w, y);
      grad.addColorStop(0, rgbaCss(colorU32, 1));
      grad.addColorStop(1, rgbaCss(colorU32, 0.7));
    } else if (style.barGradient === "down") {
      grad = ctx.createLinearGradient(x, y, x, y + h);
      grad.addColorStop(0, rgbaCss(colorU32, 1));
      grad.addColorStop(1, rgbaCss(colorU32, 0.7));
    } else {
      const startH = rgbToHsla(colorU32);
      const endH = rgbToHsla(style.barEndColor ?? colorU32);
      endH.a *= startH.a;
      const bw = Math.max(1e-4, bounds.w);
      const bh = Math.max(1e-4, bounds.h);
      const diag = (px, py) => {
        const lx = px - bounds.x;
        const ly = py - bounds.y;
        const t = Math.max(0, Math.min(1, (lx * bw + (bh - ly) * bh) / (bw * bw + bh * bh)));
        return hslaToCss(mixHsla(startH, endH, t));
      };
      grad = ctx.createLinearGradient(x, y + h, x + w, y);
      grad.addColorStop(0, diag(x, y + h));
      grad.addColorStop(1, diag(x + w, y));
    }
    roundRectPath(ctx, x, y, w, h, r, r, r, r);
    ctx.fillStyle = grad;
    ctx.fill();
    return true;
  }

  return false;
}

function paintMarks(ctx, drawing, bounds, style, state, flowLayout, entrance, progress, wire, dark) {
  const fade = state.canvas.classList.contains("area-fade");
  const selected = state.selected;
  const hasSelectedSector = Boolean(selected?.sector);
  const hasSelectedBar = Boolean(state.guides?.category && selected);
  const selectedFlowNode = selected?.node ?? null;
  const side = Math.min(bounds.w, bounds.h);

  ctx.save();
  if (entrance?.kind === "draw-reveal" && progress < 1) {
    ctx.beginPath();
    ctx.rect(bounds.x, bounds.y, bounds.w * progress, bounds.h);
    ctx.clip();
  }

  for (const mark of drawing.marks) {
    let colorU32 = mark.color >>> 0;
    let opacityScale = 1;
    let ribbonGrad = null;

    // 1. Sankey ribbon styling & source-to-target gradient.
    if (style.ribbonAlpha !== null && style.ribbonFadedAlpha !== null && isRibbonMark(mark, wire)) {
      const c = mark.commands;
      const y0 = (c[0].y + c[3].y) / 2;
      const y1 = (c[1].y + c[2].y) / 2;
      const connected = !selectedFlowNode ||
        nodeTouches(selectedFlowNode, c[0].x, y0) ||
        nodeTouches(selectedFlowNode, c[1].x, y1);
      const alpha = Math.round(connected ? style.ribbonAlpha : style.ribbonFadedAlpha) & 255;
      colorU32 = ((colorU32 & 0xffffff00) | alpha) >>> 0;
      const x1 = c[1].x;
      let endColor = null;
      for (const target of drawing.marks) {
        const tc = target.commands;
        if (
          tc.length === 5 &&
          tc[0].verb === wire.DrawingVerb.Move &&
          tc[1].verb === wire.DrawingVerb.Line &&
          tc[2].verb === wire.DrawingVerb.Line &&
          tc[4].verb === wire.DrawingVerb.Close &&
          Math.abs(tc[0].x - x1) < 1e-4 &&
          y1 >= tc[0].y - 1e-4 && y1 <= tc[2].y + 1e-4
        ) {
          endColor = ((target.color & 0xffffff00) | alpha) >>> 0;
          break;
        }
      }
      if (endColor !== null) {
        const sx = flowLayout ? mapFlowX(flowLayout, c[0].x) : c[0].x;
        const ex = flowLayout ? mapFlowX(flowLayout, c[1].x) : c[1].x;
        ribbonGrad = ctx.createLinearGradient(
          bounds.x + sx * bounds.w, 0,
          bounds.x + ex * bounds.w, 0,
        );
        ribbonGrad.addColorStop(0, rgbaCss(colorU32));
        ribbonGrad.addColorStop(1, rgbaCss(endColor));
      }
    } else if (isGridMark(mark.name)) {
      const baseGrid = style.drawingGridColor ?? colorU32;
      colorU32 = ensureGridContrast(baseGrid, style.surfaceBg, dark, "radar");
    } else if (style.tint !== null) {
      colorU32 = ((style.tint & 0xffffff00) | (colorU32 & 0xff)) >>> 0;
    }

    // 2. Leader fade during sweep entrance.
    if (entrance?.kind === "draw-sweep" && mark.name.endsWith("-leader") && progress < 1) {
      opacityScale *= Math.max(0, Math.min(1, (progress - 0.7) / 0.3));
    }

    // 3. Sector highlight / dim + lift.
    let sectorGrow = 1;
    if (hasSelectedSector) {
      const sector = readSector(mark.commands, wire);
      if (sector) {
        if (mark.name === selected.name) {
          sectorGrow = 1 + 6 / Math.max(1, sector.outer * bounds.w);
        } else {
          opacityScale *= 0.65;
        }
      }
    }

    // 4. Category bar dimming.
    if (hasSelectedBar && mark.strokeWidth === 0) {
      const center = markCenter(mark.commands, wire, false);
      if (center) {
        const axisIdx = state.guides.rows ? 1 : 0;
        const dist = Math.min(1, Math.abs(center[axisIdx] - selected.location[axisIdx]) / state.guides.barPitch);
        if (dist > 0.0001) opacityScale *= 1 - 0.45 * dist;
      }
    }

    // 5. Screen-space circular dot aspect.
    if (style.dotRadius && style.dotRadius > 0 && isDotMark(mark, wire)) {
      const c = mark.commands;
      let cx = (c[9].x + c[3].x) / 2;
      let cy = (c[0].y + c[6].y) / 2;
      if (entrance && entranceMoves(entrance, mark.name)) {
        [cx, cy] = entranceTransform(entrance, progress, cx, cy);
      }
      ctx.beginPath();
      ctx.arc(bounds.x + cx * bounds.w, bounds.y + cy * bounds.h, style.dotRadius, 0, TAU);
      ctx.fillStyle = rgbaCss(colorU32, opacityScale);
      ctx.fill();
      continue;
    }

    // 6. Bar corners / gradient fast path.
    if (mark.strokeWidth === 0 && (style.barCorners || style.barGradient)) {
      const scaledColor = opacityScale < 1
        ? (((colorU32 & 0xffffff00) | Math.round((colorU32 & 255) * opacityScale)) >>> 0)
        : colorU32;
      if (paintBarShading(ctx, mark, bounds, style, scaledColor, entrance, progress, wire)) {
        continue;
      }
    }

    // 7. General path with optional stack band width cap, flow layout, sector lift, entrance.
    const band = readStackBand(mark, style.stackBandLimit, wire);
    const halfCap = band && bounds.w * band.span > band.limit
      ? band.limit / bounds.w / 2
      : null;

    const mapPt = (rawX, rawY, isOuterArc) => {
      let x = rawX, y = rawY;
      if (halfCap !== null) {
        x = Math.max(band.center - halfCap, Math.min(band.center + halfCap, x));
      }
      if (flowLayout) {
        x = mapFlowX(flowLayout, x);
      }
      if (sectorGrow !== 1 && isOuterArc) {
        x = 0.5 + (x - 0.5) * sectorGrow;
        y = 0.5 + (y - 0.5) * sectorGrow;
      }
      if (entrance && entranceMoves(entrance, mark.name)) {
        [x, y] = entranceTransform(entrance, progress, x, y);
      }
      return [bounds.x + x * bounds.w, bounds.y + y * bounds.h];
    };

    ctx.beginPath();
    let inOuterArc = sectorGrow !== 1;
    for (let ci = 0; ci < mark.commands.length; ci++) {
      const c = mark.commands[ci];
      if (c.verb === wire.DrawingVerb.Move) {
        const [px, py] = mapPt(c.x, c.y, inOuterArc);
        ctx.moveTo(px, py);
      } else if (c.verb === wire.DrawingVerb.Line) {
        inOuterArc = false;
        const [px, py] = mapPt(c.x, c.y, false);
        ctx.lineTo(px, py);
      } else if (c.verb === wire.DrawingVerb.Cubic) {
        let c1x = c.controlX, c1y = c.controlY, c2x = c.nextControlX, c2y = c.nextControlY;
        if (flowLayout && isRibbonMark(mark, wire)) {
          const sx = mapFlowX(flowLayout, mark.commands[0].x);
          const ex = mapFlowX(flowLayout, mark.commands[1].x);
          const mid = (sx + ex) / 2;
          c1x = mid; c2x = mid;
        }
        const [p1x, p1y] = mapPt(c1x, c1y, inOuterArc);
        const [p2x, p2y] = mapPt(c2x, c2y, inOuterArc);
        const [px, py] = mapPt(c.x, c.y, inOuterArc);
        ctx.bezierCurveTo(p1x, p1y, p2x, p2y, px, py);
      } else if (c.verb === wire.DrawingVerb.Close) {
        ctx.closePath();
      }
    }

    if (mark.strokeWidth > 0) {
      ctx.strokeStyle = rgbaCss(colorU32, opacityScale);
      ctx.lineWidth = style.strokeWidth && style.strokeWidth > 0
        ? style.strokeWidth
        : Math.max(1, side * mark.strokeWidth);
      ctx.lineJoin = "round";
      ctx.lineCap = "round";
      ctx.stroke();
    } else if ((colorU32 & 255) > 0 || ribbonGrad) {
      if (ribbonGrad) {
        ctx.fillStyle = ribbonGrad;
      } else if (fade) {
        const grad = ctx.createLinearGradient(0, bounds.y, 0, bounds.y + bounds.h);
        grad.addColorStop(0, rgbaCss(colorU32, opacityScale));
        grad.addColorStop(1, rgbaCss((colorU32 & 0xffffff00) >>> 0, 0));
        ctx.fillStyle = grad;
      } else {
        ctx.fillStyle = rgbaCss(colorU32, opacityScale);
      }
      ctx.fill();
    }
  }
  ctx.restore();
}

// Paint the category bar highlight band behind the bars so it never muddies the active bar.
function paintCategoryBackdrop(ctx, bounds, state, style, dark) {
  const selected = state.selected;
  const guides = state.guides;
  if (!selected || !guides?.category) return;
  const extent = guides.rows ? bounds.h : bounds.w;
  const span = selected.bounds
    ? (guides.rows
        ? (selected.bounds.bottom - selected.bounds.top) * bounds.h
        : (selected.bounds.right - selected.bounds.left) * bounds.w)
    : extent * 0.6 * guides.barPitch;
  const cappedByGradient = guides.rows
    ? style.barGradient === "down"
    : (style.barGradient === "across" || style.barGradient === "diagonal");
  const width = cappedByGradient ? Math.min(30, span) : span;
  ctx.save();
  ctx.fillStyle = dark ? "rgba(250,250,250,0.08)" : "rgba(23,23,23,0.08)";
  if (guides.rows) {
    const cy = bounds.y + selected.location[1] * bounds.h;
    const y0 = Math.max(bounds.y, cy - width / 2);
    const y1 = Math.min(bounds.y + bounds.h, cy + width / 2);
    ctx.fillRect(bounds.x, y0, bounds.w, Math.max(0, y1 - y0));
  } else {
    const cx = bounds.x + selected.location[0] * bounds.w;
    const x0 = Math.max(bounds.x, cx - width / 2);
    const x1 = Math.min(bounds.x + bounds.w, cx + width / 2);
    ctx.fillRect(x0, bounds.y, Math.max(0, x1 - x0), bounds.h);
  }
  ctx.restore();
}

function paintSelectionOverlay(ctx, bounds, state, dark) {
  const selected = state.selected;
  if (!selected) return;
  const guides = state.guides;

  ctx.save();
  // 1. Highlight markers + dashed vertical crosshair (line, area, radar).
  if (guides.hasHighlight && selected.dots.length > 0) {
    if (!guides.radial) {
      const gx = Math.floor(bounds.x + selected.dots[0][0][0] * bounds.w) + 0.5;
      ctx.strokeStyle = dark ? "#505050" : "#b9b9b9";
      ctx.lineWidth = 1;
      ctx.setLineDash([4, 2]);
      ctx.beginPath();
      ctx.moveTo(gx, bounds.y);
      ctx.lineTo(gx, bounds.y + bounds.h);
      ctx.stroke();
      ctx.setLineDash([]);
    }
    const border = dark ? "#0a0a0a" : "#ffffff";
    for (const [loc, ink] of selected.dots) {
      const cx = bounds.x + loc[0] * bounds.w;
      const cy = bounds.y + loc[1] * bounds.h;
      ctx.beginPath();
      ctx.arc(cx, cy, 10, 0, TAU);
      ctx.fillStyle = rgbaCss(ink, 0.2);
      ctx.fill();
      ctx.beginPath();
      ctx.arc(cx, cy, 4, 0, TAU);
      ctx.fillStyle = rgbaCss(ink, 1);
      ctx.fill();
      ctx.lineWidth = 1.25;
      ctx.strokeStyle = border;
      ctx.stroke();
    }
    ctx.restore();
    return;
  }

  // 2. Category bar highlight band is painted behind marks in paintCategoryBackdrop.
  if (guides.category) {
    ctx.restore();
    return;
  }

  // 3. Candlestick session highlight band.
  if (selected.sessionPitch !== null) {
    const cx = bounds.x + selected.location[0] * bounds.w;
    const width = Math.min(30, bounds.w * selected.sessionPitch * 0.6);
    ctx.fillStyle = dark ? "rgba(250,250,250,0.08)" : "rgba(23,23,23,0.08)";
    ctx.fillRect(Math.max(bounds.x, cx - width / 2), bounds.y, width, bounds.h);
    ctx.restore();
    return;
  }

  // 4. Stacked bar band highlight.
  if (selected.band) {
    const bw = Math.min(selected.band.limit, selected.band.span * bounds.w);
    const cx = bounds.x + selected.band.center * bounds.w;
    ctx.fillStyle = dark ? "rgba(255,255,255,0.125)" : "rgba(0,0,0,0.063)";
    ctx.fillRect(cx - bw / 2, bounds.y, bw, bounds.h);
    ctx.restore();
    return;
  }

  // 5. Fallback crosshair for general scatter / point charts.
  if (!selected.node && !selected.sector) {
    const cx = Math.floor(bounds.x + selected.location[0] * bounds.w) + 0.5;
    const cy = Math.floor(bounds.y + selected.location[1] * bounds.h) + 0.5;
    ctx.strokeStyle = dark ? "rgba(228,234,244,0.67)" : "rgba(37,54,76,0.67)";
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(cx, bounds.y);
    ctx.lineTo(cx, bounds.y + bounds.h);
    if (!selected.dots.length) {
      ctx.moveTo(bounds.x, cy);
      ctx.lineTo(bounds.x + bounds.w, cy);
    }
    ctx.stroke();
  }
  ctx.restore();
}

// Floating collision-aware popover tooltip.
function ensureTooltip(canvas) {
  const doc = canvas.ownerDocument;
  let tip = doc.__eweChartTooltip;
  if (!tip || !tip.isConnected) {
    tip = doc.createElement("div");
    tip.className = "ewe-chart-tooltip";
    tip.setAttribute("role", "status");
    tip.setAttribute("aria-live", "polite");
    tip.hidden = true;
    doc.body?.appendChild(tip);
    doc.__eweChartTooltip = tip;
  }
  return tip;
}

function updateTooltip(canvas, state) {
  const tip = ensureTooltip(canvas);
  const selected = state.selected;
  if (!selected) {
    if (tip.__owner === canvas) {
      tip.hidden = true;
      tip.textContent = "";
      tip.__owner = null;
    }
    canvas.removeAttribute("aria-description");
    return;
  }

  canvas.setAttribute("aria-description", selected.label.replaceAll("\n", " · "));
  tip.__owner = canvas;
  tip.textContent = "";

  const doc = canvas.ownerDocument;
  const lines = selected.label.split("\n").filter(Boolean);
  const heading = lines[0] ?? "";
  const body = lines.slice(1);

  if (body.length === 0) {
    const single = doc.createElement("div");
    single.className = "ewe-chart-tooltip-title";
    single.textContent = heading;
    tip.appendChild(single);
  } else {
    const title = doc.createElement("div");
    title.className = "ewe-chart-tooltip-title";
    title.textContent = heading;
    tip.appendChild(title);

    const isRoundSwatch = state.guides.hasHighlight && !selected.category && !selected.band;
    body.forEach((row, idx) => {
      const split = row.lastIndexOf(" ");
      if (split === -1) {
        const plain = doc.createElement("div");
        plain.textContent = row;
        tip.appendChild(plain);
        return;
      }
      const labelText = row.slice(0, split);
      const valueText = row.slice(split + 1);
      const rowEl = doc.createElement("div");
      rowEl.className = "ewe-chart-tooltip-row";
      const isPercent = (valueText.startsWith("+") || valueText.startsWith("-")) && valueText.endsWith("%");
      if (isPercent) {
        rowEl.classList.add(valueText.startsWith("-") ? "is-negative" : "is-positive");
      }

      const keyEl = doc.createElement("div");
      keyEl.className = "ewe-chart-tooltip-key";

      let swatchInk = null;
      if (!isPercent) {
        if (selected.dots[idx]) {
          swatchInk = (selected.dots[idx][1] | 0xff) >>> 0;
        } else if (selected.category || selected.node || selected.sector || selected.dots.length <= 1) {
          swatchInk = (selected.ink | 0xff) >>> 0;
        }
      }
      if (swatchInk !== null || selected.band) {
        const swatch = doc.createElement("span");
        swatch.className = "ewe-chart-tooltip-swatch" +
          (isRoundSwatch ? " is-round" : "") +
          (swatchInk === null ? " is-empty" : "");
        if (swatchInk !== null) swatch.style.background = rgbaCss(swatchInk, 1);
        keyEl.appendChild(swatch);
      }

      const labelEl = doc.createElement("span");
      labelEl.textContent = labelText;
      keyEl.appendChild(labelEl);

      const valueEl = doc.createElement("span");
      valueEl.className = "ewe-chart-tooltip-value";
      valueEl.textContent = valueText;
      if (selected.colorValue && !isPercent) {
        valueEl.style.color = rgbaCss((selected.ink | 0xff) >>> 0, 1);
      }

      rowEl.appendChild(keyEl);
      rowEl.appendChild(valueEl);
      tip.appendChild(rowEl);
    });
  }

  tip.hidden = false;

  // Position tooltip with collision flip + viewport clamping.
  const rect = canvas.getBoundingClientRect();
  const host = doc.defaultView ?? globalThis;
  const vw = host.innerWidth || 1280;
  const vh = host.innerHeight || 900;
  const tipRect = tip.getBoundingClientRect();
  const tw = tipRect.width || 160;
  const th = tipRect.height || 56;
  const gap = 10;

  let anchorX, anchorY;
  if (state.pointer) {
    anchorX = rect.left + state.pointer.x;
    anchorY = rect.top + state.pointer.y;
  } else {
    const b = state.bounds ?? { x: 0, y: 0, w: rect.width, h: rect.height };
    anchorX = rect.left + b.x + selected.location[0] * b.w;
    anchorY = rect.top + b.y + selected.location[1] * b.h;
  }

  let left = anchorX < rect.left + rect.width * 0.5 ? anchorX + gap : anchorX - gap - tw;
  let top = anchorY < rect.top + rect.height * 0.5 ? anchorY + gap : anchorY - gap - th;
  left = Math.max(8, Math.min(vw - tw - 8, left));
  top = Math.max(8, Math.min(vh - th - 8, top));
  tip.style.left = Math.round(left) + "px";
  tip.style.top = Math.round(top) + "px";
}

// Track active chart bindings by canvas element.
const chartBindings = new WeakMap();

export function bindChartSurface(canvas, drawing, wire) {
  chartBindings.get(canvas)?.disconnect();

  const doc = canvas.ownerDocument;
  const host = doc?.defaultView ?? globalThis;
  const state = {
    canvas,
    drawing,
    wire,
    style: null,
    guides: null,
    bounds: null,
    selectedName: null,
    selected: null,
    source: null,
    pointer: null,
    baseCanvas: null,
    baseKey: "",
    rafId: 0,
    entrance: null,
    entranceStart: null,
    disposed: false,
  };

  function invalidateBase() {
    state.baseKey = "";
  }

  function ensureGuides() {
    unblockOverlaySiblings(canvas);
    if (!state.style) state.style = readChartStyle(canvas, isDarkMode(canvas));
    state.guides = buildGuides(canvas, drawing, state.style, wire);
    if (state.guides.candidates.length > 0) {
      canvas.classList.add("ewe-drawing-surface");
      if (!canvas.hasAttribute("tabindex")) canvas.setAttribute("tabindex", "0");
    }
    state.selected = resolveSelectedDatum(state.guides, state.selectedName);
  }

  function paintNow(now) {
    state.rafId = 0;
    if (state.disposed || !canvas.isConnected) return;
    const rect = canvas.getBoundingClientRect();
    if (!rect.width || !rect.height) return;

    const dpr = host.devicePixelRatio || 1;
    const w = Math.round(rect.width * dpr);
    const h = Math.round(rect.height * dpr);
    if (canvas.width !== w) { canvas.width = w; invalidateBase(); }
    if (canvas.height !== h) { canvas.height = h; invalidateBase(); }

    const dark = isDarkMode(canvas);
    const style = readChartStyle(canvas, dark);
    state.style = style;
    if (!state.guides || state.guides.candidates.length === 0) {
      ensureGuides();
    } else {
      state.selected = resolveSelectedDatum(state.guides, state.selectedName);
    }

    const bounds = computePlotBounds(canvas, rect.width, rect.height, drawing.fit, style, wire);
    state.bounds = bounds;

    // Replay entrance check.
    const nextEntrance = readEntrance(canvas, drawing, wire);
    if (nextEntrance && (!state.entrance || state.entrance.cycle !== nextEntrance.cycle || state.entrance.kind !== nextEntrance.kind)) {
      state.entrance = nextEntrance;
      state.entranceStart = now ?? host.performance?.now?.() ?? Date.now();
    } else if (!nextEntrance) {
      state.entrance = null;
      state.entranceStart = null;
    }

    const reduced = prefersReducedMotion(canvas);
    let progress = 1;
    if (state.entrance) {
      const current = now ?? host.performance?.now?.() ?? Date.now();
      progress = entranceProgress(current - state.entranceStart, reduced);
    }

    const ctx = canvas.getContext("2d");
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, rect.width, rect.height);

    // Determine whether static base layer can be cached.
    const marksDependOnSelection = Boolean(
      state.selected && (state.selected.sector || state.guides?.category || state.selected.node)
    );
    const canCache = progress >= 1 && !marksDependOnSelection;
    const cacheKey = `${w}x${h}:${dark ? 1 : 0}:${style.surfaceBg}:${style.gridColor}:${style.drawingGridColor}:${style.tint}:${style.barCorners}:${style.barGradient}:${style.ribbonAlpha}`;

    if (canCache) {
      if (!state.baseCanvas || state.baseKey !== cacheKey) {
        if (!state.baseCanvas) state.baseCanvas = doc.createElement("canvas");
        state.baseCanvas.width = w;
        state.baseCanvas.height = h;
        const bCtx = state.baseCanvas.getContext("2d");
        bCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
        bCtx.clearRect(0, 0, rect.width, rect.height);
        paintGrid(bCtx, bounds, style, dark);
        const flowLayout = computeFlowLayout(bCtx, state.guides, bounds, style);
        paintMarks(bCtx, drawing, bounds, style, state, flowLayout, null, 1, wire, dark);
        paintFlowCaptions(bCtx, flowLayout, bounds, 1);
        state.baseKey = cacheKey;
      }
      ctx.save();
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.drawImage(state.baseCanvas, 0, 0);
      ctx.restore();
    } else {
      paintGrid(ctx, bounds, style, dark);
      if (state.selected && state.guides?.category) {
        paintCategoryBackdrop(ctx, bounds, state, style, dark);
      }
      const flowLayout = computeFlowLayout(ctx, state.guides, bounds, style);
      paintMarks(ctx, drawing, bounds, style, state, flowLayout, state.entrance, progress, wire, dark);
      paintFlowCaptions(ctx, flowLayout, bounds, state.entrance ? progress : 1);
    }

    if (state.selected) {
      paintSelectionOverlay(ctx, bounds, state, dark);
    }
    updateTooltip(canvas, state);

    if (state.entrance && progress < 1) {
      schedulePaint();
    }
  }

  function schedulePaint() {
    if (state.disposed || state.rafId) return;
    if (host.requestAnimationFrame) {
      state.rafId = host.requestAnimationFrame(paintNow);
    } else {
      state.rafId = 1;
      queueMicrotask(() => paintNow(Date.now()));
    }
  }

  function setSelection(name, source, pointer) {
    if (state.selectedName === name && state.source === source && !pointer) return;
    state.selectedName = name;
    state.source = source;
    state.pointer = pointer;
    state.selected = resolveSelectedDatum(state.guides, name);
    updateTooltip(canvas, state);
    schedulePaint();
  }

  const onPointerMove = event => {
    if (!state.guides || !state.guides.candidates.length) ensureGuides();
    if (!state.guides.candidates.length) return;
    const rect = canvas.getBoundingClientRect();
    const px = event.clientX - rect.left;
    const py = event.clientY - rect.top;
    const bounds = state.bounds ?? computePlotBounds(canvas, rect.width, rect.height, drawing.fit, state.style ?? readChartStyle(canvas, isDarkMode(canvas)), wire);
    const hit = hitTest(state.guides, bounds, px, py);
    if (hit) {
      setSelection(hit.name, "pointer", { x: px, y: py });
    } else if (state.source === "pointer") {
      setSelection(null, null, null);
    }
  };

  const onPointerLeave = () => {
    if (state.source === "pointer") {
      setSelection(null, null, null);
    }
  };

  const onKeyDown = event => {
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    if (!state.guides || !state.guides.candidates.length) ensureGuides();
    const candidates = state.guides.candidates;
    if (!candidates.length) return;
    const key = event.key;
    if (key === "Escape") {
      if (state.selectedName !== null) {
        event.preventDefault();
        setSelection(null, null, null);
      }
      return;
    }
    const last = candidates.length - 1;
    const current = state.selectedName !== null
      ? candidates.findIndex(d => d.name === state.selectedName)
      : -1;
    let next = -1;
    if (key === "Home") next = 0;
    else if (key === "End") next = last;
    else if (key === "ArrowLeft" || key === "ArrowUp") next = current < 0 ? last : Math.max(0, current - 1);
    else if (key === "ArrowRight" || key === "ArrowDown") next = current < 0 ? 0 : Math.min(last, current + 1);
    else return;
    event.preventDefault();
    setSelection(candidates[next].name, "keyboard", null);
  };

  canvas.addEventListener("pointermove", onPointerMove);
  canvas.addEventListener("pointerleave", onPointerLeave);
  canvas.addEventListener("keydown", onKeyDown);

  const resizeObserver = new host.ResizeObserver(() => {
    invalidateBase();
    schedulePaint();
  });
  resizeObserver.observe(canvas);

  const unsubTheme = subscribeThemeChanges(doc, () => {
    invalidateBase();
    schedulePaint();
  });

  // Immediate microtask hydration + paint so sibling .chart-readings and classes are ready.
  queueMicrotask(() => {
    if (state.disposed) return;
    ensureGuides();
    paintNow();
  });

  const handle = {
    disconnect() {
      state.disposed = true;
      if (state.rafId && host.cancelAnimationFrame) host.cancelAnimationFrame(state.rafId);
      resizeObserver.disconnect();
      unsubTheme();
      canvas.removeEventListener("pointermove", onPointerMove);
      canvas.removeEventListener("pointerleave", onPointerLeave);
      canvas.removeEventListener("keydown", onKeyDown);
      if (state.baseCanvas) {
        state.baseCanvas.width = 0;
        state.baseCanvas.height = 0;
        state.baseCanvas = null;
      }
      if (doc?.__eweChartTooltip?.__owner === canvas) {
        doc.__eweChartTooltip.hidden = true;
        doc.__eweChartTooltip.__owner = null;
      }
      chartBindings.delete(canvas);
    },
  };
  chartBindings.set(canvas, handle);
  return handle;
}
