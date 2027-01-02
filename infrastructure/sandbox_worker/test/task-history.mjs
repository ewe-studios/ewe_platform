// See ../../../backends/foundation_sandbox/docs/guides/local/how-to-recover-a-sandbox-task.md.
import assert from "node:assert/strict";
import { createHash, generateKeyPairSync, sign } from "node:crypto";
import { mkdtemp, realpath, rm } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const require = createRequire(await realpath(process.env.EWE_WRANGLER_BIN));
const { Miniflare, convertV4MiniflareOptions } = require("miniflare");
const modulesRoot = resolve(process.env.EWE_WORKER_MODULE_DIR);
const issuer = "https://fixture.cloudflareaccess.com";
const account = "a".repeat(32);
const email = "owner@example.test";
const name = "fixture";
const audience = "local-worker-publication";
const plane = createHash("sha256").update("ewe-sandbox-personal-host-v2");
for (const field of [account, email, name]) {
  const bytes = Buffer.from(field);
  const length = Buffer.alloc(8);
  length.writeBigUInt64BE(BigInt(bytes.length));
  plane.update(length).update(bytes);
}
const workerName = "ewe-ph-" + plane.digest("hex").slice(0, 56);
const project = createHash("sha256").update(account).update(Buffer.of(0)).update(workerName).digest("hex");
const { privateKey, publicKey } = generateKeyPairSync("rsa", { modulusLength: 2048 });
const jwk = { ...publicKey.export({ format: "jwk" }), kid: "fixture", alg: "RS256" };
const b64 = (value) => Buffer.from(JSON.stringify(value)).toString("base64url");

function assertion(subject) {
  const now = Math.floor(Date.now() / 1000);
  const message = [
    b64({ alg: "RS256", kid: jwk.kid, typ: "JWT" }),
    b64({ aud: [audience], exp: now + 60, iat: now, iss: issuer, sub: subject, email, type: "app" }),
  ].join(".");
  return message + "." + sign("RSA-SHA256", Buffer.from(message), privateKey).toString("base64url");
}

const allowedRoutes = new Set();
const options = convertV4MiniflareOptions({
  name: audience,
  compatibilityDate: "2026-05-12",
  compatibilityFlags: ["enable_request_signal"],
  modulesRoot,
  modules: [
    { type: "ESModule", path: resolve(modulesRoot, "index.js") },
    { type: "CompiledWasm", path: resolve(modulesRoot, "index_bg.wasm") },
  ],
  durableObjects: {
    SANDBOX: { className: "SandboxDo", useSQLite: true },
    SANDBOX_INDEX: { className: "SandboxIndexDo", useSQLite: true },
  },
  bindings: {
    EWE_SANDBOX_ACCESS_MODE: "personal",
    EWE_SANDBOX_ACCESS_TEAM: "fixture",
    EWE_SANDBOX_ACCESS_AUDIENCE: audience,
    EWE_SANDBOX_ACCESS_APPLICATION: audience,
    EWE_SANDBOX_ACCOUNT_ID: account,
    EWE_SANDBOX_HOST_NAME: name,
    EWE_SANDBOX_OWNER_EMAIL: email,
    SANDBOX_HOST_IDENTITY: project,
    AGENT_RPC_PUBLIC_URL: `https://${workerName}.fixture.workers.dev`,
  },
  outboundService(request) {
    assert.equal(request.headers.has("authorization"), false);
    if (request.url === issuer + "/cdn-cgi/access/certs") {
      return Response.json({ keys: [jwk] });
    }
    assert.ok(allowedRoutes.has(request.url), "Only the reserved synthetic route is eligible");
    return new Response("ready");
  },
});
const persistence = await mkdtemp(resolve(process.env.EWE_TASK08_PERSIST_ROOT, "task-history-"));
options.resourcePersistencePath = persistence;
let worker;

const service = "http://fixture.test/ewe.sandbox.control.v1.SandboxService/";
const tool = { Wrangler: "4.170.0" };
const workload = "publication-fixture";

function frame(value) {
  const bytes = Buffer.from(JSON.stringify(value));
  const header = Buffer.alloc(5);
  header.writeUInt32BE(bytes.length, 1);
  return Buffer.concat([header, bytes]);
}

async function call(rpc, value, subject = "owner", stream = false, metadata = {}) {
  return worker.dispatchFetch(service + rpc, {
    method: "POST",
    headers: {
      "Content-Type": stream ? "application/connect+json" : "application/json",
      "Connect-Protocol-Version": "1",
      "CF-Access-JWT-Assertion": assertion(subject),
      ...metadata,
    },
    body: stream ? value : JSON.stringify(value),
  });
}

