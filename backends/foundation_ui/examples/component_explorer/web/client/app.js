import { moduleUrl } from "./ewe-app-config.js";
import { WasmLoader } from "./foundation-wasm.js";
import { createApp } from "./foundation-ui-actions.js";
import { createBindings, importName } from "./bindings/ewe_browser_app_bg.js";

const mount = document.getElementById("application");
const startup = document.querySelector("[data-foundation-startup]");

const toSlug = (key) =>
  key
    .replace(/([A-Z])/g, (_, ch, index) => (index > 0 ? "-" : "") + ch.toLowerCase())
    .toLowerCase();

function installExplorerUrlSync(manager) {
  const activeComponentKey = () => {
    if (!mount.querySelector("#component-catalog")) return undefined;
    const section = mount.querySelector("#component-section");
    if (!section || section.hidden) return null;
    if (!mount.querySelector("#panel-detail-layout")) return null;
    const item = mount.querySelector(
      '#panel-side button[id^="panel-cat-item-"][aria-pressed="true"]'
    );
    if (item) return item.id.slice("panel-cat-item-".length);
    const row = mount.querySelector(
      '#panel-side button[id^="panel-side-"][aria-pressed="true"]'
    );
    return row ? row.id.slice("panel-side-".length) : undefined;
  };
  let syncingHistory = false;
  const syncUrlFromDom = () => {
    if (syncingHistory) return;
    const key = activeComponentKey();
    if (key === undefined) return;
    const target = key ? `/components/${toSlug(key)}` : "/";
    if (window.location.pathname !== target) {
      window.history.pushState({ component: key }, "", target);
    }
  };
  const triggerControl = async (button) => {
    const ref = button?.getAttribute("primal:onclick");
    if (!ref) return false;
    await manager.trigger(ref, button, { type: "click" }, "click");
    manager.deps.frames.flush();
    return true;
  };
  const findComponentButton = (slug, panelOpen) => {
    const prefixes = panelOpen
      ? ["panel-side-", "panel-cat-item-"]
      : ["", "gallery-side-", "gallery-cat-item-"];
    for (const prefix of prefixes) {
      const selector = prefix
        ? `button[id^="${prefix}"]`
        : "#component-results-scroll button.gallery-link[id]";
      for (const button of mount.querySelectorAll(selector)) {
        const key = prefix ? button.id.slice(prefix.length) : button.id;
        if (toSlug(key) === slug) return button;
      }
    }
    return null;
  };
  const applyPathname = async (pathname) => {
    if (!mount.querySelector("#component-catalog")) return;
    const match = pathname.match(/^\/components\/([^/]+)\/?$/);
    const desiredSlug = match ? decodeURIComponent(match[1]).toLowerCase() : null;
    const section = mount.querySelector("#component-section");
    if (desiredSlug && section?.hidden) {
      await triggerControl(mount.querySelector("#catalog-components"));
    }
    const currentKey = activeComponentKey();
    const currentSlug = currentKey ? toSlug(currentKey) : null;
    if (currentSlug === desiredSlug) return;
    if (!desiredSlug) {
      const back = mount.querySelector("#panel-back");
      if (back) await triggerControl(back);
      return;
    }
    const panelOpen = Boolean(mount.querySelector("#panel-detail-layout"));
    const button = findComponentButton(desiredSlug, panelOpen);
    if (button) await triggerControl(button);
  };
  let historyQueue = Promise.resolve();
  const onPopState = () => {
    historyQueue = historyQueue
      .then(async () => {
        syncingHistory = true;
        try {
          await applyPathname(window.location.pathname);
        } finally {
          await Promise.resolve();
          syncingHistory = false;
        }
      })
      .catch(console.error);
  };
  window.addEventListener("popstate", onPopState);
  const observer = new MutationObserver(() => syncUrlFromDom());
  observer.observe(mount, {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: ["aria-pressed", "hidden"],
  });
  return {
    async restoreInitial() {
      syncingHistory = true;
      try {
        await applyPathname(window.location.pathname);
      } finally {
        await Promise.resolve();
        syncingHistory = false;
      }
    },
    dispose() {
      observer.disconnect();
      window.removeEventListener("popstate", onPopState);
    },
  };
}

async function start() {
  let startupError;
  const app = createApp({
    mount,
    view: "explorer",
    moduleLoader: new WasmLoader(),
    moduleUrl,
    start: "init_component_explorer",
    bindings: { createBindings, importName },
    transport: false,
    onError(error) {
      if (mount.dataset.ready === "true") console.error(error);
      else startupError ??= error;
    },
  });
  let urlSync;
  try {
    const manager = await app.boot();
    await manager.trigger("host:component_catalog", mount);
    manager.deps.frames.flush();
    urlSync = installExplorerUrlSync(manager);
    await urlSync.restoreInitial();
    if (startupError) throw startupError;
    mount.inert = false;
    mount.dataset.ready = "true";
    startup.hidden = true;
    window.addEventListener("pagehide", (event) => {
      if (!event.persisted) {
        urlSync?.dispose();
        void app.close().catch(console.error);
      }
    });
  } catch (error) {
    urlSync?.dispose();
    await app.close().catch(console.error);
    throw error;
  }
}

start().catch((error) => {
  const message = String(error?.detail ?? error?.message ?? error?.code ?? error);
  startup.querySelector("[data-foundation-loading]").hidden = true;
  startup.querySelector("[data-foundation-error-detail]").textContent = message;
  startup.querySelector("[data-foundation-failure]").hidden = false;
});
