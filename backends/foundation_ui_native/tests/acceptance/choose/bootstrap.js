const mount = document.querySelector("#application");
const delivery = new URLSearchParams(location.search).get("delivery");
const errors = (globalThis.settingErrors = []);
const app = globalThis.FoundationUiBootstrap.createApp({
  mount,
  view: "settings",
  initialRoute: delivery === "frame" ? "/view" : undefined,
  onError(error) {
    errors.push(String(error?.detail ?? error?.message ?? error?.code ?? error));
  },
});
try {
  await app.boot();
  mount.dataset.ready = "true";
} catch (error) {
  errors.push(String(error));
  throw error;
}
