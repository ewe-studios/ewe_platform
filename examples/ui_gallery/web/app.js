import { assetUrl, clearPicker, preparePicker, retainAssets } from "/platform.js";

const query = new URLSearchParams(location.search);
const useInputPicker = query.get("picker") === "input";
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");
const mode = query.get("mode") === "remote" ? "remote" : "local";
const gallery = query.get("gallery") || "gallery";

const syncNames = {
  synced: "Synced. Sync now",
  syncing: "Syncing with server",
  offline: "Offline. Retry sync",
};

const keyOf = (image) => image ? JSON.stringify(image.id) : "";

function showError(error) {
  const report = document.getElementById("startup-error");
  report.textContent = String(error);
  report.hidden = false;
}

function photo(entry, source, decorative) {
  const image = document.createElement("img");
  image.className = "photo";
  image.alt = decorative ? "" : entry.name;
  image.src = source;
  image.draggable = false;
  return image;
}

function badge(origin, decorative) {
  const result = document.createElement("span");
  const local = origin === "local";
  result.className = "source-tag";
  result.title = local ? "Local image" : "Server image";
  if (decorative) result.setAttribute("aria-hidden", "true");
  else {
    result.setAttribute("role", "img");
    result.setAttribute("aria-label", result.title);
  }
  result.innerHTML = '<svg class="icon" aria-hidden="true"><use href="#' +
    (local ? "folder" : "cloud") + '-icon"/></svg>';
  return result;
}

