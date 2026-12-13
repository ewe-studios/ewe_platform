// SPDX-License-Identifier: Apache-2.0
// Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
// https://github.com/pbakaus/impeccable

function collapse(text) {
  return text.replace(/\s+/gu, " ").trim();
}

function painted(element, view) {
  const box = element.getBoundingClientRect();
  if (box.width < 1 || box.height < 1) return false;
  for (let current = element; current; current = current.parentElement) {
    const style = view.getComputedStyle(current);
    if (style.display === "none" || style.visibility === "hidden" || Number(style.opacity) === 0) {
      return false;
    }
  }
  return true;
}

function withoutSeparators(text, document) {
  if (!text) return text;
  const choices = new Map();
  for (const option of document.querySelectorAll("select option")) {
    if (!painted(option.closest("select"), document.defaultView)) continue;
    const label = collapse(option.textContent);
    if (label) choices.set(label, (choices.get(label) ?? 0) + 1);
  }
  const cells = text.split(/([\n\t])/u).map(segment =>
    /^[—–-]+$/u.test(segment.trim()) ? "" : segment).join("");
  return cells.split("\n").filter(line => {
    const key = collapse(line);
    const count = choices.get(key) ?? 0;
    if (!count) return true;
    choices.set(key, count - 1);
    return false;
  }).join("\n");
}

function ownTerm(item, term, limits, reachedLimits) {
  const pending = [...item.children].map(element => [element, 1]);
  let depthLimited = false;
  let visited = 0;
  while (pending.length) {
    const [element, depth] = pending.pop();
    if (depth > limits.termDepth) {
      depthLimited = true;
      continue;
    }
    if (visited >= limits.termElements) {
      reachedLimits.add("term-elements");
      break;
    }
    visited++;
    if (collapse(element.textContent) === term) return true;
    if (depth < limits.termDepth) {
      for (const child of element.children) pending.push([child, depth + 1]);
    } else if (element.children.length) {
      depthLimited = true;
    }
  }
  if (depthLimited) reachedLimits.add("term-depth");
  return false;
}

function listSeparators(document, rendered, limits, reachedLimits) {
  const groups = new Map();
  const marked = collapse(rendered).toLowerCase();
  const items = document.querySelectorAll("li");
  let visited = 0;
  for (const item of items) {
    if (visited >= limits.listItems) {
      reachedLimits.add("list-items");
      break;
    }
    visited++;
    if (item.querySelector("li") || !painted(item, document.defaultView)) continue;
    const text = collapse(item.textContent).replace(/^[^\p{Alphabetic}\p{Number}]*/u, "");
    const separator = text.indexOf("—");
    if (separator < 0) continue;
    const term = text.slice(0, separator).trim();
    const rest = text.slice(separator + 1).trim();
    if (!term || !rest || [...term].length > limits.termCharacters
      || term.split(/\s+/u).length > limits.termWords || /[.!?。！？]/u.test(term)) continue;
    const label = term.toLowerCase();
    if (!marked.includes(`${label} —`) && !marked.includes(`${label}—`)) continue;
    const start = [...rest][0];
    const description = /\p{Alphabetic}/u.test(start) && !/\p{Lowercase}/u.test(start);
    if (!description && !ownTerm(item, term, limits, reachedLimits)) continue;

    const group = item.parentElement?.parentElement ?? null;
    groups.set(group, (groups.get(group) ?? 0) + 1);
  }
  return [...groups.values()]
    .filter(count => count >= limits.minimumGroup)
    .reduce((total, count) => total + count, 0);
}

export function measureBodyCopy(document, limits) {
  const body = document.body;
  if (!body) return null;
  const text = body.innerText
    ? withoutSeparators(body.innerText, document)
    : (body.textContent ?? "");
  const reachedLimits = new Set();
  const separator_count = listSeparators(document, text, limits, reachedLimits);
  return {
    text: text.replace(/[\ud800-\udfff]/gu, "\ufffd"),
    separator_count,
    ...(reachedLimits.size ? { separator_limits: [...reachedLimits] } : {}),
  };
}
