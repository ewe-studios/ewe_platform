// Guide: backends/foundation_sandbox/docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md#verify-an-agent-session-after-a-restart
import { createHash } from "node:crypto";
import { realpathSync } from "node:fs";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { basename, join, resolve } from "node:path";
import assert from "node:assert/strict";
import { gunzipSync } from "node:zlib";
const cli = process.env.EWE_WRANGLER_BIN;
const require = createRequire(cli ? realpathSync(cli) : import.meta.url);
const { Miniflare, convertV4MiniflareOptions } = require("miniflare");

function startWorker(options) {
  return new Miniflare(convertV4MiniflareOptions(options));
}

const build = resolve(process.argv[2] ?? "build");
const legacyDeliveryTable = process.argv.includes("--legacy-delivery-table");
const state = await mkdtemp(join(tmpdir(), "agent-state-test-"));
const fixture = join(build, basename(state) + ".mjs");
const principal = "migration-test";
const session = "0000000000000000000000001";
const record = {
  message_type: "working_memory",
  id: "0000000000000000000000002",
  facts: [],
  version: 3,
  timestamp: { secs: 123, nanos: 0 },
};
const memory = JSON.stringify({ working: record });
const document = JSON.stringify(record);
const scope = createHash("sha256").update(principal).digest("hex");
const common = {
  name: "agent-migration-test",
  compatibilityDate: "2026-05-12",
  resourcePersistencePath: state,
  durableObjects: {
    SANDBOX: { className: "SandboxDo", useSQLite: true },
  },
};

const legacy = `
  export class SandboxDo {
    constructor(state) {
      this.sql = state.storage.sql;
    }
    fetch() {
      this.sql.exec(\`CREATE TABLE agent_instances (
        scope TEXT NOT NULL, name TEXT NOT NULL, model TEXT NOT NULL,
        session_id TEXT NOT NULL, system_prompt TEXT, max_tokens INTEGER,
        temperature REAL, created_ms INTEGER NOT NULL, turns INTEGER NOT NULL,
        PRIMARY KEY (scope, name)
      )\`);
      this.sql.exec(
        "INSERT INTO agent_instances VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        "${scope}", "older-agent", "fake", "${session}",
        "keep this prompt", 16, 0.75, 123, 5
      );
      this.sql.exec(\`CREATE TABLE agent_rpc_kv (
        key TEXT PRIMARY KEY, value TEXT NOT NULL, created_at INTEGER, updated_at INTEGER
      )\`);
      this.sql.exec(
        "INSERT INTO agent_rpc_kv VALUES (?, ?, 1, 2), ('memory:other', '{}', 3, 4)",
        "memory:${session}", ${JSON.stringify(memory)}
      );
      this.sql.exec(\`CREATE TABLE documents (
        id INTEGER PRIMARY KEY, collection_key TEXT NOT NULL, doc_id TEXT NOT NULL,
        content TEXT NOT NULL, metadata TEXT NOT NULL, created_at TIMESTAMP,
        title TEXT, summary TEXT, record_type TEXT, r2_key TEXT
      )\`);
      this.sql.exec(
        "INSERT INTO documents VALUES (1, ?, 'old-memory', ?, '{}', '1970-01-01 00:02:03', NULL, NULL, 'working_memory', NULL), (2, 'other', 'other', '{}', '{}', NULL, NULL, NULL, NULL, NULL)",
        "${session}", ${JSON.stringify(document)}
      );
      return new Response("stored");
    }
  }
  export default {
    fetch(request, env) {
      return env.SANDBOX.getByName("old-object").fetch(request);
    }
  };
`;

