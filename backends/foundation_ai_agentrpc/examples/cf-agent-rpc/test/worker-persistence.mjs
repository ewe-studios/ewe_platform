import assert from "node:assert/strict";
import { createHash, generateKeyPairSync, randomBytes, sign } from "node:crypto";
import { mkdir, mkdtemp, realpath, rm } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { gunzipSync } from "node:zlib";

assert.ok(process.env.EWE_WRANGLER_BIN, "Set EWE_WRANGLER_BIN to the Wrangler JavaScript entry file.");
const require = createRequire(await realpath(process.env.EWE_WRANGLER_BIN));
const { Miniflare, convertV4MiniflareOptions } = require("miniflare");
const example = fileURLToPath(new URL("../", import.meta.url));
const build = resolve(process.env.EWE_AGENT_WORKER_BUILD ?? join(example, "build"));
const service = "/ewe.agent_rpc.v1.AgentService/";
const audience = "https://agents.fixture.invalid";
const registeredId = "fixture-registered-client";
const name = "legacy-agent";
const scope = sha256(Buffer.from(registeredId));
const { publicKey, privateKey } = generateKeyPairSync("ed25519");
const rawPublicKey = Buffer.from(publicKey.export({ format: "jwk" }).x, "base64url");

function sha256(value) {
  return createHash("sha256").update(value).digest("hex");
}

function number(value, size) {
  const bytes = Buffer.alloc(size);
  if (size === 4) bytes.writeUInt32BE(value);
  else bytes.writeBigUInt64BE(BigInt(value));
  return bytes;
}

function field(value) {
  const bytes = Buffer.from(value);
  return Buffer.concat([number(bytes.length, 4), bytes]);
}

// Create local credential fixtures with the signed-secret version 2 wire format.
function credential() {
  const from = Math.floor(Date.now() / 1000) - 1;
  const until = from + 3600;
  const secret = randomBytes(32);
  const signature = sign(null, Buffer.concat([
    Buffer.from("ewe.agent_rpc.bootstrap_secret.v2\0"),
    ...["ed25519", "fixture", rawPublicKey, secret, "access", audience].map(field),
    number(from, 8), number(until, 8), number(0, 4), field(registeredId),
  ]), privateKey);
  const token = Buffer.from(JSON.stringify({
    v: 2, alg: "ed25519", kid: "fixture",
    public_key: rawPublicKey.toString("base64url"),
    secret: secret.toString("base64url"),
    valid_from: from, valid_until: until,
    purpose: "access", aud: audience, sub: registeredId,
    signature: signature.toString("base64url"),
  })).toString("base64url");
  return { token, id: sha256(signature), from, until };
}

async function start(state) {
  const worker = new Miniflare(convertV4MiniflareOptions({
    name: "agent-persistence-fixture",
    host: "127.0.0.1",
    port: 0,
    compatibilityDate: "2026-05-12",
    modulesRoot: build,
    modules: [
      {
        type: "ESModule",
        path: join(build, "fixture.mjs"),
        contents: `
          import Worker from "./index.js";
          export { AgentInstance } from "./index.js";
          export default class extends Worker {
            fetch(request) {
              if (new URL(request.url).pathname !== "/__fixture/seed") return super.fetch(request);
              const object = this.env.AGENT_INSTANCES.getByName("legacy-agent");
              return object.fetch(new Request("http://fixture.test/ewe.agent_rpc.v1.AgentService/CreateInstance", request));
            }
          }
        `,
      },
      { type: "ESModule", path: join(build, "index.js") },
      { type: "CompiledWasm", path: join(build, "index_bg.wasm") },
    ],
    durableObjects: { AGENT_INSTANCES: { className: "AgentInstance", useSQLite: true } },
    d1Databases: { AGENT_RPC_DB: "persistence-fixture-db" },
    r2Buckets: { AGENT_RPC_ARCHIVE: "persistence-fixture-archive" },
    resourcePersistencePath: join(state, "shared"),
    isolatedResourcePersistencePath: join(state, "objects"),
    bindings: {
      AGENT_RPC_PUBLIC_URL: audience,
      AGENT_RPC_SECRET_PUBLIC_KEYS: JSON.stringify([
        { kid: "fixture", alg: "ed25519", public_key: rawPublicKey.toString("base64url") },
      ]),
      AGENT_RPC_MODELS: JSON.stringify([
        { name: "mock", provider: "openrouter", model_id: "mock", api_key_secret: {kind:"worker_secret",name:"TEST_KEY"} },
      ]),
      AGENT_RPC_ARCHIVE_KEK: "42".repeat(32),
      TEST_KEY: "local-fixture-only",
    },
  }));
  const database = await worker.getD1Database("AGENT_RPC_DB");
  return { worker, database };
}

