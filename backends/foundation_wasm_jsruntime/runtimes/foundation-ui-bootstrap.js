// Connect an instantiated WebAssembly app to the browser frame reader.
import { createApp } from "./foundation-ui-actions.js";
export { createApp };
import * as ui from "./foundation-wasm-ui.js";
import { installFrameRuntime } from "./foundation-ui-frames.js";

export function registerFrameApp(runtime, options = {}) {
  const frames = installFrameRuntime(ui, options);
  ui.registerWasmApp(runtime, options);
  ui.registerWebComponents();
  return frames;
}
globalThis.FoundationUiBootstrap = { createApp, registerFrameApp };

/** Open a local WebAssembly application declared by the document mount. */
async function openDocumentApp(mount) {
  const configuration = mount.dataset;
  let ready = false;
  let startupError;
  const report = (error) => {
    const message = String(error?.detail ?? error?.message ?? error?.code ?? error);
    if (!ready) startupError ??= new Error(message);
    configuration.error = message;
    console.error(error);
  };
  const binding = await import(configuration.foundationBindings);
  const window = mount.ownerDocument.defaultView;
  const app = createApp({
    mount,
    view: configuration.foundationView,
    moduleLoader: new globalThis.FoundationWasmRuntime.WasmLoader(),
    moduleUrl: configuration.foundationModule,
    start: configuration.foundationStart,
    bindings: binding,
    initialRoute: configuration.foundationInitialRoute,
    transport: false,
    onError: report,
  });
  const manager = await app.boot();
  const update = () => manager.trigger(configuration.foundationUpdate, mount);
  let render = Promise.resolve();
  let pending = false;
  function onChange() {
    if (ready) render = render.then(update).catch(report);
    else pending = true;
  }
  const event = configuration.foundationChangeEvent;
  if (event) mount.ownerDocument.addEventListener(event, onChange);
  async function close() {
    if (event) mount.ownerDocument.removeEventListener(event, onChange);
    try { await app.close(); } catch (error) { report(error); }
  }
  try {
    if (startupError) throw startupError;
    if (configuration.foundationOpen) {
      await manager.trigger(configuration.foundationOpen, mount);
      manager.deps.frames.flush();
    }
    while (pending && !startupError) {
      pending = false;
      await update();
      manager.deps.frames.flush();
    }
    if (startupError) throw startupError;
    ready = true;
    configuration.ready = "true";
    window.addEventListener("pagehide", (event) => {
      if (!event.persisted) void close();
    });
  } catch (error) {
    await close();
    throw error;
  }
}

const mount = globalThis.document?.querySelector("[data-foundation-module]");
if (mount) {
  const startup = mount.ownerDocument.querySelector("[data-foundation-startup]");
  openDocumentApp(mount).then(() => {
    mount.inert = false;
    if (startup) startup.hidden = true;
  }).catch((error) => {
    const message = String(error?.detail ?? error?.message ?? error?.code ?? error);
    mount.dataset.error = message;
    if (startup) {
      startup.querySelector("[data-foundation-loading]").hidden = true;
      startup.querySelector("[data-foundation-error-detail]").textContent = message;
      startup.querySelector("[data-foundation-failure]").hidden = false;
      mount.hidden = true;
    }
    console.error(error);
  });
}
