// See ../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md#check-worker-publication-authorization-locally.
import assert from "node:assert/strict";
import { createHash, generateKeyPairSync, sign } from "node:crypto";
import { realpath } from "node:fs/promises";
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

function assertion(subject, claims = {}) {
  const now = Math.floor(Date.now() / 1000);
  const message = [
    b64({ alg: "RS256", kid: jwk.kid, typ: "JWT" }),
    b64({ aud: [audience], exp: now + 60, iat: now, iss: issuer, sub: subject, email, type: "app", ...claims }),
  ].join(".");
  return message + "." + sign("RSA-SHA256", Buffer.from(message), privateKey).toString("base64url");
}

const allowedRoutes = new Set();
const routeResponses = new Map();
const pendingRoutes = new Map();
const worker = new Miniflare(convertV4MiniflareOptions({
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
    if (request.url === issuer + "/cdn-cgi/access/certs") {
      return Response.json({ keys: [jwk] });
    }
    assert.ok(allowedRoutes.has(request.url), "Only a reserved route can be probed");
    assert.equal(request.headers.has("authorization"), false);
    const responses = routeResponses.get(request.url);
    if (responses?.length) return responses.shift();
    if (pendingRoutes.has(request.url)) {
      pendingRoutes.set(request.url, pendingRoutes.get(request.url) + 1);
      return new Response("error code: 1042", { status: 404, headers: { "cf-ray": "fixture" } });
    }
    return new Response("ready");
  },
}));

const service = "http://fixture.test/ewe.sandbox.control.v1.SandboxService/";
const tool = { Wrangler: "4.170.0" };
const workload = "publication-fixture";

function frame(value) {
  const bytes = Buffer.from(JSON.stringify(value));
  const header = Buffer.alloc(5);
  header.writeUInt32BE(bytes.length, 1);
  return Buffer.concat([header, bytes]);
}

async function call(rpc, value, subject = "owner", stream = false, options = {}) {
  return worker.dispatchFetch(service + rpc, {
    method: "POST",
    headers: {
      "Content-Type": stream ? "application/connect+json" : "application/json",
      "Connect-Protocol-Version": "1",
      "CF-Access-JWT-Assertion": assertion(subject, options.claims),
      ...options.headers,
    },
    body: stream ? value : JSON.stringify(value),
    signal: options.signal,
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

async function reserve(source, expected_id = null) {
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
      requirements: { name: workload, kind: { Worker: { tool } }, expected_id },
      length: bytes.length, sha256,
      manifest: { sandboxfile_sha256: sha256, startup: [], worker: manifest },
    } }),
    frame({ Chunk: [...bytes] }),
  ]), "owner", true));
  assert.equal(output[1]?.error, undefined, JSON.stringify(output));
  assert.match(output[0].worker_destination.script, /^ewe-wl-[a-f0-9]{56}$/);
  return output[0];
}

function activation(receipt, address = receipt.worker_destination.address) {
  return frame({ ...receipt, worker_publication: { deployment: receipt.id, address } });
}

async function failure(response) {
  if (response.status !== 200) return assert.ok(response.status >= 400);
  const result = await frames(response);
  assert.ok(result.some((message) => message.error), JSON.stringify(result));
}

async function success(rpc, value) {
  const response = await call(rpc, value);
  assert.equal(response.status, 200, await response.clone().text());
  return response.json();
}