const current = `
  import production, { AgentDo as CurrentAgentDo, SandboxDo as CurrentSandboxDo } from "./index.js";

  export class AgentDo extends CurrentAgentDo {
    constructor(state, env) {
      super(state, env);
      this.sql = state.storage.sql;
      if (env.TEST_LEGACY_DELIVERY_TABLE === "1") {
        this.sql.exec(\`CREATE TABLE IF NOT EXISTS agent_instances (
          scope TEXT NOT NULL, name TEXT NOT NULL, model TEXT NOT NULL,
          session_id TEXT NOT NULL, system_prompt TEXT, max_tokens INTEGER,
          temperature REAL, created_ms INTEGER NOT NULL, turns INTEGER NOT NULL,
          PRIMARY KEY (scope, name)
        )\`);
      }
    }

    fetch(request) {
      const path = new URL(request.url).pathname;
      if (path === "/fixture/delivery-column") {
        return Response.json(this.sql.exec(
          "SELECT name, dflt_value FROM pragma_table_info('agent_instances') WHERE name = 'text_delivery'"
        ).toArray());
      }
      if (path === "/fixture/rows") {
        const memories = this.sql.exec("SELECT key, value, created_at, updated_at FROM agent_rpc_kv").toArray();
        const documents = this.sql.exec("SELECT collection_key, doc_id, content FROM documents").toArray();
        return Response.json({ memories, documents });
      }
      return super.fetch(request);
    }
  }

  export class SandboxDo extends CurrentSandboxDo {
    constructor(state, env) {
      super(state, env);
      this.interrupt = env.TEST_INTERRUPT_IMPORT === "1";
    }

    async fetch(request) {
      const response = await super.fetch(request);
      if (!this.interrupt || response.status !== 200) return response;
      const reader = response.body.getReader();
      const first = await reader.read();
      await reader.cancel();
      return new Response(first.value);
    }
  }

  export default class FixtureWorker extends production {
    fetch(request) {
      const path = new URL(request.url).pathname;
      if (path === "/fixture/rows" || path === "/fixture/delivery-column") {
        return this.env.AGENT_RUNTIME.getByName("old-object").fetch(request);
      }
      if (!path.startsWith("/ewe.agent_rpc.v1.AgentService/")) {
        return super.fetch(request);
      }
      const headers = new Headers(request.headers);
      headers.set("ewe-forwarded-principal", headers.get("fixture-user") ?? "${principal}");
      return this.env.AGENT_RUNTIME.getByName("old-object").fetch(new Request(request, { headers }));
    }
  }
`;

const personalFixture = `
  import production, { AgentDo as CurrentAgentDo } from "./index.js";

  export class AgentDo extends CurrentAgentDo {
    constructor(state, env) {
      super(state, env);
      this.sql = state.storage.sql;
    }

    fetch(request) {
      if (new URL(request.url).pathname === "/fixture/current-sql") {
        if (request.method === "POST") {
          this.sql.exec("DELETE FROM agent_rpc_kv WHERE key = 'deployment-binding'");
          this.sql.exec("DROP TABLE agent_files_kv");
        }
        const instances = this.sql.exec(
          "SELECT scope, name, session_id, created_ms FROM agent_instances"
        ).toArray();
        const filesExist = this.sql.exec(
          "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'agent_files_kv'"
        ).toArray().length === 1;
        return Response.json({ instances, filesExist });
      }
      return super.fetch(request);
    }
  }

  export default class FixtureWorker extends production {
    fetch(request) {
      if (new URL(request.url).pathname === "/fixture/current-sql") {
        return this.env.AGENT_RUNTIME.getByName(this.env.AGENT_RPC_LOCAL_PRINCIPAL).fetch(request);
      }
      return super.fetch(request);
    }
  }
`;

function personalBindings(owner = "owner@example.test") {
  const account = "a".repeat(32);
  const plane = "migration-fixture";
  const digest = createHash("sha256").update("ewe-sandbox-personal-host-v2");
  for (const field of [account, owner, plane]) {
    const length = Buffer.alloc(8);
    length.writeBigUInt64BE(BigInt(Buffer.byteLength(field)));
    digest.update(length).update(field);
  }
  const principal = "ewe-ph-" + digest.digest("hex").slice(0, 56);
  return {
    EWE_SANDBOX_ACCOUNT_ID: account,
    EWE_SANDBOX_OWNER_EMAIL: owner,
    EWE_SANDBOX_HOST_NAME: plane,
    SANDBOX_HOST_IDENTITY: createHash("sha256").update(account).update(Buffer.of(0)).update(principal).digest("hex"),
    AGENT_RPC_LOCAL_PRINCIPAL: principal,
    SANDBOX_TOKEN: "test",
    AGENT_RPC_PUBLIC_URL: "http://localhost",
    AGENT_RPC_MODELS: JSON.stringify([{
      name: "fake", provider: "openrouter", model_id: "fake",
      api_key_secret: { kind: "worker_secret", name: "TEST_KEY" },
    }]),
    TEST_KEY: "test",
  };
}