function protoText(index, value) {
  const bytes = Buffer.from(value);
  assert.ok(bytes.length < 128);
  return Buffer.concat([Buffer.of(index * 8 + 2, bytes.length), bytes]);
}

async function call(worker, procedure, { token, body = Buffer.alloc(0) } = {}) {
  const headers = { "Content-Type": "application/proto", "Accept-Encoding": "identity" };
  if (token) headers.Authorization = "Bearer " + token;
  return worker.dispatchFetch("http://fixture.test" + service + procedure, { method: "POST", body, headers });
}

async function assertStatus(response, expected) {
  let bytes = Buffer.from(await response.arrayBuffer());
  for (let layers = 0; layers < 4 && bytes[0] === 0x1f && bytes[1] === 0x8b; layers += 1) {
    bytes = gunzipSync(bytes);
  }
  assert.equal(response.status, expected, bytes.toString());
  return bytes;
}

async function withFixture(verify) {
  const root = join(example, ".wrangler");
  await mkdir(root, { recursive: true });
  const state = await mkdtemp(join(root, "test-persistence-"));
  let host;
  async function restart() {
    if (host) await host.worker.dispose();
    host = undefined;
    host = await start(state);
    return host;
  }
  try {
    await verify(restart);
  } finally {
    if (host) await host.worker.dispose();
    await rm(state, { recursive: true, force: true });
  }
}

async function registerFixtureClient(database, valid) {
  await database.batch([
    database.prepare(
      "INSERT INTO agent_rpctrusted_clients " +
      "(fingerprint, client_name, cert_pem, enrolled_at, expires_at) VALUES (?, ?, '', ?, ?)",
    ).bind("a".repeat(64), "fixture client", valid.from, valid.until),
    database.prepare("INSERT INTO agent_rpctrusted_client_ids (client_id, fingerprint) VALUES (?, ?)")
      .bind(registeredId, "a".repeat(64)),
  ]);
}

