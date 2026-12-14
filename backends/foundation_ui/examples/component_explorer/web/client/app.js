import { moduleUrl } from "./ewe-app-config.js";
import { WasmLoader } from "./foundation-wasm.js";
import { createApp } from "./foundation-ui-actions.js";
import { createBindings, importName } from "./bindings/ewe_browser_app_bg.js";

const mount = document.getElementById("application");
const startup = document.querySelector("[data-foundation-startup]");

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
  try {
    const manager = await app.boot();
    await manager.trigger("host:component_catalog", mount);
    manager.deps.frames.flush();
    if (startupError) throw startupError;
    mount.inert = false;
    mount.dataset.ready = "true";
    startup.hidden = true;
    window.addEventListener("pagehide", (event) => {
      if (!event.persisted) void app.close().catch(console.error);
    });
  } catch (error) {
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
