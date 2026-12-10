// Read a mounted document without changing it.
const identities = new WeakMap();
let nextIdentity = 1;

function elementIdentity(element) {
  let identity = identities.get(element);
  if (identity === undefined) {
    identity = nextIdentity++;
    identities.set(element, identity);
  }
  return identity;
}

function readElement(root, selector) {
  const element = root.querySelector(selector);
  if (!element) return null;
  const { x, y, width, height } = element.getBoundingClientRect();
  return {
    text: element.textContent,
    bounds: { x, y, width, height },
    identity: elementIdentity(element),
  };
}

/** Read text, bounds in viewport pixels, and identity in selector order. */
export function observeElements(selectors, root = document) {
  const doc = root.ownerDocument ?? root;
  return {
    document: String(doc.defaultView.performance.timeOrigin),
    elements: selectors.map(selector => readElement(root, selector)),
  };
}

/** Read changed text, or return null at the deadline. */
export function waitForTextChange(selector, previous, { timeoutMs = 5000, root = document } = {}) {
  const hasChanged = () => {
    const element = root.querySelector(selector);
    return element && element.textContent !== previous ? element : null;
  };
  const initial = hasChanged();
  if (initial) return Promise.resolve(initial.textContent);

  return new Promise(resolve => {
    const Observer = (root.ownerDocument ?? root).defaultView.MutationObserver;
    const observer = new Observer(check);
    const timer = setTimeout(() => finish(null), timeoutMs);
    function finish(text) {
      clearTimeout(timer);
      observer.disconnect();
      resolve(text);
    }
    function check() {
      const element = hasChanged();
      if (element) finish(element.textContent);
    }

    observer.observe(root, { attributes: true, childList: true, characterData: true, subtree: true });
    check();
  });
}

globalThis.FoundationUiObservation = Object.freeze({ observeElements, waitForTextChange });