async function checkPersonalRestart() {
  const personalState = await mkdtemp(join(build, "personal-agent-state-"));
  const path = join(build, basename(personalState) + ".mjs");
  const bindings = personalBindings();
  const headers = { authorization: "Bearer test" };
  const name = "current-personal-session";

  async function withWorker(check, overrides = {}) {
    const worker = startWorker({
      ...common,
      name: "personal-agent-migration-test",
      resourcePersistencePath: personalState,
      modulesRoot: build,
      modules: [
        { type: "ESModule", path },
        { type: "ESModule", path: join(build, "index.js") },
        { type: "CompiledWasm", path: join(build, "index_bg.wasm") },
      ],
      durableObjects: { AGENT_RUNTIME: { className: "AgentDo", useSQLite: true } },
      bindings: { ...bindings, ...overrides },
    });
    try {
      await check(worker);
    } finally {
      await worker.dispose();
    }
  }

  async function rows(worker, method = "GET") {
    const response = await worker.dispatchFetch("http://localhost/fixture/current-sql", { method });
    assert.equal(response.status, 200, await response.clone().text());
    return response.json();
  }

  async function verifyRestored(worker, expected) {
    const response = await call(worker, "ListInstances", {}, headers);
    assert.equal(response.status, 200, await response.clone().text());
    const { instances } = await listResponse(response);
    assert.deepEqual(instances.map(instance => instance.name), [name]);
    assert.deepEqual(await rows(worker), { instances: expected, filesExist: true });
  }

  try {
    await writeFile(path, personalFixture, { flag: "wx" });
    let expected;
    await withWorker(async worker => {
      const created = await call(worker, "CreateInstance", { name, model: "fake" }, headers);
      assert.equal(created.status, 200, await created.clone().text());
      const unpaired = await rows(worker, "POST");
      assert.equal(unpaired.filesExist, false);
      expected = unpaired.instances;
      assert.equal(expected.length, 1);
      assert.equal(expected[0].name, name);
      assert.ok(expected[0].session_id);
    });

    // Start the same object with current unpaired SQL, then restart the verified pair.
    await withWorker(worker => verifyRestored(worker, expected));
    await withWorker(worker => verifyRestored(worker, expected));

    // Keep the object name fixed and change the configured owner binding.
    await withWorker(async worker => {
      const denied = await call(worker, "ListInstances", {}, headers);
      assert.equal(denied.status, 503, await denied.clone().text());
      assert.equal(await denied.text(), "invalid agent storage binding");
      assert.deepEqual(await rows(worker), { instances: expected, filesExist: true });
    }, {
      ...personalBindings("foreign@example.test"),
      AGENT_RPC_LOCAL_PRINCIPAL: bindings.AGENT_RPC_LOCAL_PRINCIPAL,
    });

    await withWorker(worker => verifyRestored(worker, expected));
    console.log("Verified personal Agent session pairing, restart and foreign binding rejection.");
  } finally {
    await rm(path, { force: true });
    await rm(personalState, { recursive: true, force: true });
  }
}

async function responseBytes(response) {
  const bytes = Buffer.from(await response.arrayBuffer());
  return bytes[0] === 0x1f && bytes[1] === 0x8b ? gunzipSync(bytes) : bytes;
}

async function listResponse(response) {
  return JSON.parse((await responseBytes(response)).toString("utf-8"));
}

function call(worker, procedure, body = {}, extraHeaders = {}) {
  return worker.dispatchFetch("http://localhost/ewe.agent_rpc.v1.AgentService/" + procedure, {
    method: "POST",
    headers: {
      "content-type": "application/json",
      "accept-encoding": "identity",
      "connect-protocol-version": "1",
      ...extraHeaders,
    },
    body: JSON.stringify(body),
  });
}

async function checkDeliveryColumn(worker) {
  const response = await worker.dispatchFetch("http://localhost/fixture/delivery-column");
  assert.equal(response.status, 200, await response.clone().text());
  assert.deepEqual(await response.json(), [{ name: "text_delivery", dflt_value: "'delta'" }]);
}

