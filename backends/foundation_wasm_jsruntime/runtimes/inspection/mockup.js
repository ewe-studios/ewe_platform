// SPDX-License-Identifier: Apache-2.0
// Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
// https://github.com/pbakaus/impeccable

const structure = new Set([
  "html", "body", "main", "header", "footer", "nav", "aside", "section", "article", "form",
  "dialog", "li", "tr", "td", "th", "tbody", "thead", "table", "details", "summary",
]);
const roles = new Set(["presentation", "none", "img", "figure", "group"]);
const textHosts = new Set([
  "h1", "h2", "h3", "h4", "h5", "h6", "p", "a", "button", "label", "summary", "legend",
  "caption", "figcaption", "blockquote", "q",
]);
const copies = new Set([
  "clone", "clones", "cloned", "copy", "duplicate", "dup", "carousel", "embla", "flicking",
  "glide", "keen", "slick", "slide", "slider", "slides", "splide", "swiper", "marquee",
  "ticker", "menu", "submenu", "dropdown", "popup", "popover", "modal", "drawer", "dialog",
  "tooltip", "toast", "offcanvas", "overlay", "nav", "navbar", "navigation", "panel", "tab",
  "tabpanel", "accordion", "collapse", "collapsible", "intro", "splash", "loader", "preloader",
  "loading", "banner", "cookie", "cookies", "consent", "sidebar", "sidenav", "toc",
]);
const codeTags = new Set(["script", "style", "template", "noscript"]);
const hiddenSelector = "[inert], [aria-hidden]";
const dialogs = 'dialog[open], [aria-modal="true"], [role~="dialog"], [role~="alertdialog"]';

function hidden(element) {
  return element.hasAttribute("inert")
    || element.getAttribute("aria-hidden")?.trim().toLowerCase() === "true";
}

function shown(element, view) {
  const { width, height } = element.getBoundingClientRect();
  const { display, visibility } = view.getComputedStyle(element);
  return width > 0 && height > 0 && display !== "none" && visibility !== "hidden";
}

function ancestor(element) {
  return element.parentElement ?? element.getRootNode().host ?? null;
}

function keepsContent(element, view, text) {
  let parent = ancestor(element);
  while (parent) {
    if (textHosts.has(parent.localName)) return true;
    const label = parent.getAttribute("aria-label")?.replace(/\s/gu, "");
    if (text && label?.includes(text)) return true;
    parent = ancestor(parent);
  }

  for (const sibling of element.parentNode?.children ?? []) {
    if (sibling === element || codeTags.has(sibling.localName)) continue;
    const words = sibling.textContent.replace(/\s/gu, "");
    if (text && words === text) return true;
    const sameShape = sibling.localName === element.localName
      && Boolean(sibling.classList.length) === Boolean(element.classList.length)
      && [...element.classList].every(name => sibling.classList.contains(name));
    if (sameShape && !hidden(sibling) && shown(sibling, view)) return true;

    const style = view.getComputedStyle(sibling);
    const screenReaderCopy = /^(sr-only|visually-hidden)$/u.test(sibling.className)
      || (style.clip !== "auto" && style.position === "absolute");
    const describesPicture = /\b(?:demo|demonstration|illustrat\w*|interface|screen ?shots?|mock-?ups?|graphic|animation|animated|preview|image|video|visual|diagram|depict\w*|shows|showing|displayed)\b/iu;
    if (!hidden(sibling) && style.visibility !== "hidden" && words
      && screenReaderCopy && !describesPicture.test(sibling.textContent)) return true;
  }
  return false;
}

function subtree(element, view) {
  const pending = [{ element, rendered: true, link: false }];
  let count = 0;
  let runs = 0;
  let characters = 0;
  let fields = 0;
  let label = false;
  let linkRuns = 0;
  while (pending.length) {
    if (++count > 3000) return null;
    const entry = pending.pop();
    const node = entry.element;
    const tag = node.localName;
    if (codeTags.has(tag)) continue;
    if (tag === "h1") return null;
    if (tag === "select" || tag === "textarea" || (tag === "input" && node.type !== "hidden")) fields++;
    if (tag === "label") label = true;
    const link = entry.link || (tag === "a" && Boolean(node.getAttribute("href")?.trim()));
    const style = view.getComputedStyle(node);
    const rendered = entry.rendered && style.display !== "none";
    if (rendered && style.visibility !== "hidden") {
      const words = [...node.childNodes].filter(child => child.nodeType === 3)
        .map(child => child.data).join(" ").replace(/\s/gu, "");
      if (words) {
        runs++;
        characters += [...words].length;
        if (link) linkRuns++;
      }
    }
    for (const child of node.children) pending.push({ element: child, rendered, link });
  }
  return runs >= 3 && fields < 2 && !(fields && label) && linkRuns * 2 < runs ? characters : null;
}

function candidate(element, document) {
  const view = document.defaultView;
  const { width, height } = element.getBoundingClientRect();
  const { position } = view.getComputedStyle(element);
  const names = [element.id, ...element.classList].flatMap(name =>
    name.replace(/([a-z])([A-Z])/gu, "$1-$2").toLowerCase().split(/[^a-z0-9]+/u));
  const role = element.getAttribute("role")?.trim().toLowerCase();
  if (width < 120 || height < 80 || structure.has(element.localName)
    || ["fixed", "sticky"].includes(position) || names.some(name => copies.has(name))
    || element.hasAttribute("aria-modal") || element.hasAttribute("data-aria-hidden")
    || (role && !role.split(/\s+/u).every(value => roles.has(value)))) return false;

  const characters = subtree(element, view);
  if (characters === null || keepsContent(element, view, element.textContent.replace(/\s/gu, ""))) {
    return false;
  }
  const modal = [...document.querySelectorAll(dialogs)].some(box =>
    !hidden(box) && shown(box, view) && !box.contains(element) && !element.contains(box));
  const pageText = document.body?.textContent ?? "";
  return !modal && characters * 2 < [...pageText.replace(/\s/gu, "")].length;
}

export function declaredMockup(element, document, cached) {
  let root = element.closest(hiddenSelector);
  while (root) {
    if (hidden(root)) {
      if (!cached.has(root)) cached.set(root, candidate(root, document));
      if (cached.get(root)) return true;
    }
    root = ancestor(root)?.closest(hiddenSelector);
  }
  return false;
}