await withFixture(async (restart) => {
  let host = await restart();
  const { database } = host;
  const validateMigration = process.env.EWE_AGENT_CREDENTIALS_ONLY !== "1";
  if (validateMigration) {
    await database.prepare(
      "CREATE TABLE agent_rpc_instances (" +
      "scope TEXT NOT NULL, name TEXT NOT NULL, model TEXT NOT NULL, " +
      "created_ms INTEGER NOT NULL, turns INTEGER NOT NULL DEFAULT 0, PRIMARY KEY (scope, name))",
    ).run();
    await database.prepare("INSERT INTO agent_rpc_instances VALUES (?, ?, 'mock', 123, 4)").bind(scope, name).run();
    await assertStatus(await host.worker.dispatchFetch("http://fixture.test/__fixture/seed", {
      method: "POST",
      headers: { "Content-Type": "application/proto", "ewe-forwarded-principal": registeredId },
      body: Buffer.concat([protoText(1, name), protoText(2, "mock")]),
    }), 200);
  }

  const valid = credential();
  const revoked = credential();
  await assertStatus(await call(host.worker, "Health", { token: valid.token }), 401);
  await registerFixtureClient(database, valid);
  await assertStatus(await call(host.worker, "Health", { token: valid.token }), 200);
  await assertStatus(await call(host.worker, "Health", { token: revoked.token }), 200);
  await database.prepare("INSERT INTO agent_rpcrevoked_secrets VALUES (?, ?, ?)")
    .bind(revoked.id, revoked.from, revoked.until).run();
  await assertStatus(await call(host.worker, "Health", { token: revoked.token }), 401);

  const expected = {
    object_key: scope + "/" + name, object_name: name, scope, name, model: "mock", created_ms: 123, turns: 4, claim_token: null,
  };
  if (validateMigration) {
    assert.deepEqual(await database.prepare("SELECT * FROM agent_rpc_instances").first(), expected);
  }

  host = await restart();
  await assertStatus(await call(host.worker, "Health", { token: valid.token }), 200);
  await assertStatus(await call(host.worker, "Health", { token: revoked.token }), 401);
  console.log("The second Worker preserved the registered client and refused the revoked credential.");
  if (!validateMigration) return;

  assert.deepEqual(await host.database.prepare("SELECT * FROM agent_rpc_instances").first(), expected);
  assert.equal(await host.database.prepare("SELECT COUNT(*) AS count FROM agent_rpc_index_migrations").first("count"), 2);
  const owned = await assertStatus(await call(host.worker, "ListInstances", { token: valid.token }), 200);
  assert.ok(owned.includes(Buffer.from(name)));
  await assertStatus(await call(host.worker, "DestroyInstance", {
    token: valid.token, body: protoText(1, name),
  }), 200);
  await assertStatus(await call(host.worker, "CreateInstance", {
    token: valid.token, body: Buffer.concat([protoText(1, name), protoText(2, "missing-model")]),
  }), 404);
  assert.equal(await host.database.prepare("SELECT COUNT(*) AS count FROM agent_rpc_instances").first("count"), 0);
  await assertStatus(await call(host.worker, "CreateInstance", {
    token: valid.token, body: Buffer.concat([protoText(1, name), protoText(2, "mock")]),
  }), 200);
  const row = await host.database.prepare("SELECT object_name FROM agent_rpc_instances").first();
  assert.equal(row.object_name, expected.object_key);
  await assertStatus(await call(host.worker, "DestroyInstance", {
    token: valid.token, body: protoText(1, name),
  }), 200);
  assert.equal(await host.database.prepare("SELECT COUNT(*) AS count FROM agent_rpc_instances").first("count"), 0);
  console.log("The migration kept the legacy object address and gave the replacement a new scoped address.");
});

if (process.env.EWE_AGENT_CREDENTIALS_ONLY !== "1") {
  await withFixture(async (restart) => {
    const { worker, database } = await restart();
    const key = scope + "/" + name;
    await database.prepare(
      "CREATE TABLE agent_rpc_instances (" +
      "object_key TEXT NOT NULL PRIMARY KEY, scope TEXT NOT NULL, name TEXT NOT NULL, " +
      "model TEXT NOT NULL, created_ms INTEGER NOT NULL, turns INTEGER NOT NULL DEFAULT 0)",
    ).run();
    await database.prepare("INSERT INTO agent_rpc_instances VALUES (?, ?, ?, 'mock', 123, 4)")
      .bind(key, scope, name).run();
    await assertStatus(await call(worker, "Health", { token: credential().token }), 401);
    const row = await database.prepare("SELECT object_key, object_name FROM agent_rpc_instances").first();
    assert.deepEqual(row, { object_key: key, object_name: key });
    console.log("The previously scoped object address remains unchanged.");
  });
}