async function frames(response) {
  assert.equal(response.status, 200);
  let bytes = Buffer.from(await response.arrayBuffer());
  const output = [];
  while (bytes.length > 0) {
    const size = bytes.readUInt32BE(1);
    assert.ok(bytes.length >= 5 + size);
    output.push(JSON.parse(bytes.subarray(5, 5 + size)));
    bytes = bytes.subarray(5 + size);
  }
  return output;
}

async function reserve(source, task) {
  const bytes = Buffer.from(source);
  const sha256 = createHash("sha256").update(bytes).digest("hex");
  const artifact = { length: bytes.length, sha256 };
  const manifest = {
    project, name: workload, tool, source_sha256: sha256, sandboxfile_sha256: sha256,
    main_module: "index.js",
    modules: [{ name: "index.js", content_type: "application/javascript+module", artifact }],
  };
  const output = await frames(await call("WorkloadStage", Buffer.concat([
    frame({ Begin: {
      requirements: { name: workload, kind: { Worker: { tool } } },
      length: bytes.length, sha256,
      manifest: { sandboxfile_sha256: sha256, startup: [], worker: manifest },
    } }),
    frame({ Chunk: [...bytes] }),
   ]), "owner", true, { "x-ewe-sandbox-task-id": task }));
  assert.equal(output[1]?.error, undefined, JSON.stringify(output));
  assert.match(output[0].worker_destination.script, /^ewe-wl-[a-f0-9]{56}$/);
  return output[0];
}

function failure(response) {
  assert.ok(response.status >= 400);
}

async function success(rpc, value) {
  const response = await call(rpc, value);
  assert.equal(response.status, 200, await response.clone().text());
  return response.json();
}

const id = "8000000000000001";
const scope = {
  plane: project,
  personal: { version: 2, account, owner: email, name },
  caller: { access: { email } },
};
const initial = {
  id,
  operation: "deploy",
  scope,
  target: { host: name, workload },
  created_ms: Date.now(),
};
const event = {
  task: id,
  writer: "client",
  sequence: 1,
  attempt: 1,
  timestamp_ms: Date.now(),
  step: "record_intent",
  previous: "queued",
  state: "running",
};
const sync = { id, initial, events: [event], after_client_sequence: 1, after_server_sequence: 0 };
const read = { id, events: [], after_client_sequence: 0, after_server_sequence: 0 };

async function operation(task, operation, target) {
  const query = { ...read, id: task };
  await success("TaskHistorySync", {
    ...query,
    initial: { ...initial, id: task, operation, target },
    events: [{ ...event, task }],
    after_client_sequence: 1,
  });
  return { query, headers: { "x-ewe-sandbox-task-id": task } };
}

async function verifyRecoveredActivation() {
  const deploy = await operation("8000000000000030", "deploy", { host: name, workload });
  const receipt = await reserve("export default { fetch() {} }", deploy.query.id);
  const waiting = await success("TaskHistorySync", deploy.query);
  const claim = "8000000000000031";
  await success("TaskHistoryRecover", {
    id: deploy.query.id, action: "resume", expected_revision: waiting.snapshot.revision, claim,
  });
  const activation = frame({
    ...receipt,
    worker_publication: { deployment: receipt.id, address: receipt.worker_destination.address },
  });
  allowedRoutes.add(receipt.worker_destination.address + "/");
  const metadata = { ...deploy.headers, "x-ewe-sandbox-task-claim": claim };
  const wrongClaim = { ...deploy.headers, "x-ewe-sandbox-task-claim": "8000000000000032" };
  const denied = await frames(await call("WorkloadActivate", activation, "owner", true, wrongClaim));
  assert.ok(denied.some((entry) => entry.error), JSON.stringify(denied));
  assert.equal((await success("TaskHistorySync", deploy.query)).snapshot.state, "recovering");
  const selected = await frames(await call("WorkloadActivate", activation, "owner", true, metadata));
  assert.equal(selected[1]?.ready?.service_address, receipt.worker_destination.address, JSON.stringify(selected));
  const completed = await success("TaskHistorySync", deploy.query);
  assert.equal(completed.snapshot.state, "completed");
  assert.equal(completed.events.at(-1).step, "select");
  assert.deepEqual(completed.events.at(-1).evidence.selected, {
    id: receipt.id, address: receipt.worker_destination.address,
  });
  await success("TaskHistoryRelease", { id: deploy.query.id, expected_revision: completed.snapshot.revision, claim });
  const stop = await call("Stop", { sandbox_id: receipt.id }, "owner");
  assert.equal(stop.status, 200, await stop.clone().text());
  const cleanup = await success("WorkerCleanupClaim", { name: workload, abandon: null });
  assert.deepEqual(cleanup.candidates.map((entry) => entry.receipt), [receipt.id]);
  await success("WorkerCleanupAck", { name: workload, receipt: receipt.id });
  assert.deepEqual((await success("List", {})).sandboxes, []);
}

