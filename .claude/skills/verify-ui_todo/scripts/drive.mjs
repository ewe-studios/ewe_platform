#!/usr/bin/env node
// Drive the ui_todo web example in headless Chrome and capture proof.
// Node 24 built-ins only. It starts its own server, Chrome and store, then stops them.
import { spawn } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as delay } from "node:timers/promises";

const skillDir = dirname(dirname(fileURLToPath(import.meta.url)));
const repoRoot = resolve(skillDir, "../../..");
const defaultBinary = "/Volumes/Outside/cargo-target/uat/ui_todo";
const defaultChrome = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";

// Stable handle for one row, found by its title text.
const ROW = title =>
  `[...document.querySelectorAll(".ewe-checklist-row")].find(item => item.querySelector(".ewe-text")?.textContent === ${JSON.stringify(title)})`;

async function waitFor(read, timeoutMs, label) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    const value = await read();
    if (value) return value;
    await delay(50);
  }
  throw new Error("timed out waiting for " + label);
}

function stop(child) {
  if (!child || child.exitCode !== null || child.signalCode !== null) return Promise.resolve();
  return new Promise(resolveExit => {
    const timer = setTimeout(() => { child.kill("SIGKILL"); }, 5000);
    child.once("exit", () => { clearTimeout(timer); resolveExit(); });
    child.kill("SIGTERM");
  });
}

async function startServer(binary, store) {
  const child = spawn(binary, ["127.0.0.1:0", "--store", store], {
    stdio: ["ignore", "pipe", "pipe"],
  });
  let log = "";
  child.stdout.on("data", chunk => { log += chunk; });
  child.stderr.on("data", chunk => { log += chunk; });
  const ready = /^Open (http:\/\/127\.0\.0\.1:\d+)\/$/m;
  const url = await waitFor(() => ready.exec(log)?.[1], 20000, "server ready line");
  return { child, url, log: () => log };
}

async function openBrowser(chrome, profile) {
  const child = spawn(chrome, [
    "--headless=new", "--remote-debugging-port=0", "--user-data-dir=" + profile,
    "--enable-gpu", "--enable-unsafe-webgpu",
    "--disable-background-timer-throttling", "--disable-renderer-backgrounding",
    "--disable-backgrounding-occluded-windows", "--disable-background-networking",
    "--disable-component-update", "--no-first-run", "about:blank",
  ], { stdio: ["ignore", "ignore", "pipe"] });
  let stderr = "";
  child.stderr.on("data", chunk => { stderr += chunk; });

  const endpoint = await waitFor(async () => {
    try {
      return (await readFile(join(profile, "DevToolsActivePort"), "utf8")).trim().split("\n");
    } catch (error) {
      if (error.code !== "ENOENT") throw error;
      return null;
    }
  }, 20000, "Chrome DevTools endpoint");

  const socket = new WebSocket(`ws://127.0.0.1:${endpoint[0]}${endpoint[1]}`);
  await new Promise((resolveOpen, reject) => {
    socket.addEventListener("open", resolveOpen, { once: true });
    socket.addEventListener("error", reject, { once: true });
  });

  let seq = 0;
  const pending = new Map();
  socket.addEventListener("message", event => {
    const message = JSON.parse(event.data);
    const call = pending.get(message.id);
    if (!call) return;
    pending.delete(message.id);
    if (message.error) call.reject(new Error(JSON.stringify(message.error)));
    else call.resolve(message.result);
  });
  const call = (method, params = {}, sessionId) => new Promise((resolveCall, reject) => {
    const id = ++seq;
    pending.set(id, { resolve: resolveCall, reject });
    const message = { id, method, params };
    if (sessionId) message.sessionId = sessionId;
    socket.send(JSON.stringify(message));
  });

  return {
    call,
    stderr: () => stderr,
    async close() {
      try { socket.close(); } catch {}
      await stop(child);
    },
  };
}