if (process.env.EWE_AGENT_CREDENTIALS_ONLY !== "1") {
  await withFixture(async (restart) => {
    const { worker, database } = await restart();
    await database.batch([
      database.prepare(
        "CREATE TABLE agent_rpc_instances (" +
        "object_key TEXT NOT NULL PRIMARY KEY, object_name TEXT NOT NULL, scope TEXT NOT NULL, " +
        "name TEXT NOT NULL, model TEXT NOT NULL, created_ms INTEGER NOT NULL, turns INTEGER NOT NULL)",
      ),
      database.prepare("CREATE TABLE agent_rpc_index_migrations (version INTEGER NOT NULL PRIMARY KEY)"),
      database.prepare("INSERT INTO agent_rpc_index_migrations VALUES (1)"),
      database.prepare("INSERT INTO agent_rpc_instances VALUES (?, ?, ?, ?, 'mock', 123, 4)")
        .bind(scope + "/" + name, name, scope, name),
    ]);
    await assertStatus(await call(worker, "Health", { token: credential().token }), 401);
    assert.deepEqual(await database.prepare("SELECT object_name, turns, claim_token FROM agent_rpc_instances").first(),
      { object_name: name, turns: 4, claim_token: null });
    assert.equal(await database.prepare("SELECT MAX(version) AS version FROM agent_rpc_index_migrations").first("version"), 2);
    console.log("Version two preserves older rows and adds the nullable claim token.");
  });
}

if (process.env.EWE_AGENT_CREDENTIALS_ONLY !== "1") {
  await withFixture(async (restart) => {
    const { worker, database } = await restart();
    await assertStatus(await call(worker, "Health", { token: credential().token }), 401);
    assert.equal(await database.prepare("SELECT COUNT(*) AS count FROM agent_rpc_instances").first("count"), 0);
    assert.equal(await database.prepare("SELECT MAX(version) AS version FROM agent_rpc_index_migrations").first("version"), 2);
    console.log("A fresh database starts at index version two.");
  });
}

if (process.env.EWE_AGENT_CREDENTIALS_ONLY !== "1") {
  await withFixture(async (restart) => {
    const { worker, database } = await restart();
    await assertStatus(await call(worker, "Health", { token: credential().token }), 401);
    const valid = credential();
    await registerFixtureClient(database, valid);
    const create = (model) => call(worker, "CreateInstance", {
      token: valid.token, body: Buffer.concat([protoText(1, name), protoText(2, model)]),
    });
    const count = () => database.prepare("SELECT COUNT(*) AS count FROM agent_rpc_instances").first("count");
    await database.prepare(
      "CREATE TRIGGER reject_cleanup BEFORE DELETE ON agent_rpc_instances " +
      "BEGIN SELECT RAISE(FAIL, 'injected rollback error'); END",
    ).run();
    const rejection = await assertStatus(await create("missing-model"), 500);
    assert.ok(rejection.includes(Buffer.from("the instance rejected creation")));
    assert.ok(rejection.includes(Buffer.from("injected rollback error")));
    assert.equal(await count(), 1);
    const claim = await database.prepare("SELECT object_key, claim_token FROM agent_rpc_instances").first();
    assert.equal(typeof claim.claim_token, "string");
    await assertStatus(await create("mock"), 409);
    await database.prepare("DROP TRIGGER reject_cleanup").run();
    await database.prepare("DELETE FROM agent_rpc_instances WHERE object_key = ? AND claim_token = ?")
      .bind(claim.object_key, claim.claim_token).run();

    await database.prepare(
      "CREATE TRIGGER reject_update BEFORE UPDATE ON agent_rpc_instances " +
      "BEGIN SELECT RAISE(FAIL, 'injected metadata write error'); END",
    ).run();
    const update = await assertStatus(await create("mock"), 500);
    assert.ok(update.includes(Buffer.from("update the accepted instance")));
    assert.equal(await count(), 1);
    await assertStatus(await create("mock"), 409);
    await database.prepare("DROP TRIGGER reject_update").run();
    await assertStatus(await call(worker, "DestroyInstance", {
      token: valid.token, body: protoText(1, name),
    }), 200);
    assert.equal(await count(), 0);
    console.log("Rollback and metadata storage errors reached the caller and preserved the index entry.");
  });
}