async function verifyOrdinaryOperations() {
  const list = await operation("8000000000000020", "list", { host: name });
  const wrongCaller = await call("List", {}, "different-verified-subject", false, list.headers);
  failure(wrongCaller);
  const reply = await call("List", {}, "owner", false, list.headers);
  assert.equal(reply.status, 200, await reply.clone().text());
  assert.deepEqual((await reply.json()).sandboxes, []);
  const saved = await success("TaskHistorySync", list.query);
  assert.equal(saved.snapshot.state, "completed");
  assert.deepEqual(saved.events.map((entry) => entry.step), ["read", "read"]);
  assert.deepEqual(saved.events.at(-1).evidence, { listed: { count: 0 } });
  failure(await call("List", {}, "owner", false, list.headers));

  const deploy = await operation("8000000000000021", "deploy", { host: name, workload });
  const receipt = await reserve("export default { fetch() {} }", deploy.query.id);
  const cleanup = await operation("8000000000000022", "cleanup", { host: name, workload });
  const ack = { name: workload, receipt: receipt.id };
  failure(await call("WorkerCleanupAck", ack, "owner", false, cleanup.headers));
  const claim = await call("WorkerCleanupClaim", { name: workload, abandon: receipt.id },
    "owner", false, cleanup.headers);
  assert.equal(claim.status, 200, await claim.clone().text());
  assert.deepEqual((await claim.json()).candidates.map((entry) => entry.receipt), [receipt.id]);
  const claimed = await success("TaskHistorySync", cleanup.query);
  assert.equal(claimed.snapshot.state, "waiting");
  const acknowledged = await call("WorkerCleanupAck", ack, "owner", false, cleanup.headers);
  assert.equal(acknowledged.status, 200, await acknowledged.clone().text());
  const completed = await success("TaskHistorySync", cleanup.query);
  assert.equal(completed.snapshot.state, "completed");
  assert.deepEqual(completed.events.at(-1).evidence, { removed: { id: receipt.id } });
  assert.equal((await call("WorkerCleanupAck", ack, "owner", false, cleanup.headers)).status, 200);
  assert.deepEqual(await success("TaskHistorySync", cleanup.query), completed);
}

try {
  worker = new Miniflare(options);
  const first = await success("TaskHistorySync", sync);
  assert.equal(first.acknowledged_client_sequence, 1);
  assert.equal(first.snapshot.state, "queued");
  assert.deepEqual(await success("TaskHistorySync", sync), first);
  const other = await call("TaskHistoryList", { limit: 10 }, "different-verified-subject");
  assert.equal(other.status, 200);
  assert.deepEqual((await other.json()).tasks, []);
  await failure(await call("TaskHistorySync", { ...sync, events: [{ ...event, writer: "control_plane" }] }));

  const receipt = await reserve("export default {}", id);
  const waiting = await success("TaskHistorySync", read);
  assert.equal(waiting.snapshot.state, "waiting");
  assert.equal(waiting.events.at(-1).evidence.provider.receipt, receipt.id);

  await worker.dispose();
  worker = new Miniflare(options);
  assert.deepEqual(await success("TaskHistorySync", read), waiting);

  const claim = "8000000000000010";
  const otherClaim = "8000000000000011";
  const recovery = { id, action: "cancel", expected_revision: waiting.snapshot.revision, claim };
  const attempts = await Promise.all([
    call("TaskHistoryRecover", recovery),
    call("TaskHistoryRecover", { ...recovery, claim: otherClaim }),
  ]);
  assert.equal(attempts.filter((response) => response.status === 200).length, 1);
  const winner = attempts[0].status === 200 ? claim : otherClaim;
  const metadata = { "x-ewe-sandbox-task-id": id, "x-ewe-sandbox-task-claim": winner };
  const cleanup = (name, abandon) => call("WorkerCleanupClaim", { name, abandon }, "owner", false, metadata);
  await failure(await cleanup(workload, null));
  await failure(await cleanup(workload, "800000000012"));
  await failure(await cleanup("another-workload", receipt.id));
  await failure(await call("WorkerCleanupAck", { name: workload, receipt: receipt.id }, "owner", false, metadata));
  const claimResponse = await cleanup(workload, receipt.id);
  assert.equal(claimResponse.status, 200, await claimResponse.clone().text());
  assert.deepEqual((await claimResponse.json()).candidates.map((entry) => entry.receipt), [receipt.id]);
  const accepted = await call("WorkerCleanupAck", { name: workload, receipt: receipt.id }, "owner", false, metadata);
  assert.equal(accepted.status, 200, await accepted.clone().text());
  assert.equal((await success("TaskHistorySync", read)).snapshot.state, "canceled");
  await verifyOrdinaryOperations();
  await verifyRecoveredActivation();
  console.log("Worker task history preserves ordered receipts, caller scope, list results and cleanup acknowledgments.");
} finally {
  await worker?.dispose();
  await rm(persistence, { recursive: true, force: true });
}
