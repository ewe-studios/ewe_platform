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

function ownTerm(item, term) {
  const pending = [...item.children].map(element => [element, 1]);
  for (let visited = 0; pending.length && visited < 32; visited++) {
    const [element, depth] = pending.pop();
    if (collapse(element.textContent) === term) return true;
    if (depth < 3) {
      for (const child of element.children) pending.push([child, depth + 1]);
    }
  }
  return false;
}

function listSeparators(document, rendered, limits) {
  const groups = new Map();
  const marked = collapse(rendered).toLowerCase();
  for (const item of [...document.querySelectorAll("li")].slice(0, limits.listItems)) {
    if (item.querySelector("li") || !painted(item, document.defaultView)) continue;
    const text = collapse(item.textContent).replace(/^[^\p{Alphabetic}\p{Number}]*/u, "");
    const separator = text.indexOf("—");
    if (separator < 0) continue;
    const term = text.slice(0, separator).trim();
    const rest = text.slice(separator + 1).trim();
    if (!term || !rest || [...term].length > limits.termCharacters
      || term.split(/\s+/u).length > limits.termWords || /[.!?。！？]/u.test(term)) continue;
    const start = [...rest][0];
    const description = /\p{Alphabetic}/u.test(start) && !/\p{Lowercase}/u.test(start);
    if (!description && !ownTerm(item, term)) continue;
    const label = term.toLowerCase();
    if (!marked.includes(`${label} —`) && !marked.includes(`${label}—`)) continue;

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
  return {
    text: text.replace(/[\ud800-\udfff]/gu, "\ufffd"),
    separator_count: listSeparators(document, text, limits),
  };
}
