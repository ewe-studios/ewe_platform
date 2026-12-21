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
const releaseFirst = Promise.withResolvers();
const requests = [];
const service = "/ewe.agent_rpc.v1.AgentService/";
const audience = "https://agents.fixture.invalid";
const registeredId = "fixture-registered-client";
const name = "legacy-agent";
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
    name: "agent-model-continuation-fixture",
    host: "127.0.0.1",
    port: 0,
    compatibilityDate: "2026-05-12",
    modulesRoot: build,
    modules: [
      { type: "ESModule", path: join(build, "index.js") },
      { type: "CompiledWasm", path: join(build, "index_bg.wasm") },
    ],
    durableObjects: { AGENT_INSTANCES: { className: "AgentInstance", useSQLite: true } },
    d1Databases: { AGENT_RPC_DB: "persistence-fixture-db" },
    r2Buckets: { AGENT_RPC_ARCHIVE: "persistence-fixture-archive" },
    resourcePersistencePath: join(state, "shared"),
    isolatedResourcePersistencePath: join(state, "objects"),
    outboundService: async (request) => {
      assert.equal(new URL(request.url).hostname, "openrouter.ai");
      const body = await request.json();
      assert.equal(body.model, "mock");
      requests.push(body.messages.map((message) => message.content));
      const first = requests.length === 1;
      const output = new ReadableStream({
        start(controller) {
          const emit = (text, finish) => {
            const frame = {
              id: "model-continuation", object: "chat.completion.chunk", created: 0, model: "mock",
              choices: [{ index: 0, delta: { role: "assistant", content: text }, finish_reason: finish }],
            };
            controller.enqueue(new TextEncoder().encode(`data: ${JSON.stringify(frame)}\n\n`));
          };
          const finish = (text) => {
            emit(text, "stop");
            controller.enqueue(new TextEncoder().encode("data: [DONE]\n\n"));
            controller.close();
          };
          if (!first) {
            finish("following reply");
            return;
          }
          emit("continued ", null);
          releaseFirst.promise.then(() => finish("answer")).catch((error) => controller.error(error));
        },
      });
      return new Response(output, { headers: { "content-type": "text/event-stream" } });
    },
    bindings: {
      AGENT_RPC_MODEL_DISCONNECT_POLICY: "continue",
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
  const state = await mkdtemp(join(root, "test-model-continuation-"));
  let host;
  try {
    host = await start(state);
    await verify(host);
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


function connectFrame(value) {
  const body = Buffer.from(JSON.stringify(value));
  return Buffer.concat([Buffer.of(0), number(body.length, 4), body]);
}

async function firstText(reader) {
  let pending = Buffer.alloc(0);
  for (;;) {
    const chunk = await reader.read();
    assert.ok(!chunk.done, "the stream must send a text event");
    pending = Buffer.concat([pending, Buffer.from(chunk.value)]);
    assert.ok(pending.length < 65536, "fixture frame is small");
    while (pending.length >= 5 && pending.length >= 5 + pending.readUInt32BE(1)) {
      const size = pending.readUInt32BE(1);
      const parsed = JSON.parse(pending.subarray(5, 5 + size));
      assert.equal(pending[0], 0, JSON.stringify(parsed));
      if (parsed.text) return parsed.text;
      pending = pending.subarray(5 + size);
    }
  }
}

await withFixture(async ({ worker, database }) => {
  const valid = credential();
  await assertStatus(await call(worker, "Health", { token: valid.token }), 401);
  await registerFixtureClient(database, valid);
  await assertStatus(await call(worker, "CreateInstance", {
    token: valid.token, body: Buffer.concat([protoText(1, name), protoText(2, "mock")]),
  }), 200);
  const endpoint = await worker.ready;
  const auth = { Authorization: "Bearer " + valid.token, "Connect-Protocol-Version": "1" };
  const stream = await fetch(new URL(service + "ChatStream", endpoint), {
    method: "POST", headers: { ...auth, "Content-Type": "application/connect+json" },
    signal: AbortSignal.timeout(15000), body: connectFrame({ instance: name, prompt: "first turn" }),
  });
  assert.equal(stream.status, 200);
  const reader = stream.body.getReader();
  try {
    assert.equal(await firstText(reader), "continued ");
    await reader.cancel("fixture caller disconnects");
    assert.equal(requests.length, 1);
  } finally {
    releaseFirst.resolve();
  }
  const deadline = Date.now() + 10000;
  let following;
  do {
    following = await fetch(new URL(service + "Chat", endpoint), {
      method: "POST", headers: { ...auth, "Content-Type": "application/json" },
      signal: AbortSignal.timeout(4000), body: JSON.stringify({ instance: name, prompt: "following turn" }),
    });
    if (following.status !== 409) break;
    await following.body.cancel();
    await new Promise((resolve) => setTimeout(resolve, 20));
  } while (Date.now() < deadline);
  const answer = JSON.parse(await assertStatus(following, 200));
  assert.equal(answer.text, "following reply");
  assert.equal(requests.length, 2);
  assert.equal(requests[1].filter((text) => text === "continued answer").length, 1);
  await assertStatus(await call(worker, "DestroyInstance", { token: valid.token, body: protoText(1, name) }), 200);
  console.log("Worker continuation kept one accepted turn and saved one full answer after the HTTP reader disconnected.");
});
