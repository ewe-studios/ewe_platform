// See the operator workflow in ../../../backends/foundation_sandbox/docs/guides/how-to-deploy-a-remote-workload.md.
import assert from "node:assert/strict";
import { createHash, generateKeyPairSync, sign } from "node:crypto";
import { readdir, realpath } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

assert.ok(process.env.EWE_WRANGLER_BIN, "Set EWE_WRANGLER_BIN to Wrangler’s JavaScript entry file.");
const require = createRequire(await realpath(process.env.EWE_WRANGLER_BIN));
const { Miniflare, convertV4MiniflareOptions } = require("miniflare");
const modulesRoot = resolve(
  process.env.EWE_WORKER_MODULE_DIR ?? fileURLToPath(new URL("../build", import.meta.url)),
);
const wasm = (await readdir(modulesRoot)).find((name) => name.endsWith(".wasm"));
assert.ok(wasm, "The fixture requires a built Worker module.");
const issuer = "https://fixture.cloudflareaccess.com";
const { publicKey, privateKey } = generateKeyPairSync("rsa", { modulusLength: 2048 });
const jwk = { ...publicKey.export({ format: "jwk" }), kid: "fixture", alg: "RS256", use: "sig" };
const base = { Oci: "docker.io/library/python@sha256:" + "a".repeat(64) };
const service = "/ewe.sandbox.control.v1.SandboxService/";
const privateHeader = "ewe-forwarded-workload-owner";
const actors = [
  { app: "owner-a-fixture", email: "owner-a@example.test", sub: "owner-a", project: "ab".repeat(32) },
  { app: "owner-b-fixture", email: "owner-b@example.test", sub: "owner-b", project: "ba".repeat(32) },
];

function assertion(actor, changes = {}) {
  const now = Math.floor(Date.now() / 1000);
  const b64 = (value) => Buffer.from(JSON.stringify(value)).toString("base64url");
  const token = [
    b64({ alg: "RS256", kid: jwk.kid, typ: "JWT" }),
    b64({ aud: [actor.app], exp: now + 60, iat: now, iss: issuer, sub: actor.sub, type: "app", email: actor.email, ...changes }),
  ].join(".");
  return token + "." + sign("RSA-SHA256", Buffer.from(token), privateKey).toString("base64url");
}

function start(actor) {
  return new Miniflare(convertV4MiniflareOptions({
    name: actor.app,
    host: "127.0.0.1",
    port: 0,
    compatibilityDate: "2026-05-12",
    compatibilityFlags: ["enable_request_signal"],
    modulesRoot,
    modules: [
      { type: "ESModule", path: resolve(modulesRoot, "index.js") },
      { type: "CompiledWasm", path: resolve(modulesRoot, wasm) },
    ],
    durableObjects: {
      SANDBOX: { className: "SandboxDo", useSQLite: true },
      SANDBOX_INDEX: { className: "SandboxIndexDo", useSQLite: true },
    },
    bindings: {
      EWE_SANDBOX_ACCESS_MODE: "personal",
      EWE_SANDBOX_ACCESS_TEAM: "fixture",
      EWE_SANDBOX_ACCESS_AUDIENCE: actor.app,
      EWE_SANDBOX_OWNER_EMAIL: actor.email,
      SANDBOX_HOST_IDENTITY: actor.project,
      SANDBOX_PROGRAM_RUNTIME: JSON.stringify({ base, entries: ["python3"] }),
    },
    outboundService(request) {
      assert.equal(request.url, issuer + "/cdn-cgi/access/certs");
      return Response.json({ keys: [jwk] });
    },
  }));
}

function frame(message) {
  const bytes = Buffer.from(JSON.stringify(message));
  const header = Buffer.alloc(5);
  header.writeUInt32BE(bytes.length, 1);
  return Buffer.concat([header, bytes]);
}

function upload(payload) {
  const bytes = Buffer.from(payload);
  return Buffer.concat([
    frame({ Begin: {
      requirements: { name: "same-name", kind: { Program: { arch: "x86_64" } }, runtime: { base, entry: "python3" } },
      length: bytes.length,
      sha256: createHash("sha256").update(bytes).digest("hex"),
      manifest: { sandboxfile_sha256: "b".repeat(64), startup: ["python3", "server.py"], service_port: 8080 },
    } }),
    frame({ Chunk: [...bytes] }),
  ]);
}

function messages(bytes) {
  const frames = [];
  while (bytes.length > 0) {
    const size = bytes.readUInt32BE(1);
    assert.ok(bytes.length >= size + 5);
    frames.push({ flags: bytes[0], message: JSON.parse(bytes.subarray(5, size + 5)) });
    bytes = bytes.subarray(size + 5);
  }
  return frames;
}

async function call(worker, method, body, token, extra = {}) {
  const headers = {
    "Content-Type": "application/connect+json",
    "Connect-Protocol-Version": "1",
    ...extra,
  };
  if (token) headers["CF-Access-JWT-Assertion"] = token;
  return worker.dispatchFetch("http://fixture.test" + service + method, { method: "POST", headers, body });
}

async function expectUnauthenticated(response) {
  assert.equal(response.status, 200);
  const frames = messages(Buffer.from(await response.arrayBuffer()));
  assert.equal(frames.length, 1, JSON.stringify(frames));
  assert.equal(frames[0].flags, 2);
  assert.equal(frames[0].message.error.code, "unauthenticated", JSON.stringify(frames));
}

const workers = actors.map(start);
try {
  const [first, second] = workers;
  const [alice, bob] = actors;
  const fake = JSON.stringify({ project: alice.project, fingerprint: Array(32).fill(7) });
  for (const token of [undefined, "malformed", assertion(bob), assertion(alice, { exp: 1 }), assertion(alice, { email: bob.email })]) {
    const response = await call(first, "WorkloadStage", upload("first"), token, { [privateHeader]: fake });
    await expectUnauthenticated(response);
  }
  const returned = [];
  for (const [worker, actor, text] of [[first, alice, "first"], [second, bob, "second"]]) {
    const response = await call(worker, "WorkloadStage", upload(text), assertion(actor), { [privateHeader]: fake });
    assert.equal(response.status, 200);
    const frames = messages(Buffer.from(await response.arrayBuffer()));
    assert.equal(frames[0].flags, 0, JSON.stringify(frames));
    const receipt = frames[0].message;
    assert.match(receipt.id, /^[a-f0-9]{12}$/);
    returned.push(receipt);
  }
  assert.notEqual(returned[0].id, returned[1].id);
  for (const [worker, actor, receipt] of [[first, alice, returned[1]], [second, bob, returned[0]]]) {
    const rejected = await call(worker, "WorkloadActivate", frame(receipt), assertion(actor));
    await expectUnauthenticated(rejected);
  }
  const wrongSubject = await call(first, "WorkloadActivate", frame(returned[0]), assertion(alice, { sub: "foreign" }));
  await expectUnauthenticated(wrongSubject);
  const privatePath = await first.dispatchFetch("http://fixture.test/__ewe/workload-owner", {
    headers: { "CF-Access-JWT-Assertion": assertion(alice), [privateHeader]: fake },
  });
  assert.equal(privatePath.status, 404, await privatePath.text());
  console.log("Local personal Workers independently stage the same name and reject forged authority and foreign activation.");
} finally {
  await Promise.all(workers.map((worker) => worker.dispose()));
}
