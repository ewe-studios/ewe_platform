import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

export async function runChromium(url, profile) {
  const chrome = process.env.CHROMIUM_BIN ?? (process.platform === "darwin"
    ? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
    : "chromium");
  const browser = spawn(chrome, [
    "--headless", "--disable-background-networking", "--no-first-run",
    "--remote-debugging-port=0", "--user-data-dir=" + profile, url,
  ], { stdio: "ignore" });
  const exited = new Promise((resolve) => {
    browser.once("error", resolve);
    browser.once("exit", resolve);
  });
  let socket;
  try {
    const port = await devToolsPort(profile, exited);
    const tabs = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
    const page = tabs.find((tab) => tab.type === "page" && tab.url === url);
    assert.ok(page, "Chromium must open the fixture page");
    socket = new WebSocket(page.webSocketDebuggerUrl);
    await once(socket, "open", { signal: AbortSignal.timeout(10_000) });
    const result = await browserResult(socket);
    assert.match(result, /test result: ok\. 8 passed; 0 failed/);
    return result;
  } finally {
    socket?.close();
    browser.kill();
    await exited;
  }
}

async function devToolsPort(profile, exited) {
  for (let attempt = 0; attempt < 80; attempt++) {
    const portFile = await readFile(join(profile, "DevToolsActivePort"), "utf8").catch((error) => {
      if (error.code !== "ENOENT") throw error;
    });
    if (portFile) return portFile.split("\n")[0];
    const stopped = await Promise.race([exited.then(() => true), delay(250, false)]);
    assert.ok(!stopped, "Chromium exited before it started DevTools");
  }
  throw Error("Chromium did not start DevTools");
}

async function browserResult(socket) {
  const expression = 'document.getElementById("output")?.textContent';
  for (let id = 1; id <= 360; id++) {
    const answer = once(socket, "message", { signal: AbortSignal.timeout(5_000) });
    socket.send(JSON.stringify({
      id, method: "Runtime.evaluate", params: { expression, returnByValue: true },
    }));
    const [event] = await answer;
    const reply = JSON.parse(event.data);
    const output = reply.result?.result?.value;
    if (output?.includes("test result:") || output?.includes("runner error:")) return output;
    await delay(250);
  }
  throw Error("Chromium did not finish the browser test suite");
}