function createSurface() {
  const element = Object.fromEntries([
    "gallery", "announcement", "empty", "stage", "photo-info", "photo-title", "photo-count",
    "thumbnails", "previous", "next", "theme", "sync", "toast", "toast-icon", "toast-message",
    "file", "file-menu", "add-images", "add-folder", "load",
  ].map((id) => [id, document.getElementById(id)]));
  element.gallery.dataset.mode = mode;

  let view;
  let controller;
  let displayed;
  let renderedPage;
  let generation = 0;
  let page;
  let paging = false;
  let painted = false;
  let renderPending = Promise.resolve();
  const missingLocal = new Map();
  const reportedLocal = new Set();

  const resourceKey = (entry) => JSON.stringify([entry.id, entry.asset]);

  function reportMissingLocal() {
    if (!controller) return;
    for (const [key, entry] of missingLocal) {
      missingLocal.delete(key);
      reportedLocal.add(key);
      const revision = generation;
      void controller.reportUnavailableLocal(keyOf(entry), entry.asset).then(async () => {
        if (generation === revision && await assetUrl(entry.asset)) {
          renderedPage = undefined;
          await render(view);
        }
      }).catch((error) => {
        reportedLocal.delete(key);
        showError(error);
      });
    }
  }

  async function drawableAsset(entry) {
    const source = await assetUrl(entry.asset);
    if (entry.id.origin !== "local") return source;
    const key = resourceKey(entry);
    if (source) {
      reportedLocal.delete(key);
      missingLocal.delete(key);
    } else if (!reportedLocal.has(key)) {
      missingLocal.set(key, entry);
      reportMissingLocal();
    }
    return source;
  }

  const action = (operation) => async (...args) => {
    try {
      if (controller) await operation(...args);
    } catch (error) {
      showError(error);
    }
  };
  const move = action((forward) => controller.moveSelection(forward));
  const select = action((entry) => controller.select(keyOf(entry)));
  const setTheme = action(() => controller.setTheme(view.theme !== "dark"));
  const sync = action(() => controller.refresh());
  const dismiss = action(() => view.message && controller.dismiss(BigInt(view.message.id)));

  function renderSlide(entry, source, transition) {
    const previous = displayed;
    for (const frame of element.stage.querySelectorAll(".slide")) {
      frame.getAnimations().forEach((animation) => animation.cancel());
      if (frame !== previous || !entry) frame.remove();
    }

    displayed = undefined;
    if (!entry) return;
    const frame = document.createElement("div");
    frame.className = "slide";
    frame.dataset.image = entry.id.key;
    frame.dataset.origin = entry.id.origin;
    frame.dataset.asset = entry.asset;
    frame.append(photo(entry, source, false), badge(entry.id.origin, false));
    element.stage.append(frame);
    displayed = frame;
    if (!previous || !transition || reducedMotion.matches) {
      previous?.remove();
      return;
    }

    previous.setAttribute("aria-hidden", "true");
    const direction = transition === "next" ? 1 : -1;
    const timing = { duration: 380, easing: "cubic-bezier(.22, 1, .36, 1)", fill: "both" };
    const outgoing = previous.animate(
      [{ transform: "translateX(0)" }, { transform: `translateX(${-100 * direction}%)` }],
      timing,
    );
    const incoming = frame.animate(
      [{ transform: `translateX(${100 * direction}%)` }, { transform: "translateX(0)" }],
      timing,
    );
    incoming.finished.then(() => {
      previous.remove();
      outgoing.cancel();
      incoming.cancel();
      syncAssets();
    }).catch(() => {});
  }

  function syncAssets() {
    const retained = page?.items ?? [];
    const assets = retained.map((item) => item.asset);
    for (const frame of element.stage.querySelectorAll(".slide")) assets.push(frame.dataset.asset);
    retainAssets(assets);
    const visibleKeys = new Set(retained.map(resourceKey));
    if (view.selection) visibleKeys.add(resourceKey(view.selection));
    for (const key of reportedLocal) {
      if (!visibleKeys.has(key)) reportedLocal.delete(key);
    }
  }

  async function renderThumbnails(requested, selectedKey, revision) {
    const entries = requested.items;
    const pageKey = JSON.stringify(entries);
    if (pageKey !== renderedPage) {
      const sources = await Promise.all(entries.map(drawableAsset));
      if (revision !== generation) return;
      element.thumbnails.replaceChildren(...entries.flatMap((entry, index) => {
        if (!sources[index]) return [];
        const button = document.createElement("button");
        button.type = "button";
        button.className = "thumbnail";
        button.dataset.image = entry.id.key;
        button.dataset.origin = entry.id.origin;
        button.dataset.key = keyOf(entry);
        button.setAttribute("aria-label", `Show ${entry.name}`);
        button.append(photo(entry, sources[index], true), badge(entry.id.origin, true));
        button.addEventListener("click", () => select(entry));
        return [button];
      }));
      renderedPage = pageKey;
    }

    for (const thumbnail of element.thumbnails.children) {
      if (thumbnail.dataset.key === selectedKey) {
        thumbnail.setAttribute("aria-current", "true");
        const strip = element.thumbnails.getBoundingClientRect();
        const item = thumbnail.getBoundingClientRect();
        if (item.left < strip.left || item.right > strip.right) {
          element.thumbnails.scrollLeft += item.left - strip.left - 5;
        }
      } else {
        thumbnail.removeAttribute("aria-current");
      }
    }
    page = requested;
    syncAssets();
  }

  async function render(state) {
    view = state;
    const revision = ++generation;
    const current = state.selection;
    const previousMessage = element["toast-message"].textContent;
    document.documentElement.dataset.theme = state.theme;
    element.theme.setAttribute("aria-pressed", String(state.theme === "dark"));
    element.theme.title = state.theme === "dark" ? "Use light theme" : "Use dark theme";
    element.sync.dataset.sync = state.sync;
    element.sync.title = syncNames[state.sync];
    element.sync.setAttribute("aria-label", syncNames[state.sync]);
    element.sync.setAttribute("aria-busy", String(state.sync === "syncing"));
    element.toast.hidden = !state.message;
    const message = state.message?.text ?? "";
    element["toast-message"].textContent = message;
    if (message) {
      element.toast.setAttribute("aria-label", `${message}. Dismiss notification`);
      element["toast-icon"].setAttribute("href", state.sync === "offline" ? "#offline-icon" : "#cloud-icon");
      if (message !== previousMessage) element.announcement.textContent = message;
    }

    const source = current ? await drawableAsset(current) : undefined;
    if (revision !== generation || (current && !source)) return;
    element.empty.hidden = Boolean(current);
    element.thumbnails.hidden = !current;
    element["photo-info"].hidden = !current;
    element.previous.disabled = !state.can_go_back;
    element.next.disabled = !state.can_go_forward;
    element["photo-title"].textContent = current?.name ?? "";
    element["photo-count"].textContent = state.position == null ? "" : `${state.position + 1} of ${state.available_count}`;
    if (displayed?.dataset.asset !== current?.asset) renderSlide(current, source, state.transition);
    await renderThumbnails(state.visible, keyOf(current), revision);
    if (revision === generation) {
      painted = true;
      if (controller) element.gallery.dataset.ready = "true";
    }
  }

  function menu(open, focusItem = false) {
    element["file-menu"].hidden = !open;
    element.file.setAttribute("aria-expanded", String(open));
    if (open && focusItem) element["add-images"].focus();
  }

  const choose = action(async (kind) => {
    menu(false);
    element.file.focus();
    if (!preparePicker(kind, useInputPicker)) return;
    element.file.setAttribute("aria-busy", "true");
    try {
      if (kind === "folder") await controller.addFolder();
      else await controller.addImages();
      await renderPending;
    } finally {
      clearPicker();
      element.file.setAttribute("aria-busy", "false");
    }
  });

  element.previous.addEventListener("click", () => move(false));
  element.next.addEventListener("click", () => move(true));
  element.theme.addEventListener("click", setTheme);
  element.sync.addEventListener("click", sync);
  element.toast.addEventListener("click", dismiss);
  element.file.addEventListener("click", () => menu(element["file-menu"].hidden, true));
  element.file.addEventListener("keydown", (event) => {
    if (event.key !== "ArrowDown") return;
    event.preventDefault();
    menu(true, true);
  });
  element["file-menu"].addEventListener("keydown", (event) => {
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
    event.preventDefault();
    const other = document.activeElement === element["add-images"] ? "add-folder" : "add-images";
    element[other].focus();
  });
  element["file-menu"].addEventListener("focusout", (event) => {
    if (!element["file-menu"].contains(event.relatedTarget)) menu(false);
  });
  element.load.addEventListener("click", () => menu(true, true));
  element["add-images"].addEventListener("click", () => choose("images"));
  element["add-folder"].addEventListener("click", () => choose("folder"));

  document.addEventListener("pointerdown", (event) => {
    if (!event.target.closest(".file")) menu(false);
  });
  document.addEventListener("keydown", (event) => {
    if (!element["file-menu"].hidden) {
      if (event.key === "Escape") {
        event.preventDefault();
        menu(false);
        element.file.focus();
      }
      return;
    }
    if (event.key === "Escape" && !element.toast.hidden) dismiss();
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
      event.preventDefault();
      move(event.key === "ArrowRight");
    }
  });

  element.thumbnails.addEventListener("scroll", async () => {
    const strip = element.thumbnails;
    const pastEnd = strip.scrollLeft >= strip.scrollWidth - strip.clientWidth - 2;
    const atStart = strip.scrollLeft <= 2;
    const request = pastEnd && page?.next ? { after: page.next }
      : atStart && page?.previous ? { before: page.previous } : undefined;
    if (!request || paging || !controller) return;
    paging = true;
    try {
      const revision = generation;
      const result = JSON.parse(await controller.page(JSON.stringify(request)));
      if (revision === generation && result.items.length) {
        await renderThumbnails(result, keyOf(view.selection), revision);
        strip.scrollLeft = pastEnd ? 3 : Math.max(0, strip.scrollWidth - strip.clientWidth - 3);
      }
    } catch (error) {
      showError(error);
    } finally {
      paging = false;
    }
  });

  document.addEventListener("gallery-state", ({ detail }) => {
    renderPending = render(detail).catch(showError);
  });
  return (value) => {
    controller = value;
    if (painted) element.gallery.dataset.ready = "true";
    reportMissingLocal();
    window.addEventListener("pagehide", (event) => {
      if (!event.persisted) void controller.close();
    });
  };
}

async function start() {
  if (mode === "local") {
    const response = await fetch("/gallery.html");
    if (!response.ok) throw new Error("The Gallery view could not load.");
    const template = document.createElement("template");
    template.innerHTML = await response.text();
    document.getElementById("gallery-mount").append(template.content);
  }
  const connect = createSurface();
  const { default: initialize, BrowserGallery } = await import("/pkg/ui_gallery.js");
  await initialize();
  const depth = document.querySelector('meta[name="gallery-folder-depth"]')?.content;
  connect(await BrowserGallery.start(gallery, depth === undefined ? undefined : Number(depth)));
}

start().catch(showError);
