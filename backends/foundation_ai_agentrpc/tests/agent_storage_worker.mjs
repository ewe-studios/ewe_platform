// Run with Node against the linked sandbox Worker. No provider request is required.
// Set EWE_WRANGLER_BIN to the Wrangler JavaScript entry and EWE_WORKER_MODULE_DIR
// to the directory that contains index.js and index_bg.wasm.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtemp, realpath, rm } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const require = createRequire(await realpath(process.env.EWE_WRANGLER_BIN));
const { Miniflare, convertV4MiniflareOptions } = require("miniflare");
const build = resolve(process.env.EWE_WORKER_MODULE_DIR);
const account = "a".repeat(32);
const owner = "alice@example.test";
const plane = "dev";

// Use the current versioned and length-prefixed control-plane key.
const hash = createHash("sha256").update("ewe-sandbox-personal-host-v2");
for (const value of [account, owner, plane]) {
  const size = Buffer.alloc(8);
  size.writeBigUInt64BE(BigInt(Buffer.byteLength(value)));
  hash.update(size).update(value);
}
const principal = "ewe-ph-" + hash.digest("hex").slice(0, 56);
const fingerprint = createHash("sha256").update(account).update(Buffer.alloc(1))
  .update(principal).digest("hex");

async function check(state, phase) {
  const worker = new Miniflare(convertV4MiniflareOptions({
    name: "agent-pair-check",
    compatibilityDate: "2026-05-12",
    resourcePersistencePath: state,
    modulesRoot: build,
    modules: [
      { type: "ESModule", path: join(build, "index.js") },
      { type: "CompiledWasm", path: join(build, "index_bg.wasm") },
    ],
    durableObjects: { AGENT_RUNTIME: { className: "AgentDo", useSQLite: true } },
    outboundService: async () => { throw new Error("unexpected provider request"); },
    bindings: {
      SANDBOX_TOKEN: "local-only",
      SANDBOX_HOST_IDENTITY: fingerprint,
      EWE_SANDBOX_ACCOUNT_ID: account,
      EWE_SANDBOX_OWNER_EMAIL: owner,
      EWE_SANDBOX_HOST_NAME: plane,
      AGENT_RPC_LOCAL_PRINCIPAL: phase === "mismatch" ? "wrong-object" : principal,
      AGENT_RPC_PUBLIC_URL: "http://localhost",
      AGENT_RPC_MODELS: JSON.stringify([{
        name: "fake", provider: "openrouter", model_id: "fake",
        api_key_secret: { kind: "worker_secret", name: "TEST_KEY" },
      }]),
      TEST_KEY: "fake",
    },
  }));
  try {
    const create = phase === "create";
    const method = create ? "CreateInstance" : "ListInstances";
    const response = await worker.dispatchFetch("http://localhost/ewe.agent_rpc.v1.AgentService/" + method, {
      method: "POST",
      headers: {
        "content-type": "application/json",
        "accept-encoding": "identity",
        "connect-protocol-version": "1",
        authorization: "Bearer local-only",
      },
      body: JSON.stringify(create ? { name: "web", model: "fake" } : {}),
    });
    const expected = phase === "mismatch" ? 503 : 200;
    assert.equal(response.status, expected, await response.clone().text());
    if (expected === 200) {
      const body = await response.json();
      assert.equal(create ? body.name : body.instances[0].name, "web");
    }
    console.log(phase, response.status);
  } finally {
    await worker.dispose();
  }
}

// A fresh isolate must reopen both bindings after the indexed inserts.
// The mismatched object must leave the existing instance intact.
const tests = fileURLToPath(new URL(".", import.meta.url));
const state = await mkdtemp(join(tests, ".agent-store-"));
try {
  for (const phase of ["create", "restart", "mismatch", "reopen"]) {
    await check(state, phase);
  }
} finally {
  await rm(state, { recursive: true, force: true });
}
