#!/usr/bin/env node
// Read-only health check for the ui_todo verification instance.
// Node 24 built-ins only. It starts one server, probes two routes and stops the server.
import { spawn } from "node:child_process";
import { access, mkdtemp, rm } from "node:fs/promises";
import { constants } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { tmpdir } from "node:os";
import { setTimeout as delay } from "node:timers/promises";

const binary = process.env.EWE_TODO_BIN ?? "/Volumes/Outside/cargo-target/uat/ui_todo";
const chrome = process.env.EWE_CHROME ?? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const assets = resolve(dirname(binary), "public", "ui_todo");

const report = { ok: true, binary, chrome, assets, checks: [] };

function check(name, ok, detail) {
  report.checks.push({ name, ok, detail });
  if (!ok) report.ok = false;
}

async function exists(path, mode) {
  try {
    await access(path, mode);
    return true;
  } catch {
    return false;
  }
}

function stop(child) {
  if (!child || child.exitCode !== null || child.signalCode !== null) return Promise.resolve();
  return new Promise(resolve => {
    child.once("exit", resolve);
    child.kill("SIGTERM");
  });
}

async function waitFor(read, timeoutMs, label) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    const value = await read();
    if (value) return value;
    await delay(50);
  }
  throw new Error("timed out waiting for " + label);
}

async function main() {
  check("binary exists", await exists(binary, constants.X_OK), binary);
  check("assets exist", await exists(join(assets, "index.html"), constants.R_OK), assets);
  check("chrome exists", await exists(chrome, constants.X_OK), chrome);

  if (!report.ok) {
    console.log(JSON.stringify(report, null, 2));
    process.exit(1);
  }

  const scratch = await mkdtemp(join(tmpdir(), "verify-ui-todo-doctor-"));
  let server;
  try {
    server = spawn(binary, ["127.0.0.1:0", "--store", join(scratch, "todo.sqlite3")], {
      stdio: ["ignore", "pipe", "pipe"],
    });
    let log = "";
    server.stdout.on("data", chunk => { log += chunk; });
    server.stderr.on("data", chunk => { log += chunk; });
    const ready = /^Open (http:\/\/127\.0\.0\.1:\d+)\/$/m;
    const url = await waitFor(() => ready.exec(log)?.[1], 20000, "server ready line");
    check("server ready", true, url);

    const root = await fetch(url, { redirect: "manual" });
    const rootType = root.headers.get("content-type") ?? "";
    check("root status", root.status === 200, String(root.status));
    check("root media", rootType.startsWith("text/html"), rootType);
    await root.body?.cancel();

    const count = await fetch(new URL("open-count", url));
    const countType = count.headers.get("content-type") ?? "";
    const bytes = Buffer.from(await count.arrayBuffer());
    const magic = bytes.subarray(0, 4).toString("latin1");
    check("count status", count.status === 200, String(count.status));
    check("count media", countType.includes("application/vnd.ewe.frame"), countType);
    check("count frame", magic === "EWF1", magic);

    report.url = url;
  } catch (error) {
    check("server run", false, String(error));
  } finally {
    await stop(server);
    await rm(scratch, { recursive: true, force: true, maxRetries: 5 });
  }

  console.log(JSON.stringify(report, null, 2));
  process.exit(report.ok ? 0 : 1);
}

main().catch(error => {
  report.ok = false;
  report.error = String(error);
  console.log(JSON.stringify(report, null, 2));
  process.exit(1);
});
