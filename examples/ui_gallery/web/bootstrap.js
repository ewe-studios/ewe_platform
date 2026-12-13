const mount = document.querySelector("#application");

function report(error) {
  mount.dataset.error = String(error?.detail ?? error?.message ?? error?.code ?? error);
  console.error(error);
}

async function boot() {
  const { createApp } = globalThis.FoundationUiBootstrap;
  const { WasmLoader } = globalThis.FoundationWasmRuntime;
  const bindings = await import("/app/bindings.js");
  const query = new URLSearchParams(location.search);
  const remote = query.get("mode") === "remote";
  const moduleLoader = new WasmLoader();
  let effects;
  const app = createApp({
    mount,
    view: "gallery",
    moduleLoader,
    moduleUrl: "/app/gallery.wasm",
    start: "init_gallery_host",
    bindings: {
      importName: bindings.importName,
      createBindings() {
        effects = bindings.createBindings();
        moduleLoader.environment["./platform.js"] = effects.galleryPlatform;
        return effects;
      },
    },
    transport: false,
    initialRoute: remote ? location.pathname + location.search : undefined,
    onError: report,
  });
  const manager = await app.boot();
  const update = () => manager.trigger("host:gallery_draw", mount);
  let frame = Promise.resolve();
  let ready = false;
  let pending = false;
  function refreshView() {
    if (!ready) {
      pending = true;
      return;
    }
    frame = frame.then(update, update);
  }
  document.addEventListener("gallery-state", refreshView);
  mount.addEventListener("click", (event) => {
    const control = event.target.closest("#add-images,#add-folder");
    if (!control) return;
    effects.begin_gallery_picker(control.id === "add-folder", query.get("picker") === "input");
  }, { capture: true });
  await manager.trigger("host:gallery_open", mount);
  ready = true;
  if (pending) refreshView();
  await frame;
  mount.dataset.galleryMode = remote ? "remote" : "local";
  mount.dataset.ready = "true";
  window.addEventListener("pagehide", (event) => {
    if (!event.persisted) void app.close();
  });
}

await boot().catch(report);