async function openPage(browser, url, evidence) {
  const { targetId } = await browser.call("Target.createTarget", { url: "about:blank" });
  const { sessionId } = await browser.call("Target.attachToTarget", { targetId, flatten: true });
  const call = (method, params) => browser.call(method, params, sessionId);
  await call("Page.enable");
  await call("Network.enable");
  const navigation = await call("Page.navigate", { url });
  if (navigation.errorText) throw new Error(navigation.errorText);

  const page = {
    async evaluate(expression) {
      const outcome = await call("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
      if (outcome.exceptionDetails) {
        throw new Error(outcome.exceptionDetails.exception?.description ?? outcome.exceptionDetails.text);
      }
      return outcome.result.value;
    },
    async waitFor(expression, label, timeoutMs = 20000) {
      await waitFor(() => page.evaluate(expression), timeoutMs, label);
    },
    async screenshot(name) {
      const { data } = await call("Page.captureScreenshot", { format: "png" });
      await writeFile(join(evidence, name + ".png"), Buffer.from(data, "base64"));
    },
    async close() {
      await browser.call("Target.closeTarget", { targetId });
    },
  };
  await page.waitFor("window.todoReady === true", "window.todoReady");
  return page;
}

async function text(page, selector) {
  return page.evaluate(`document.querySelector(${JSON.stringify(selector)})?.textContent ?? ""`);
}

async function openCount(page) {
  return (await text(page, "#open-count")).trim();
}

async function addTodo(page, title) {
  await page.evaluate(`[...document.querySelectorAll("button")].find(item => item.getAttribute("primal:onclick") === "host:open_add_dialog").click()`);
  await page.waitFor(`!!document.querySelector("dialog:modal input")`, "add dialog");
  await page.evaluate(`(() => {
    const input = document.querySelector("dialog:modal input");
    input.value = ${JSON.stringify(title)};
    input.dispatchEvent(new Event("input", { bubbles: true }));
    document.querySelector("dialog:modal .ewe-submit-button").click();
  })()`);
  // The confirmed row has no pending pulse class.
  await page.waitFor(`(() => {
    const row = ${ROW(title)};
    return !!row && row.getAttribute("class")?.includes("animate-pulse") !== true;
  })()`, "confirmed row " + title);
}

async function clickRowAction(page, title, action) {
  await page.evaluate(`(() => {
    const row = ${ROW(title)};
    if (!row) throw new Error("row not found: " + ${JSON.stringify(title)});
    const button = [...row.querySelectorAll("button")].find(item => item.getAttribute("primal:onclick") === ${JSON.stringify(action)});
    if (!button) throw new Error("action not found: " + ${JSON.stringify(action)});
    button.click();
  })()`);
}

function rowButtonText(title, action, expected) {
  return `(() => {
    const row = ${ROW(title)};
    const button = row && [...row.querySelectorAll("button")].find(item => item.getAttribute("primal:onclick") === ${JSON.stringify(action)});
    return button?.textContent.trim() === ${JSON.stringify(expected)};
  })()`;
}

async function pageFilter(page, label) {
  await page.evaluate(`[...document.querySelectorAll("#todo-filter button")].find(item => item.textContent.trim() === ${JSON.stringify(label)}).click()`);
}

async function searchFor(page, query) {
  await page.evaluate(`(() => {
    const input = document.querySelector("#todo-search");
    input.value = ${JSON.stringify(query)};
    input.dispatchEvent(new Event("input", { bubbles: true }));
    input.dispatchEvent(new Event("change", { bubbles: true }));
  })()`);
}

async function storeCounts(storePath) {
  try {
    const { DatabaseSync } = await import("node:sqlite");
    const db = new DatabaseSync(storePath, { readOnly: true });
    try {
      const tables = db.prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'").all();
      const counts = {};
      for (const { name } of tables) {
        const escaped = name.replaceAll('"', '""');
        counts[name] = db.prepare(`SELECT COUNT(*) AS n FROM "${escaped}"`).get().n;
      }
      return { ok: true, counts };
    } finally {
      db.close();
    }
  } catch (error) {
    return { ok: false, error: String(error) };
  }
}

async function restart(state, expectedTitle) {
  await state.page.close();
  state.logs.push(state.server.log());
  await stop(state.server.child);
  state.server = await startServer(state.binary, state.store);
  state.record.instances.push({ feature: "restart", url: state.server.url, store: state.store });
  state.page = await openPage(state.browser, state.server.url, state.evidence);
  await state.page.waitFor(
    `document.querySelector("#page").innerText.includes(${JSON.stringify(expectedTitle)})`,
    "persisted row " + expectedTitle,
  );
}

async function featureAdd(state) {
  await addTodo(state.page, "Verify add");
  await state.page.screenshot("add-1-confirmed");
  const count = await openCount(state.page);
  const notification = await text(state.page, "#notification");
  state.record.steps.push({ name: "add", count, notification, store: await storeCounts(state.store) });
  await restart(state, "Verify add");
  await state.page.screenshot("add-2-persisted");
  state.record.steps.push({ name: "add-persist", count: await openCount(state.page) });
}

async function featureComplete(state) {
  await addTodo(state.page, "Complete me");
  await clickRowAction(state.page, "Complete me", "server:toggle_todo");
  await state.page.waitFor(rowButtonText("Complete me", "server:toggle_todo", "Reopen"), "completed row");
  await state.page.waitFor(`document.querySelector("#open-count")?.textContent.trim() === "0 open todos"`, "zero open count");
  await state.page.screenshot("complete-1-done");
  state.record.steps.push({ name: "complete", count: await openCount(state.page), store: await storeCounts(state.store) });
  await clickRowAction(state.page, "Complete me", "server:toggle_todo");
  await state.page.waitFor(rowButtonText("Complete me", "server:toggle_todo", "Complete"), "reopened row");
  state.record.steps.push({ name: "reopen", count: await openCount(state.page), store: await storeCounts(state.store) });
}

async function featureDelete(state) {
  await addTodo(state.page, "Delete me");
  await clickRowAction(state.page, "Delete me", "host:open_delete_dialog");
  await state.page.waitFor(`!!document.querySelector("dialog:modal")`, "delete dialog");
  await state.page.evaluate(`[...document.querySelectorAll("dialog:modal button")].find(item => item.getAttribute("primal:onclick") === "host:submit_delete").click()`);
  await state.page.waitFor(`!(${ROW("Delete me")})`, "deleted row");
  await state.page.screenshot("delete-1-removed");
  state.record.steps.push({ name: "delete", count: await openCount(state.page), store: await storeCounts(state.store) });
}

async function featureFilterSearch(state) {
  await addTodo(state.page, "Keep me");
  await addTodo(state.page, "Finish me");
  await clickRowAction(state.page, "Finish me", "server:toggle_todo");
  await state.page.waitFor(rowButtonText("Finish me", "server:toggle_todo", "Reopen"), "finished row");

  await pageFilter(state.page, "Done");
  await state.page.waitFor(`document.querySelector("#page").innerText.includes("Finish me") && !document.querySelector("#page").innerText.includes("Keep me")`, "Done filter");
  await state.page.screenshot("filter-1-done");

  await pageFilter(state.page, "Open");
  await state.page.waitFor(`document.querySelector("#page").innerText.includes("Keep me") && !document.querySelector("#page").innerText.includes("Finish me")`, "Open filter");

  await pageFilter(state.page, "All");
  await state.page.waitFor(`document.querySelector("#page").innerText.includes("Keep me") && document.querySelector("#page").innerText.includes("Finish me")`, "All filter");

  await searchFor(state.page, "Keep");
  await state.page.waitFor(`document.querySelector("#page").innerText.includes("Keep me") && !document.querySelector("#page").innerText.includes("Finish me")`, "search match");
  await state.page.screenshot("search-1-match");

  await searchFor(state.page, "");
  await state.page.waitFor(`document.querySelector("#page").innerText.includes("Keep me") && document.querySelector("#page").innerText.includes("Finish me")`, "search cleared");
  state.record.steps.push({ name: "filter-search", count: await openCount(state.page) });
}

async function featureLive(state) {
  const second = await openPage(state.browser, state.server.url, state.evidence);
  try {
    await addTodo(state.page, "Live item");
    await second.waitFor(`document.querySelector("#page").innerText.includes("Live item")`, "second tab row");
    const firstCount = await openCount(state.page);
    await second.waitFor(`document.querySelector("#open-count")?.textContent.trim() === ${JSON.stringify(firstCount)}`, "second tab count");
    await second.screenshot("live-1-second-tab");
    state.record.steps.push({ name: "live", count: firstCount, secondCount: await openCount(second) });
  } finally {
    await second.close();
  }
}

const features = {
  add: ["add", featureAdd],
  complete: ["complete", featureComplete],
  delete: ["delete", featureDelete],
  filter: ["filter-search", featureFilterSearch],
  search: ["filter-search", featureFilterSearch],
  live: ["live", featureLive],
};

async function runIsolated(state, name, fn) {
  state.store = join(state.scratch, name.replace(/[^a-z0-9-]/gi, "-") + ".sqlite3");
  state.server = await startServer(state.binary, state.store);
  state.record.instances.push({ feature: name, url: state.server.url, store: state.store });
  try {
    state.page = await openPage(state.browser, state.server.url, state.evidence);
    await fn(state);
  } finally {
    if (state.page) await state.page.close().catch(() => {});
    if (state.server) {
      state.logs.push(state.server.log());
      await stop(state.server.child);
    }
    state.page = null;
    state.server = null;
  }
}

async function dispatch(state, feature) {
  if (feature === "all") {
    for (const name of ["add", "complete", "delete", "filter", "live"]) {
      const [label, fn] = features[name];
      await runIsolated(state, label + "-" + name, fn);
    }
    return;
  }
  const entry = features[feature];
  if (!entry) throw new Error("unknown feature: " + feature);
  await runIsolated(state, entry[0], entry[1]);
}

function parseOptions(args) {
  const options = { feature: "all" };
  for (let index = 0; index < args.length; index++) {
    const key = args[index];
    if (key === "--feature") options.feature = args[++index];
    else if (key === "--binary") options.binary = args[++index];
    else if (key === "--chrome") options.chrome = args[++index];
    else if (key === "--evidence") options.evidence = args[++index];
    else throw new Error("unknown option: " + key);
  }
  if (!["all", ...Object.keys(features)].includes(options.feature)) {
    throw new Error("unknown feature: " + options.feature);
  }
  return options;
}

async function main() {
  const options = parseOptions(process.argv.slice(2));
  const binary = options.binary ?? process.env.EWE_TODO_BIN ?? defaultBinary;
  const chrome = options.chrome ?? process.env.EWE_CHROME ?? defaultChrome;
  const stamp = new Date().toISOString().replace(/[:.]/g, "-");
  const evidence = resolve(options.evidence ?? join(repoRoot, ".verify", "ui_todo", stamp));
  await mkdir(evidence, { recursive: true });
  const scratch = await mkdtemp(join(tmpdir(), "verify-ui-todo-"));

  const state = {
    binary, chrome, scratch, store: null, server: null, browser: null, page: null,
    evidence, logs: [],
    record: { startedAt: new Date().toISOString(), options, binary, chrome, evidence, instances: [], steps: [] },
  };

  let exitCode = 0;
  try {
    state.browser = await openBrowser(chrome, join(scratch, "chrome"));
    await dispatch(state, options.feature);
  } catch (error) {
    state.record.error = String(error);
    exitCode = 1;
  } finally {
    if (state.page) await state.page.close().catch(() => {});
    if (state.browser) await state.browser.close().catch(() => {});
    if (state.server) {
      state.logs.push(state.server.log());
      await stop(state.server.child);
    }
    state.record.finishedAt = new Date().toISOString();
    await writeFile(join(evidence, "server.log"), state.logs.join("\n---\n"));
    await writeFile(join(evidence, "evidence.json"), JSON.stringify(state.record, null, 2));
    await rm(scratch, { recursive: true, force: true, maxRetries: 5 });
    console.log(JSON.stringify({ ok: exitCode === 0, evidence, error: state.record.error }, null, 2));
  }
  process.exit(exitCode);
}

main().catch(error => {
  console.error(String(error));
  process.exit(1);
});