try {
  for (const claims of [{ aud: ["foreign"] }, { iss: "https://foreign.cloudflareaccess.com" }]) {
    const denied = await call("WorkloadPreflight", { name: workload, kind: { Worker: { tool } } }, "owner", false, { claims });
    assert.equal(denied.status, 401, await denied.clone().text());
    assert.equal((await denied.json()).code, "unauthenticated");
  }
  await success("WorkloadPreflight", { name: workload, kind: { Worker: { tool } } });
  const first = await reserve("export default {}");
  const request = (abandon) => ({ name: workload, abandon });
  const ack = (receipt) => ({ name: workload, receipt });

  await failure(await call("WorkloadActivate", activation(first), "other-subject", true));
  await failure(await call("WorkloadActivate", activation(first, "https://foreign.invalid"), "owner", true));
  assert.deepEqual((await success("WorkerCleanupClaim", request(null))).candidates, []);

  const firstRoute = first.worker_destination.address + "/";
  allowedRoutes.add(firstRoute);
  const initialResponses = [
    new Response("provider route is pending", { status: 404, headers: { "cf-error-type": "1022" } }),
    new Response("error code: 1042\n", { status: 404, headers: { "cf-ray": "fixture" } }),
    new Response("application route is missing", { status: 404, headers: { "cf-ray": "fixture" } }),
  ];
  routeResponses.set(firstRoute, initialResponses);
  const selected = await frames(await call("WorkloadActivate", activation(first), "owner", true));
  assert.equal(selected[1]?.ready?.service_address, first.worker_destination.address, JSON.stringify(selected));
  assert.equal(initialResponses.length, 0, "Probe retries stop at the application's own response");
  routeResponses.set(firstRoute, [
    new Response("application route is missing", { status: 404, headers: { "cf-ray": "fixture" } }),
  ]);
  const fetchRequest = frame({ sandbox_id: first.id, method: "GET", path: "/", headers: [], body: "" });
  const fetched = await frames(await call("WorkloadFetch", fetchRequest, "owner", true));
  assert.equal(fetched[0]?.Head?.status, 404, JSON.stringify(fetched));
  const content = Buffer.concat(fetched.flatMap(({ Chunk }) => Chunk ? [Buffer.from(Chunk.data, "base64")] : []));
  assert.equal(content.toString(), "application route is missing");
  await failure(await call("WorkloadActivate", activation(first), "owner", true));
  const status = await success("WorkloadStatus", { id: first.id });
  assert.deepEqual(status.ready, selected[1].ready);
  await failure(await call("WorkloadActivate", frame({
    ...first,
    worker_publication: { deployment: "different", address: first.worker_destination.address },
  }), "owner", true));
  await failure(await call("WorkerCleanupClaim", request(first.id)));
  await failure(await call("WorkerCleanupAck", ack(first.id)));

  const interrupted = await reserve("export default { fetch() {} }", first.id);
  const pending = { receipt: interrupted.id, destination: interrupted.worker_destination };
  await failure(await call("Stop", { sandbox_id: interrupted.id }));
  await failure(await call("Kill", { sandbox_id: interrupted.id }));
  assert.deepEqual(await success("WorkerCleanupClaim", request(null)), {
    candidates: [],
    pending: [pending],
  });
  const foreign = await call("WorkerCleanupClaim", request(null), "other-subject");
  assert.deepEqual(await foreign.json(), { candidates: [] });
  await failure(await call("WorkerCleanupAck", ack(interrupted.id)));
  await failure(await call("WorkerCleanupClaim", request(interrupted.id), "other-subject"));
  assert.deepEqual((await success("WorkerCleanupClaim", request(interrupted.id))).candidates, [
    pending,
  ]);
  await failure(await call("WorkerCleanupAck", ack(interrupted.id), "other-subject"));
  await success("WorkerCleanupAck", ack(interrupted.id));
  await failure(await call("WorkloadActivate", activation(interrupted), "owner", true));

  const unavailable = await reserve("export default { fetch() { return null } }", first.id);
  const unavailableRoute = unavailable.worker_destination.address + "/";
  allowedRoutes.add(unavailableRoute);
  pendingRoutes.set(unavailableRoute, 0);
  await failure(await call("WorkloadActivate", activation(unavailable), "owner", true, {
    headers: { "Connect-Timeout-Ms": "900" },
    signal: AbortSignal.timeout(5000),
  }));
  assert.ok(pendingRoutes.get(unavailableRoute) > 0, "The exact candidate route is probed before the deadline");
  assert.equal((await success("WorkloadPreflight", { name: workload, kind: { Worker: { tool } } })).existing_id, first.id);
  const survivor = await frames(await call("WorkloadFetch", fetchRequest, "owner", true));
  assert.equal(survivor[0]?.Head?.status, 200, JSON.stringify(survivor));
  const inactive = { receipt: unavailable.id, destination: unavailable.worker_destination };
  assert.deepEqual((await success("WorkerCleanupClaim", request(unavailable.id))).candidates, [inactive]);
  await success("WorkerCleanupAck", ack(unavailable.id));
  pendingRoutes.delete(unavailableRoute);

  const replacement = await reserve("export default { fetch() {} }", first.id);
  allowedRoutes.add(replacement.worker_destination.address + "/");
  const replaced = await frames(await call("WorkloadActivate", activation(replacement), "owner", true));
  assert.equal(replaced[1]?.ready?.id, replacement.id, JSON.stringify(replaced));
  assert.deepEqual((await success("WorkerCleanupClaim", request(null))).candidates, [
    { receipt: first.id, destination: first.worker_destination },
  ]);
  await success("WorkerCleanupAck", ack(first.id));
  await failure(await call("WorkerCleanupAck", ack(replacement.id)));
  await success("Stop", { sandbox_id: replacement.id });
  assert.deepEqual((await success("WorkerCleanupClaim", request(null))).candidates, [
    { receipt: replacement.id, destination: replacement.worker_destination },
  ]);
  await success("WorkerCleanupAck", ack(replacement.id));
  assert.deepEqual((await success("WorkerCleanupClaim", request(null))).candidates, []);
  console.log("The authenticated caller can retire only its inactive Worker candidates.");
} finally {
  await worker.dispose();
}
