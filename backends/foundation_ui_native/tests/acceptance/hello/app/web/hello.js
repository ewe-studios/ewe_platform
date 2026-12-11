const { createApp } = globalThis.FoundationUiBootstrap;

const mount = document.querySelector("#application");
const app = createApp({ mount, view: "hello", transport: false });
await app.boot();
mount.dataset.ready = "true";
