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

function elementFacts(element) {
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
    elements: selectors.map(selector => {
      const element = root.querySelector(selector);
      return element ? elementFacts(element) : null;
    }),
  };
}

/** Read the collection in document order and identify its selected item. */
export function observeCollection(selector, selectedSelector, root = document) {
  const matches = [...root.querySelectorAll(selector)];
  const selected = matches.findIndex(element => element.matches(selectedSelector));
  return {
    elements: matches.map(element => ({
      ...elementFacts(element),
      name: element.getAttribute("aria-label") ?? element.id,
    })),
    selected: selected === -1 ? null : selected,
  };
}

function imageFingerprint(image) {
  try {
    const canvas = image.ownerDocument.createElement("canvas");
    canvas.width = canvas.height = 8;
    const pixels = canvas.getContext("2d");
    if (!pixels) return null;
    pixels.drawImage(image, 0, 0, 8, 8);
    return Array.from(pixels.getImageData(0, 0, 8, 8).data);
  } catch (error) {
    if (error.name !== "SecurityError") throw error;
    return null;
  }
}

/** Read image layout, readiness and an optional eight-pixel-square content sample. */
export function observeImages(selector, { samplePixels = false, root = document } = {}) {
  return [...root.querySelectorAll(selector)].map(image => {
    const { bounds, identity } = elementFacts(image);
    const style = image.ownerDocument.defaultView.getComputedStyle(image);
    const decoded = image.complete && image.naturalWidth > 0;
    return {
      bounds,
      identity,
      decoded,
      source: image.currentSrc,
      natural_width: image.naturalWidth,
      natural_height: image.naturalHeight,
      opacity: Number(style.opacity),
      filter: style.filter,
      pixels: decoded && samplePixels ? imageFingerprint(image) : null,
    };
  });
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

/** Wait for the selected images to decode. */
export async function decodeImages(selector, root = document) {
  await Promise.all([...root.querySelectorAll(selector)].map(image => image.decode()));
}

/** Freeze matching animations at a capture time and return a function to resume them. */
export function pauseAnimations(selector, { count, atMs, timeoutMs, root = document }) {
  const view = (root.ownerDocument ?? root).defaultView;
  return new Promise(resolve => {
    let frame;
    const timer = view.setTimeout(() => {
      view.cancelAnimationFrame(frame);
      resolve(null);
    }, timeoutMs);
    function sample() {
      const elements = [...root.querySelectorAll(selector)];
      const animations = elements.flatMap(element => element.getAnimations());
      if (elements.length === count && animations.length === count) {
        view.clearTimeout(timer);
        for (const animation of animations) {
          animation.pause();
          animation.currentTime = atMs;
        }
        resolve(() => animations.forEach(animation => animation.play()));
      } else {
        frame = view.requestAnimationFrame(sample);
      }
    }
    frame = view.requestAnimationFrame(sample);
  });
}

/** Create the tools for one browser document. */
export function createObservationTools() {
  let resumeCapture;
  return Object.freeze({
    decodeImages,
    observeCollection,
    observeElements,
    observeImages,
    waitForTextChange,
    async pauseAnimations(selector, options) {
      resumeCapture?.();
      resumeCapture = await pauseAnimations(selector, options);
      return resumeCapture !== null;
    },
    resumeAnimations() {
      resumeCapture?.();
      resumeCapture = undefined;
    },
  });
}

globalThis.FoundationUiObservation = createObservationTools();
