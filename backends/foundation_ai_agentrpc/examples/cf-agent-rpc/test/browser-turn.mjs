import assert from "node:assert/strict";
import { createPrivateKey, createPublicKey } from "node:crypto";
import { spawnSync } from "node:child_process";
import { once } from "node:events";
import { mkdtemp, readFile, realpath, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { runChromium } from "./chromium-proof.mjs";

const example = fileURLToPath(new URL("../", import.meta.url));
const templates = resolve(example, "../../../foundation_testbed/src/wasm/templates/bindgen-web");
assert.ok(process.argv[2], "Supply the browser test WebAssembly artifact.");
assert.ok(process.env.EWE_WRANGLER_BIN, "Set EWE_WRANGLER_BIN to the pinned Wrangler executable.");
const require = createRequire(await realpath(process.env.EWE_WRANGLER_BIN));
const { Miniflare, convertV4MiniflareOptions } = require("miniflare");
const stage = await mkdtemp(join(example, "build", "browser-proof-"));
const firstText = Promise.withResolvers();
let acknowledged = false;
const server = createServer(async (request, response) => {
  try {
    if (request.method === "POST" && request.url === "/first-text" && !acknowledged) {
      acknowledged = true;
      firstText.resolve();
      response.writeHead(204).end();
      return;
    }
    const name = request.url.slice(1);
    const types = { "index.html": "text/html", "run.js": "text/javascript",
      "agent.js": "text/javascript", "agent_bg.wasm": "application/wasm" };
    if (!Object.hasOwn(types, name)) {
      response.writeHead(404).end();
      return;
    }
    const body = await readFile(join(stage, name));
    response.writeHead(200, { "content-type": types[name] }).end(body);
  } catch {
    response.writeHead(500).end();
  }
});
let worker;
try {
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  const origin = `http://127.0.0.1:${server.address().port}`;
  worker = new Miniflare(workerOptions(origin, firstText.promise));
  const endpoint = await worker.ready;
  const preflight = await fetch(new URL("/ewe.agent_rpc.v1.AgentService/ChatStream", endpoint), {
    method: "OPTIONS",
    headers: {
      origin, "access-control-request-method": "POST",
      "access-control-request-headers": "authorization,content-type",
    },
  });
  assert.ok(preflight.ok, "the Worker must accept the browser preflight");
  assert.equal(preflight.headers.get("access-control-allow-origin"), origin);

  await stageBrowserFiles(endpoint.href);
  console.log(await runChromium(origin + "/index.html", join(stage, "profile")));
  assert.ok(acknowledged, "Chromium must acknowledge the first text before the provider completes");
  const db = await worker.getD1Database("AGENT_RPC_DB");
  const count = await db.prepare("SELECT COUNT(*) AS total FROM agent_rpc_instances").first();
  assert.equal(count.total, 0, "the browser must destroy the instance");
} finally {
  firstText.resolve();
  try {
    await worker?.dispose();
  } finally {
    server.close();
    await rm(stage, { recursive: true });
  }
}

function workerOptions(origin, release) {
  const modulesRoot = join(example, "build");
  const seed = Buffer.alloc(32, 7);
  const pkcs8 = Buffer.concat([Buffer.from("302e020100300506032b657004220420", "hex"), seed]);
  const privateKey = createPrivateKey({ key: pkcs8, format: "der", type: "pkcs8" });
  const { x } = createPublicKey(privateKey).export({ format: "jwk" });
  return convertV4MiniflareOptions({
    name: "browser-agent-fixture",
    host: "127.0.0.1",
    port: 0,
    compatibilityDate: "2026-05-12",
    modulesRoot,
    modules: [
      { type: "ESModule", path: join(modulesRoot, "worker/shim.mjs") },
      { type: "ESModule", path: join(modulesRoot, "index.js") },
      { type: "CompiledWasm", path: join(modulesRoot, "index_bg.wasm") },
    ],
    durableObjects: { AGENT_INSTANCES: { className: "AgentInstance", useSQLite: true } },
    d1Databases: { AGENT_RPC_DB: "browser-fixture-db" },
    r2Buckets: { AGENT_RPC_ARCHIVE: "browser-fixture-archive" },
    bindings: {
      AGENT_RPC_PUBLIC_URL: "https://agents.fixture.invalid",
      AGENT_RPC_CORS_ORIGINS: origin,
      AGENT_RPC_SECRET_PUBLIC_KEYS: JSON.stringify([
        { kid: "browser-fixture", alg: "ed25519", public_key: x },
      ]),
      AGENT_RPC_MODELS: JSON.stringify([
        { name: "fixture", provider: "openrouter", model_id: "fixture", api_key_secret: {kind:"worker_secret",name:"TEST_KEY"} },
      ]),
      AGENT_RPC_ARCHIVE_KEK: "42".repeat(32),
      TEST_KEY: "local-fixture-only",
    },
    outboundService: async (request) => {
      assert.equal(new URL(request.url).hostname, "openrouter.ai");
      const body = await request.json();
      assert.equal(body.model, "fixture");
      assert.ok(body.messages.some((message) => message.content === "Stream the fixture reply"));
      const encoder = new TextEncoder();
      const events = new ReadableStream({
        start(controller) {
          controller.enqueue(encoder.encode(delta("first part", null)));
          release.then(() => {
            controller.enqueue(encoder.encode(delta(" second part", "stop") + "data: [DONE]\n\n"));
            controller.close();
          }).catch((error) => controller.error(error));
        },
      });
      return new Response(events, { headers: { "content-type": "text/event-stream" } });
    },
  });
}

function delta(content, finish) {
  const chunk = {
    id: "browser-turn", object: "chat.completion.chunk", created: 0, model: "fixture",
    choices: [{ index: 0, delta: { role: "assistant", content }, finish_reason: finish }],
  };
  return `data: ${JSON.stringify(chunk)}\n\n`;
}

async function stageBrowserFiles(endpoint) {
  const build = spawnSync("wasm-bindgen", [
    "--target", "web", "--no-typescript", "--out-name", "agent",
    "--out-dir", stage, resolve(process.argv[2]),
  ], { stdio: "inherit" });
  assert.equal(build.status, 0, "wasm-bindgen must process the fixture binary");
  const glueFile = join(stage, "agent.js");
  const glue = await readFile(glueFile, "utf8");
  const start = "wasm.__wbindgen_start();";
  assert.ok(glue.includes(start), "test glue must expose its start call");
  // Use the same externref initialization as the testbed's bindgen harness.
  await writeFile(glueFile, glue.replace(start, [
    "const initTable = Object.values(__wbg_get_imports())",
    "  .map((module) => module && module.__wbindgen_init_externref_table).find(Boolean);",
    "if (initTable) initTable();",
  ].join("\n")));
  await writeFile(join(stage, "index.html"), await readFile(join(templates, "index.html")));
  const harness = await readFile(join(templates, "run.js"), "utf8");
  const fixture = [
    `globalThis.__EWE_AGENT_RPC_FIXTURE_URL = ${JSON.stringify(endpoint)};`,
    'globalThis.__EWE_AGENT_RPC_FIRST_TEXT = () => fetch("/first-text", { method: "POST" });',
  ].join("\n");
  await writeFile(join(stage, "run.js"), fixture + "\n" + harness
    .replace("PACKAGE_NAME", "agent")
    .replace("[/* TEST_NAMES */]", 'Object.keys(wasm).filter((name) => name.startsWith("__wbgt_")).sort()'));
}
