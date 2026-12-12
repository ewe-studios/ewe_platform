const { createApp } = globalThis.FoundationUiBootstrap;

const mount = document.querySelector("#application");
const errors = globalThis.__greetingErrors = [];
const app = createApp({
  mount,
  view: "greeting",
  transport: { http: "/action" },
  onError: error => errors.push(
    String(error?.code ?? "") + ": " + String(error?.detail ?? error?.message ?? error)),
});
try {
  await app.boot();
  mount.dataset.ready = "true";
} catch (error) {
  errors.push("boot: " + String(error?.message ?? error));
  throw error;
}
