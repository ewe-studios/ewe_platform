// SPDX-License-Identifier: Apache-2.0
// Heading observation adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
// https://github.com/pbakaus/impeccable

import { declaredMockup } from "./mockup.js";
import { measureBodyCopy } from "./body-copy.js";

const headings = "h1, h2, h3, h4, h5, h6";
const footers = 'footer, [role="contentinfo"], #footer';
const codeTags = new Set(["script", "style", "template", "noscript"]);
const separatorLimits = {
  "list-items": ["listItems", "List item scan"],
  "term-elements": ["termElements", "List term element search"],
  "term-depth": ["termDepth", "List term depth"],
};

function headingText(element) {
  const pending = [...element.childNodes].reverse();
  const text = [];
  while (pending.length) {
    const node = pending.pop();
    if (node.nodeType === 3) {
      text.push(node.data);
    } else if (node.nodeType === 1 && !codeTags.has(node.localName)) {
      pending.push(...[...node.childNodes].reverse());
    }
  }
  return text.join("").replace(/[\ud800-\udfff]/gu, "\ufffd");
}

function includesHeading(element, view) {
  const style = view.getComputedStyle(element);
  const hidden = style.display === "none" || style.visibility === "hidden"
    || element.closest("dialog:not([open])") !== null;
  if (hidden) return false;
  const { width, height } = element.getBoundingClientRect();
  return width > 0 && height > 0;
}

export class BrowserFacts {
  #document;
  #bodyLimits;
  #identities = new WeakMap();
  #nextIdentity = 1;

  constructor(document, { body = {} } = {}) {
    this.#document = document;
    this.#bodyLimits = {
      listItems: 2000,
      minimumGroup: 3,
      termCharacters: 60,
      termWords: 6,
      termElements: 32,
      termDepth: 3,
      ...body,
    };
  }

  #identity(element) {
    let id = this.#identities.get(element);
    if (id === undefined) {
      id = String(this.#nextIdentity++);
      this.#identities.set(element, id);
    }
    return id;
  }

  capture({ target = this.#document.URL, facts = [] } = {}) {
    const view = this.#document.defaultView;
    const notes = [];
    const snapshot = {
      version: 1,
      surface: "browser",
      target,
      document: view ? String(view.performance.timeOrigin) : null,
      headings: null,
      notes,
    };

    for (const fact of facts) {
      if (!["headings", "body-copy"].includes(fact)) notes.push(`The browser collector does not supply ${fact}.`);
    }
    if (!view && facts.length) {
      notes.push("The document has no live browser window.");
      return snapshot;
    }

    if (facts.includes("body-copy")) {
      snapshot.body_copy = measureBodyCopy(this.#document, this.#bodyLimits);
      if (!snapshot.body_copy) notes.push("The document has no body.");
      for (const limit of snapshot.body_copy?.separator_limits ?? []) {
        const [key, label] = separatorLimits[limit];
        notes.push(`${label} reached its limit of ${this.#bodyLimits[key]}.`);
      }
    }
    if (!facts.includes("headings")) return snapshot;

    snapshot.headings = [];
    const mockups = new Map();
    for (const element of this.#document.querySelectorAll(headings)) {
      if (!includesHeading(element, view) || declaredMockup(element, this.#document, mockups)) {
        continue;
      }
      const footer = element.closest(footers);
      snapshot.headings.push({
        identity: this.#identity(element),
        level: Number(element.localName[1]),
        text: headingText(element),
        footer: footer ? this.#identity(footer) : null,
      });
    }
    return snapshot;
  }
}
