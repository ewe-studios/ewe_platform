import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const artifacts = fileURLToPath(new URL("../../../../.gallery-acceptance.local/browser/", import.meta.url));
const page = new URL(process.argv[2] ?? new URL("../../web/index.html", import.meta.url));
const chrome = process.env.GALLERY_CHROMIUM ??
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
await mkdir(artifacts, { recursive: true });

async function waitFor(operation, description, milliseconds = 12000) {
  const deadline = Date.now() + milliseconds;
  while (Date.now() < deadline) {
    const value = await operation();
    if (value) return value;
    await sleep(50);
  }
  throw new Error(description);
}

async function chromium(run) {
  const profile = await mkdtemp(join(artifacts, "startup-"));
  const process = spawn(chrome, [
    "--headless", "--no-first-run", "--disable-extensions", "--disable-background-networking",
    "--disable-features=DeviceBoundSessions", "--remote-debugging-port=0",
    "--user-data-dir=" + profile, "about:blank",
  ], { stdio: "ignore" });
  const exit = once(process, "exit");
  let socket;
  try {
    const port = await waitFor(async () => {
      try { return (await readFile(join(profile, "DevToolsActivePort"), "utf8")).split("\n")[0]; }
      catch (error) { if (error.code !== "ENOENT") throw error; return null; }
    }, "Chromium did not expose its test endpoint.");
    const [{ webSocketDebuggerUrl }] = await fetch(`http://127.0.0.1:${port}/json/list`)
      .then((response) => response.json());
    socket = new WebSocket(webSocketDebuggerUrl);
    await once(socket, "open");
    let sequence = 0;
    const calls = new Map();
    const events = new Map();
    const requests = [];
    socket.addEventListener("message", ({ data }) => {
      const { method, params } = JSON.parse(data);
      if (method === "Network.requestWillBeSent") requests.push(params.request);
      const receive = events.get(method);
      if (receive) {
        events.delete(method);
        receive(params);
      }
    });
    socket.addEventListener("message", ({ data }) => {
      const { id, result, error } = JSON.parse(data);
      const call = calls.get(id);
      if (!call) return;
      calls.delete(id);
      clearTimeout(call.timeout);
      if (error) call.reject(new Error(error.message));
      else call.resolve(result);
    });

    function command(method, params = {}) {
      const id = ++sequence;
      return new Promise((resolve, reject) => {
        const timeout = setTimeout(() => {
          calls.delete(id);
          reject(new Error(`Chromium command timed out: ${method}`));
        }, 15000);
        calls.set(id, { resolve, reject, timeout });
        socket.send(JSON.stringify({ id, method, params }));
      });
    }

    async function evaluate(expression) {
      const outcome = await command("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
      if (outcome.exceptionDetails) {
        throw new Error(outcome.exceptionDetails.exception?.description ?? outcome.exceptionDetails.text);
      }
      return outcome.result.value;
    }

    async function open(url) {
      const navigation = await command("Page.navigate", { url: url.href });
      if (navigation.errorText) throw new Error(navigation.errorText);
      await waitFor(() => evaluate(`location.href === ${JSON.stringify(url.href)} && document.readyState === "complete"`),
        `Chromium did not open ${url.href}`);
    }

    async function click(selector) {
      const point = await evaluate(`(() => {
        const rect = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect();
        return { x: rect.x + rect.width / 2, y: rect.y + rect.height / 2 };
      })()`);
      await command("Input.dispatchMouseEvent", { type: "mousePressed", ...point, button: "left", clickCount: 1 });
      await command("Input.dispatchMouseEvent", { type: "mouseReleased", ...point, button: "left", clickCount: 1 });
    }

    async function pick(files) {
      await command("Page.setInterceptFileChooserDialog", { enabled: true });
      const chosen = new Promise((resolve, reject) => {
        const timeout = setTimeout(() => reject(new Error("The File picker did not open.")), 5000);
        events.set("Page.fileChooserOpened", (result) => {
          clearTimeout(timeout);
          resolve(result);
        });
      });
      await click("#file");
      await click("#add-images");
      const { backendNodeId, mode } = await chosen;
      assert.equal(mode, "selectMultiple");
      await command("DOM.setFileInputFiles", { backendNodeId, files });
      await command("Page.setInterceptFileChooserDialog", { enabled: false });
    }

    async function capture(name) {
      const { data } = await command("Page.captureScreenshot", { format: "png" });
      await writeFile(join(artifacts, name), Buffer.from(data, "base64"));
    }

    await command("Emulation.setDeviceMetricsOverride", { width: 1440, height: 960, deviceScaleFactor: 1, mobile: false });
    await command("Page.enable");
    await command("DOM.enable");
    await command("Network.enable");
    await run({ open, evaluate, capture, click, pick, requests });
  } finally {
    socket?.close();
    process.kill();
    await exit;
    await rm(profile, { recursive: true });
  }
}

if (process.argv[3] === "--platform") {
  await chromium(async ({ open, evaluate }) => {
    await open(page);
    assert(await evaluate("crossOriginIsolated"));
    const sql = (request) => evaluate(`import("/platform.js").then((platform) =>
      platform.sqliteOperation(${JSON.stringify(JSON.stringify(request))})).then(JSON.parse)`);
    await sql({ operation: "batch", sql: "CREATE TABLE example (id INTEGER PRIMARY KEY, value TEXT)" });
    const value = { kind: "text", value: "private gallery" };
    const id = { kind: "integer", value: "9223372036854775806" };
    await sql({ operation: "execute", sql: "INSERT INTO example VALUES(?,?)", params: [id, value] });
    await assert.rejects(sql({
      operation: "transaction",
      statements: [
        ["INSERT INTO example VALUES(?,?)", [{ kind: "integer", value: "7" }, value]],
        ["INSERT INTO example VALUES(?,?)", [id, value]],
      ],
    }));
    await open(page);
    assert.deepEqual(await sql({ operation: "query", sql: "SELECT id, value FROM example", params: [] }),
      [[["id", id], ["value", value]]]);
    console.log("Chromium reopens SQLite in private file storage and rolls back failed batches.");
  });
} else {
  for (const mode of ["local", "remote"]) {
    const url = new URL(page);
    url.searchParams.set("mode", mode);
    url.searchParams.set("picker", "input");
    await chromium(async ({ open, evaluate, capture, click, pick, requests }) => {
      await open(url);
      await waitFor(() => evaluate(`document.querySelector("#startup-error:not([hidden])")?.textContent ||
        Boolean(document.querySelector("#gallery[data-ready=true]"))`),
      `The ${mode} gallery must render.`).then((result) => assert.equal(result, true));
      assert.equal(await evaluate("document.getElementById('gallery').dataset.mode"), mode);
      assert(await evaluate("Boolean(document.querySelector('#stage'))"));
      await evaluate("Promise.all([...document.images].map((image) => image.decode()))");
      await capture(`startup-${mode}.png`);
      console.log(`Chromium opens the ${mode} Gallery.`);
      if (process.argv[3] === "--motion") {
        await waitFor(() => evaluate("Boolean(document.querySelector('#next:not([disabled])'))"),
          "The Server snapshot needs at least two available images.");
        await evaluate("document.querySelector('.slide .photo').decode()");
        await capture(`slide-before-${mode}.png`);
        await click("#next");
        const inMotion = await evaluate(`new Promise((resolve) => {
          const deadline = performance.now() + 2000;
          function sample() {
            const slides = [...document.querySelectorAll('.slide')];
            const animations = slides.flatMap((slide) => slide.getAnimations());
            if (slides.length === 2 && animations.length === 2) {
              for (const animation of animations) {
                animation.pause();
                animation.currentTime = 85;
              }
              resolve(true);
            } else if (performance.now() < deadline) requestAnimationFrame(sample);
            else resolve(false);
          }
          requestAnimationFrame(sample);
        })`);
        assert(inMotion, "Chromium should show both images during the slide.");
        await capture(`slide-during-${mode}.png`);
        await evaluate("document.querySelectorAll('.slide').forEach((slide) => slide.getAnimations().forEach((animation) => animation.play()))");
        await waitFor(() => evaluate("document.querySelectorAll('.slide').length === 1"),
          "The slide should finish with one current image.");
        await evaluate("document.querySelector('.slide .photo').decode()");
        await capture(`slide-after-${mode}.png`);
      }
      if (process.argv[3] === "--missing-local") {
        const source = fileURLToPath(new URL(
          "../../../../.workbenches/ewe_desktop_ui/stories/03-browse-image-gallery/design/forest.jpg", import.meta.url));
        const folder = await mkdtemp(join(artifacts, "missing-local-"));
        try {
          const files = await Promise.all(Array.from({ length: 6 }, async (_, index) => {
            const destination = join(folder, `forest-${index}.jpg`);
            await copyFile(source, destination);
            return destination;
          }));
          await pick(files);
          await waitFor(() => evaluate("document.querySelectorAll('.thumbnail[data-origin=local]').length === 6"),
            "Chromium should show all imported thumbnails.");
          const { selected, missing } = await evaluate(`({
            selected: document.querySelector(".thumbnail[aria-current=true]").dataset.image,
            missing: Array.from(document.querySelectorAll(".thumbnail")).at(-1).dataset.image,
          })`);
          assert.notEqual(selected, missing);
          await evaluate(`new Promise((resolve, reject) => {
            const source = indexedDB.open("ewe-gallery-handles", 1);
            source.onerror = () => reject(source.error);
            source.onsuccess = () => {
              const database = source.result;
              const write = database.transaction("files", "readwrite");
              write.objectStore("files").delete(${JSON.stringify(missing)});
              write.oncomplete = () => { database.close(); resolve(true); };
              write.onabort = () => { database.close(); reject(write.error); };
            };
          })`);
          await open(url);
          await waitFor(() => evaluate(`document.getElementById("photo-count").textContent === "1 of 5"
            && document.querySelectorAll(".thumbnail[data-origin=local]").length === 5
            && ![...document.querySelectorAll(".thumbnail")].some((item) => item.dataset.image === ${JSON.stringify(missing)})`),
          "The renderer must remove an unavailable thumbnail outside the validation window.");
          assert.equal(await evaluate("document.querySelector('.thumbnail[aria-current=true]').dataset.image"), selected);
          console.log(`Chromium reports a missing distant Local image in ${mode} mode and preserves selection.`);
        } finally {
          await rm(folder, { recursive: true });
        }
      }
      if (process.argv[3] === "--files") {
        const photo = fileURLToPath(new URL(
          "../../../../.workbenches/ewe_desktop_ui/stories/03-browse-image-gallery/design/forest.jpg", import.meta.url));
        await pick([photo]);
        const loaded = () => evaluate(`Boolean(document.querySelector(".slide:not([aria-hidden=true])[data-origin=local] .photo[src^='blob:']"))`);
        await waitFor(loaded, "The actual file picker should add a private local image.");
        await open(url);
        await waitFor(loaded, "The local private image should remain available on reopen.");
        const leaked = requests.filter(({ url, method, postData }) =>
          /^https?:/.test(url) && (method !== "GET" || postData || url.includes("forest.jpg")));
        assert.deepEqual(leaked, []);
        await evaluate("Promise.all([...document.images].map((image) => image.decode()))");
        await capture(`private-file-${mode}.png`);
        console.log(`Chromium imports and reopens the private file in ${mode} mode without a network upload.`);
      }
    });
  }
}