async function checkRestoredAgent(phase) {
  let modelCalled = false;
  const worker = startWorker({
    ...common,
    modulesRoot: build,
    modules: [
      { type: "ESModule", path: fixture },
      { type: "ESModule", path: join(build, "index.js") },
      { type: "CompiledWasm", path: join(build, "index_bg.wasm") },
    ],
    durableObjects: {
      ...(phase === "restart" ? {} : common.durableObjects),
      AGENT_RUNTIME: { className: "AgentDo", useSQLite: true },
    },
    outboundService: async (request) => {
      assert.equal(new URL(request.url).hostname, "openrouter.ai");
      const body = await request.json();
      assert.equal(body.model, "fake");
      assert.ok(body.messages.some(message => message.content === "keep this prompt"));
      modelCalled = true;
      const delta = { choices: [{ delta: { content: "migrated answer" } }] };
      return new Response(`data: ${JSON.stringify(delta)}\n\ndata: [DONE]\n\n`, {
        headers: { "content-type": "text/event-stream" },
      });
    },
    bindings: {
      AGENT_RPC_MIGRATE_SANDBOX_STATE: "1",
      TEST_INTERRUPT_IMPORT: phase === "interrupt" ? "1" : "0",
      TEST_LEGACY_DELIVERY_TABLE: legacyDeliveryTable && phase === "interrupt" ? "1" : "0",
      SANDBOX_TOKEN: "test",
      AGENT_RPC_PUBLIC_URL: "http://localhost",
      AGENT_RPC_MODELS: JSON.stringify([{
        name: "fake", provider: "openrouter", model_id: "fake", api_key_secret: {kind:"worker_secret",name:"TEST_KEY"},
      }]),
      TEST_KEY: "test",
    },
  });
  try {
    if (phase === "interrupt") {
      const unauthorized = await call(worker, "ListInstances", {}, { "fixture-user": "other-owner" });
      assert.equal(unauthorized.status, 403, await unauthorized.text());
      const external = await worker.dispatchFetch("http://localhost/internal/legacy-agent-state", {
        method: "POST",
        headers: {
          authorization: "Bearer test",
          "content-type": "application/json",
          "x-ewe-agent-migration-scope": scope,
        },
        body: "{}",
      });
      assert.equal(external.status, 404, await external.text());
      const interrupted = await call(worker, "ListInstances");
      assert.ok(interrupted.status >= 500, await interrupted.text());
      await checkDeliveryColumn(worker);
      return;
    }

    if (phase === "restart") {
      const response = await call(worker, "ListInstances");
      assert.equal(response.status, 200, await response.clone().text());
      const list = await listResponse(response);
      assert.equal(list.instances?.length ?? 0, 0, "deleted state must stay deleted");
      await checkDeliveryColumn(worker);
      return;
    }

    const [response, create] = await Promise.all([
      call(worker, "ListInstances"),
      call(worker, "CreateInstance", { name: "older-agent", model: "fake" }),
    ]);
    assert.equal(response.status, 200, await response.clone().text());
    assert.equal(create.status, 409, await create.clone().text());
    const list = await listResponse(response);
    assert.equal(list.instances.length, 1);
    assert.equal(list.instances[0].name, "older-agent");
    assert.equal(list.instances[0].model, "fake");
    assert.equal(Number(list.instances[0].createdUnixMs), 123);
    assert.ok(Number(list.instances[0].turns) >= 5);
    const copied = await worker.dispatchFetch("http://localhost/fixture/rows");
    assert.equal(copied.status, 200, await copied.clone().text());
    const { memories, documents } = await listResponse(copied);
    assert.deepEqual(memories, [{ key: "memory:" + session, value: memory, created_at: 1, updated_at: 2 }]);
    assert.deepEqual(documents, [{ collection_key: session, doc_id: "old-memory", content: document }]);
    const request = Buffer.from(JSON.stringify({
      instance: "older-agent", prompt: "continue the conversation",
    }));
    const header = Buffer.alloc(5);
    header.writeUInt32BE(request.length, 1);
    const turn = await worker.dispatchFetch(
      "http://localhost/ewe.agent_rpc.v1.AgentService/ChatStream",
      {
        method: "POST",
        headers: {
          "content-type": "application/connect+json",
          "accept-encoding": "identity",
          "connect-protocol-version": "1",
        },
        body: Buffer.concat([header, request]),
      },
    );
    assert.equal(turn.status, 200, await turn.clone().text());
    const frames = await responseBytes(turn);
    assert.ok(frames.includes(Buffer.from("migrated answer")), frames.toString());
    assert.ok(modelCalled);
    const destroy = await call(worker, "DestroyInstance", { name: "older-agent" });
    assert.equal(destroy.status, 200, await destroy.text());
  } finally {
    await worker.dispose();
  }
}

try {
  await writeFile(fixture, current, { flag: "wx" });
  const seed = startWorker({ ...common, modules: true, script: legacy });
  try {
    const response = await seed.dispatchFetch("http://localhost");
    assert.equal(await response.text(), "stored");
  } finally {
    await seed.dispose();
  }
  await checkRestoredAgent("interrupt");
  await checkRestoredAgent("resume");
  await checkRestoredAgent("restart");
  if (!legacyDeliveryTable) await checkPersonalRestart();
} finally {
  await rm(state, { recursive: true, force: true });
  await rm(fixture, { force: true });
}
