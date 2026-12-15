import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { readFile, realpath } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

function required(name) {
  const value = process.env[name];
  assert.ok(value, `Set ${name} before running the two-owner fixture.`);
  return value;
}

const example = fileURLToPath(new URL("../", import.meta.url));
const source = resolve(example, "../../../..");
const require = createRequire(await realpath(required("EWE_WRANGLER_BIN")));
const { Miniflare, convertV4MiniflareOptions } = require("miniflare");
const modulesRoot = join(example, "build");
const credentialDirectory = resolve(required("CF_AGENT_RPC_FIXTURE_DIR"));
const file = (name) => readFile(join(credentialDirectory, name), "utf8");
const [publicKeys, firstToken, secondToken] = await Promise.all([
  file("public.json"),
  file("owner-a"),
  file("owner-b"),
]);
assert.ok(firstToken && secondToken, "Both test identities need signed secrets.");
const seen = [];
let objectKeys;
const worker = new Miniflare(convertV4MiniflareOptions({
  name: "two-owner-fixture",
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
  d1Databases: { AGENT_RPC_DB: "two-owner-fixture-db" },
  r2Buckets: { AGENT_RPC_ARCHIVE: "two-owner-fixture-archive" },
  bindings: {
    AGENT_RPC_PUBLIC_URL: "https://agents.fixture.invalid",
    AGENT_RPC_SECRET_PUBLIC_KEYS: publicKeys,
    AGENT_RPC_MODELS: JSON.stringify([
      { name: "fake", provider: "openrouter", model_id: "fake", api_key_secret: {kind:"worker_secret",name:"TEST_KEY"} },
    ]),
    AGENT_RPC_ARCHIVE_KEK: "42".repeat(32),
    TEST_KEY: "local-fixture-only",
  },
  outboundService: async (request) => {
    assert.equal(new URL(request.url).hostname, "openrouter.ai");
    const body = await request.json();
    assert.equal(body.model, "fake");
    seen.push(body.messages.map((message) => message.content));
    if (!objectKeys) {
      const result = await database.prepare("SELECT object_key FROM agent_rpc_instances").all();
      objectKeys = result.results.map((row) => row.object_key);
    }
    const delta = {
      id: "fixture-turn",
      object: "chat.completion.chunk",
      created: 0,
      model: "fake",
      choices: [{ index: 0, delta: { role: "assistant", content: "fixture answer" }, finish_reason: "stop" }],
    };
    return new Response(`data: ${JSON.stringify(delta)}\n\ndata: [DONE]\n\n`, {
      headers: { "content-type": "text/event-stream" },
    });
  },
}));
let database;
try {
  database = await worker.getD1Database("AGENT_RPC_DB");
  const url = await worker.ready;
  const env = {
    ...process.env,
    CF_AGENT_RPC_URL: url.href,
    CF_AGENT_RPC_MODEL: "fake",
    CF_AGENT_RPC_TOKEN_A: firstToken,
    CF_AGENT_RPC_TOKEN_B: secondToken,
  };
  const child = spawn("cargo", [
    "test", "--locked", "--profile", "uat", "-p", "foundation_ai_agentrpc",
    "--test", "mod", "--", "cf_agent_rpc_two_owners_one_name_see_two_instances", "--ignored", "--nocapture",
  ], { cwd: source, env, stdio: "inherit" });
  const code = await new Promise((resolve, reject) => {
    child.once("error", reject);
    child.once("exit", resolve);
  });
  assert.equal(code, 0);
  assert.equal(objectKeys?.length, 2);
  const namespace = await worker.getDurableObjectNamespace("AGENT_INSTANCES");
  assert.notEqual(namespace.idFromName(objectKeys[0]).toString(), namespace.idFromName(objectKeys[1]).toString());
  assert.equal(seen.length, 3);
  assert.ok(seen[0].includes("owner-a-first-marker"));
  assert.ok(seen[1].includes("owner-a-first-marker"));
  assert.ok(seen[1].includes("owner-a-second-marker"));
  assert.ok(seen[2].includes("owner-b-first-marker"));
  assert.ok(seen[2].every((text) => !String(text).includes("owner-a-")));
  const result = await database.prepare("SELECT COUNT(*) AS total FROM agent_rpc_instances").first();
  assert.equal(result.total, 0);
  console.log("Both creates passed. Two distinct Durable Objects and independent prompt histories. No remaining index rows.");
} finally {
  await worker.dispose();
}
