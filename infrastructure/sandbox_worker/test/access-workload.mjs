// See ../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#private-services.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash, generateKeyPairSync, sign } from "node:crypto";
import { mkdtemp, readdir, realpath, rm, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";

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
const serviceImage = process.env.EWE_PRIVATE_SERVICE_FIXTURE_IMAGE;
const dockerHost = process.env.DOCKER_HOST;
if (serviceImage) {
  assert.match(dockerHost, /^unix:\/\/.*\/\.kiri\/run\/docker\.sock$/);
  assert.equal(process.env.DOCKER_CONTEXT, "kiri");
  const docker = (...args) => execFileSync("docker", args, { encoding: "utf8" }).trim();
  assert.equal(docker("context", "inspect", "kiri", "--format", "{{.Endpoints.docker.Host}}"), dockerHost);
  assert.equal(docker("image", "inspect", "--format", "{{.Os}}/{{.Architecture}}", serviceImage), "linux/amd64");
}
const base = { Oci: "docker.io/library/python@sha256:5d6f524024bca435ef0e1202bdc601fa883718491fc0a53bd139d08aeef2d419" };
const service = "/ewe.sandbox.control.v1.SandboxService/";
const containerService = "/ewe.sandbox.container.v1.ContainerService/";
const privateHeader = "ewe-forwarded-workload-owner";
const fixturePort = 8021;
const fixturePath = "/version";
const fixtureProgram = (reply, startupDelay) => String.raw`from http.server import BaseHTTPRequestHandler, HTTPServer
from time import sleep
from uuid import uuid4

reply = ${JSON.stringify(reply)}
if ${startupDelay}:
    reply += str(uuid4()) + "\n"

class FixtureService(BaseHTTPRequestHandler):
    def do_HEAD(self):
        self.server.probed = self.path == "/"
        self.send_response(204)
        self.end_headers()

    def do_GET(self):
        if self.path != ${JSON.stringify(fixturePath)} or not getattr(self.server, "probed", False):
            self.send_error(503, "The Worker must send its readiness probe first.")
            return
        self.send_response(200)
        self.end_headers()
        self.wfile.write(reply.encode("utf-8"))

sleep(${startupDelay})
server = HTTPServer(("0.0.0.0", ${fixturePort}), FixtureService)
server.serve_forever()
`;
function projectFingerprint(account, email) {
  const digest = createHash("sha256").update("ewe-sandbox-personal-host-v2");
  for (const field of [account, email.toLowerCase(), "fixture"]) {
    const length = Buffer.alloc(8);
    length.writeBigUInt64BE(BigInt(Buffer.byteLength(field)));
    digest.update(length).update(field);
  }
  const worker = "ewe-ph-" + digest.digest("hex").slice(0, 56);
  return createHash("sha256").update(account).update(Buffer.of(0)).update(worker).digest("hex");
}

const actors = [
  { app: "owner-a-fixture", email: "owner-a@example.test", sub: "owner-a", account: "a".repeat(32) },
  { app: "owner-b-fixture", email: "owner-b@example.test", sub: "owner-b", account: "b".repeat(32) },
].map((actor) => ({ ...actor, project: projectFingerprint(actor.account, actor.email) }));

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
    ...(serviceImage ? { containerEngine: dockerHost } : {}),
    durableObjects: {
      SANDBOX: {
        className: "SandboxDo", useSQLite: true,
        ...(serviceImage ? { container: { imageName: serviceImage } } : {}),
      },
      SANDBOX_INDEX: { className: "SandboxIndexDo", useSQLite: true },
    },
    bindings: {
      ...(actor.token ? { SANDBOX_TOKEN: actor.token } : {
        EWE_SANDBOX_ACCESS_MODE: "personal",
        EWE_SANDBOX_ACCESS_TEAM: "fixture",
        EWE_SANDBOX_ACCESS_AUDIENCE: actor.app,
        EWE_SANDBOX_ACCESS_APPLICATION: actor.app,
      }),
      ...(actor.account && { EWE_SANDBOX_ACCOUNT_ID: actor.account }),
      EWE_SANDBOX_HOST_NAME: "fixture",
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

function upload(payload, parts, name = "same-name") {
  const bytes = Buffer.from(payload);
  return Buffer.concat([
    frame({ Begin: {
      requirements: { name, kind: { Program: { arch: "x86_64" } }, runtime: { base, entry: "python3" } },
      length: bytes.length,
      sha256: createHash("sha256").update(bytes).digest("hex"),
      manifest: { sandboxfile_sha256: "b".repeat(64), startup: ["python3", "server.py"], service_port: 8080 },
    } }),
    ...(parts ?? [bytes]).map((part) => frame({ Chunk: [...part] })),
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

async function call(worker, method, body, token, extra = {}, servicePrefix = service, signal = AbortSignal.timeout(180_000)) {
  const headers = {
    "Content-Type": "application/connect+json",
    "Connect-Protocol-Version": "1",
    ...extra,
  };
  if (token) headers["CF-Access-JWT-Assertion"] = token;
  return worker.dispatchFetch("http://fixture.test" + servicePrefix + method, {
    method: "POST", headers, body, signal,
  });
}

async function expectStreamError(response, code, reason) {
  assert.equal(response.status, 200);
  const frames = messages(Buffer.from(await response.arrayBuffer()));
  assert.equal(frames.length, 1, JSON.stringify(frames));
  assert.equal(frames[0].flags, 2);
  assert.equal(frames[0].message.error.code, code, JSON.stringify(frames));
  if (reason) assert.match(frames[0].message.error.message, reason);
}

// See ../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-a-rejected-upload.
async function checkWorkloadTransferLimits(worker, actor) {
  const name = "transfer-limits";
  const maxPartBytes = 64 * 1024;
  const prefix = Buffer.from("prefix");
  const boundary = Buffer.alloc(maxPartBytes, 1);
  const archive = Buffer.concat([prefix, boundary]);
  const badPart = Buffer.alloc(maxPartBytes + 1, 1);
  const cases = [
    {
      payload: Buffer.concat([prefix, badPart]),
      parts: [prefix, badPart],
      code: "invalid_argument",
      reason: /workload chunk has an invalid size/,
    },
    {
      payload: archive,
      parts: [prefix, Buffer.alloc(maxPartBytes, 2)],
      code: "internal",
      reason: /artifact hash mismatch/,
    },
    {
      payload: archive,
      parts: [prefix],
      code: "invalid_argument",
      reason: /upload ended before its declared length/,
    },
  ];
  const stage = (payload, parts) =>
    call(worker, "WorkloadStage", upload(payload, parts, name), assertion(actor));
  for (const { payload, parts, code, reason } of cases) {
    const response = await stage(payload, parts);
    await expectStreamError(response, code, reason);
  }
  const receipts = await successfulStream(stage(archive, [prefix, boundary]));
  assert.equal(receipts.length, 1);
  assert.match(receipts[0].id, /^[a-f0-9]{12}$/);
  console.log("WorkloadStage accepts a 64 KiB part and issues no receipt for an oversized, corrupt, or short upload.");
}

// See ../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#read-a-workload-receipt.
async function checkReceiptCollision(worker, actor) {
  const namespace = await worker.getDurableObjectNamespace("SANDBOX", actor.app);
  const id = "0123456789ab";
  const stub = namespace.get(namespace.idFromName(id));
  const issuerLength = Buffer.alloc(8);
  issuerLength.writeBigUInt64BE(BigInt(Buffer.byteLength(issuer)));
  const fingerprint = createHash("sha256")
    .update("ewe-cloudflare-access-workload-v1").update(issuerLength)
    .update(issuer).update(actor.sub).digest();
  const headers = {
    "Content-Type": "application/connect+json",
    "Connect-Protocol-Version": "1",
    "x-ewe-sandbox-id": id,
    [privateHeader]: JSON.stringify({ project: actor.project, fingerprint: [...fingerprint] }),
  };
  const stage = (body) => stub.fetch("http://fixture.test" + service + "WorkloadStage", {
    method: "POST", headers, body, signal: AbortSignal.timeout(15_000),
  });
  const invalid = upload(Buffer.from("archive"), [Buffer.from("invalid")], "receipt-collision");
  await expectStreamError(await stage(invalid), "internal", /artifact hash mismatch/);
  const valid = upload(Buffer.from("archive"), [Buffer.from("archive")], "receipt-collision");
  await expectStreamError(await stage(valid), "invalid_argument", /already reserved a workload receipt/);

  const raceId = "0123456789ac";
  const race = namespace.get(namespace.idFromName(raceId));
  const submit = () => race.fetch("http://fixture.test" + service + "WorkloadStage", {
    method: "POST", headers: { ...headers, "x-ewe-sandbox-id": raceId }, body: valid,
    signal: AbortSignal.timeout(15_000),
  });
  const replies = await Promise.all([submit(), submit()]);
  const frames = (await Promise.all(replies.map(async (reply) => {
    assert.equal(reply.status, 200);
    return messages(Buffer.from(await reply.arrayBuffer()));
  }))).flat();
  const issued = frames.filter(({ flags }) => flags === 0);
  const denied = frames.filter(({ flags, message }) => flags === 2 && message.error);
  assert.deepEqual(issued.map(({ message }) => message), [{ id: raceId }]);
  assert.equal(denied.length, 1);
  assert.equal(denied[0].message.error.code, "invalid_argument");

  const status = await unary(worker, "WorkloadStatus", { id }, assertion(actor));
  assert.equal(status.status, 200);
  assert.equal(await status.json(), "failed");
  await expectReceiptStatusDenied(worker, actor, { id });
}

function expectUnauthenticated(response) {
  return expectStreamError(response, "unauthenticated");
}

async function successfulStream(pending) {
  const response = await pending;
  if (response.status !== 200) assert.fail(await response.text());
  const frames = messages(Buffer.from(await response.arrayBuffer()));
  const end = frames.pop();
  assert.equal(end?.flags, 2, JSON.stringify(frames));
  assert.equal(end.message.error, undefined, JSON.stringify(end.message.error));
  assert.ok(frames.every(({ flags }) => flags === 0));
  return frames.map(({ message }) => message);
}

const privateRequirements = {
  name: "private-fixture", kind: { Program: { arch: "x86_64" } },
  runtime: { base, entry: "python3" },
};

async function stageProgram(worker, actor, reply, requirements = privateRequirements, startupDelay = 0) {
  const dir = await mkdtemp(join(process.cwd(), ".private-service-fixture-"));
  try {
    const recipe = `FROM oci:${base.Oci}\nCMD ["python3", "service.py"]\nEXPOSE ${fixturePort}\n`;
    await writeFile(join(dir, "Sandboxfile"), recipe);
    await writeFile(join(dir, "service.py"), fixtureProgram(reply, startupDelay));
    const files = execFileSync("tar", ["--format", "ustar", "-cf", "-", "-C", dir, "Sandboxfile", "service.py"]);
    const archive = gzipSync(files);
    const hash = (value) => createHash("sha256").update(value).digest("hex");
    const body = Buffer.concat([
      frame({ Begin: {
        requirements,
        length: archive.length, sha256: hash(archive),
        manifest: { sandboxfile_sha256: hash(recipe), startup: ["python3", "service.py"], service_port: fixturePort },
      } }),
      frame({ Chunk: [...archive] }),
    ]);
    const [receipt] = await successfulStream(call(worker, "WorkloadStage", body, assertion(actor)));
    return receipt;
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}

function unary(worker, method, body, token) {
  return worker.dispatchFetch("http://fixture.test" + service + method, {
    method: "POST",
    headers: { "Content-Type": "application/json", "CF-Access-JWT-Assertion": token },
    body: JSON.stringify(body), signal: AbortSignal.timeout(30_000),
  });
}

async function expectReceiptStatusDenied(worker, actor, receipt) {
  const response = await unary(worker, "WorkloadStatus", receipt, assertion(actor, { sub: "foreign" }));
  assert.equal(response.status, 401);
  assert.equal((await response.json()).code, "unauthenticated");
}

async function checkOwnService({ worker, actor, id, reply, request }) {
  const preflight = await unary(worker, "WorkloadPreflight", privateRequirements, assertion(actor));
  assert.equal(preflight.status, 200, await preflight.clone().text());
  assert.equal((await preflight.json()).existing_id, id);
  const output = await successfulStream(call(worker, "WorkloadFetch", request, assertion(actor)));
  expectServiceReply(output, reply);
}

function expectServiceReply(output, reply) {
  assert.equal(output[0]?.Head?.status, 200, JSON.stringify(output));
  const body = Buffer.concat(output.slice(1).map(({ Chunk }) => Buffer.from(Chunk.data, "base64")));
  assert.equal(body.toString(), reply);
}

// See ../../../backends/foundation_sandbox/docs/guides/local/how-to-check-background-command-deadlines.md.
async function checkBackgroundResult({ worker, actor, id }) {
  const request = { sandbox_id: id, exec_id: "beef".repeat(4) };
  const run = await call(worker, "Exec", frame({
    ...request,
    background: true,
    argv: ["/bin/sh", "-c", "sleep 1; printf 'private stdout'; printf 'private stderr' >&2; exit 19"],
    env: [],
    stdin: false,
    timeout_ms: 15_000,
  }), assertion(actor));
  assert.equal(run.status, 200);
  const reader = run.body.getReader();
  let prefix = Buffer.alloc(0);
  try {
    while (prefix.length < 5 || prefix.length < 5 + prefix.readUInt32BE(1)) {
      const { done, value } = await reader.read();
      assert.equal(done, false, "the guest accepts the background command");
      prefix = Buffer.concat([prefix, Buffer.from(value)]);
    }
    const [first] = messages(prefix.subarray(0, 5 + prefix.readUInt32BE(1)));
    assert.ok(first?.message?.event?.Started?.pid > 0, JSON.stringify(first));
  } finally {
    await reader.cancel();
  }

  const foreign = assertion(actor, { sub: "different-owner" });
  const spoofed = { "ewe-forwarded-exec-caller": JSON.stringify({
    project: actor.project,
    fingerprint: Array(32).fill(7),
  }) };
  await expectUnauthenticated(await call(worker, "ExecResult", frame(request), foreign, spoofed));

  let retained;
  for (let attempt = 0; attempt < 20; attempt += 1) {
    retained = await successfulStream(call(worker, "ExecResult", frame(request), assertion(actor)));
    if (retained.at(-1)?.Finished) break;
    assert.deepEqual(retained, ["Running"]);
    await new Promise((resolve) => setTimeout(resolve, 250));
  }
  assert.deepEqual(retained.at(-1)?.Finished, {
    code: 19, signal: null, timed_out: false, truncated: false,
  });
  const output = (kind) => Buffer.concat(retained.flatMap((event) =>
    event[kind] ? [Buffer.from(event[kind].data, "base64")] : [],
  )).toString();
  assert.equal(output("Stdout"), "private stdout");
  assert.equal(output("Stderr"), "private stderr");
  assert.deepEqual(
    await successfulStream(call(worker, "ExecResult", frame(request), assertion(actor))),
    retained,
  );
  console.log("The verified owner reads the original command result after disconnect.");
}

async function checkPrivateServices(workers) {
  const active = [];
  try {
    for (const [index, worker] of workers.entries()) {
      const actor = actors[index];
      const reply = `staged-private-service-${actor.sub}-${process.pid}\n`;
      const receipt = await stageProgram(worker, actor, reply);
      const events = await successfulStream(call(worker, "WorkloadActivate", frame(receipt), assertion(actor)));
      const id = events.find((event) => event.ready)?.ready?.id;
      assert.match(id, /^[0-9a-f]{12}$/, JSON.stringify(events));
      const serviceRequest = { method: "GET", path: fixturePath, headers: [], body: "" };
      const request = frame({ sandbox_id: id, ...serviceRequest });
      const portRequest = frame({ container_id: id, port: fixturePort, request: serviceRequest });
      active.push({ worker, actor, id, reply, request, portRequest });
      assert.equal(id, receipt.id);
    }
    assert.notEqual(active[0].id, active[1].id);
    for (const [index, current] of active.entries()) {
      const { worker, actor, id, reply, request, portRequest } = current;
      const other = active[1 - index];
      const foreign = assertion(actor, { sub: "different-owner" });
      const forged = { [privateHeader]: JSON.stringify({ project: actor.project, fingerprint: Array(32).fill(7) }) };
      for (const token of [undefined, foreign, assertion(other.actor)]) {
        await expectUnauthenticated(await call(worker, "WorkloadFetch", request, token, forged));
        await expectUnauthenticated(await call(worker, "Fetch", portRequest, token, forged, containerService));
      }
      await expectUnauthenticated(await call(worker, "WorkloadFetch", other.request, assertion(actor)));
      await expectStreamError(
        await call(worker, "Fetch", other.portRequest, assertion(actor), {}, containerService),
        "not_found",
      );
      const stop = await unary(worker, "Stop", { sandbox_id: id }, foreign);
      assert.equal(stop.status, 401, await stop.clone().text());
      assert.equal((await stop.json()).code, "unauthenticated");
      await checkOwnService(current);
      const forwarded = await successfulStream(call(worker, "Fetch", portRequest, assertion(actor), {}, containerService));
      expectServiceReply(forwarded, reply);
      const direct = await worker.dispatchFetch("http://fixture.test" + fixturePath, {
        headers: { "CF-Access-JWT-Assertion": assertion(actor) },
      });
      assert.equal(direct.status, 404, await direct.text());
      if (process.env.EWE_CHECK_BACKGROUND_RESULT === "1") await checkBackgroundResult(current);
    }
    console.log("Two local projects select the same workload name and return their own staged replies.");
    console.log("Both owners also fetch their service through the explicit port RPC. Direct HTTP returns 404.");
    console.log("Anonymous, foreign-subject and foreign-project requests fail. Both workloads survive denied Stop.");
  } finally {
    const stopped = await Promise.allSettled(active.map(async ({ worker, actor, id }) => {
      const response = await unary(worker, "Stop", { sandbox_id: id }, assertion(actor));
      if (response.status !== 200) assert.fail(await response.text());
      await response.body?.cancel();
    }));
    const failures = stopped.filter((result) => result.status === "rejected");
    if (failures.length) throw new AggregateError(failures.map(({ reason }) => reason), "Cannot stop the local services.");
  }
}

async function checkDetachedActivation(worker, actor, callerDeadline) {
  const name = callerDeadline ? "deadline-activation" : "detached-activation";
  const requirements = { ...privateRequirements, name };
  const reply = `detached-workload-${process.pid}\n`;
  const receipt = await stageProgram(worker, actor, reply, requirements, 4);
  const activate = (signal, headers = {}) => call(
    worker, "WorkloadActivate", frame(receipt), assertion(actor), headers, service, signal,
  );
  const preflight = async () => {
    const response = await unary(worker, "WorkloadPreflight", requirements, assertion(actor));
    assert.equal(response.status, 200, await response.clone().text());
    return (await response.json()).existing_id;
  };
  async function waitForSelection() {
    const deadline = Date.now() + 30_000;
    let selected;
    while (Date.now() < deadline) {
      selected = await preflight();
      if (selected) return selected;
      await new Promise(resolve => setTimeout(resolve, 250));
    }
    return selected;
  }
  async function stop(id) {
    assert.equal(id, receipt.id);
    const response = await unary(worker, "Stop", { sandbox_id: id }, assertion(actor));
    assert.equal(response.status, 200, await response.clone().text());
    await response.body?.cancel();
    assert.equal(await preflight(), null);
  }
  let accepted = false;
  let selected;
  let stopped = false;
  const observer = new AbortController();
  try {
    const headers = callerDeadline ? { "Connect-Timeout-Ms": String(callerDeadline) } : {};
    const signal = AbortSignal.any([observer.signal, AbortSignal.timeout(30_000)]);
    const response = await activate(signal, headers);
    assert.equal(response.status, 200);
    const reader = response.body.getReader();
    try {
      let prefix = Buffer.alloc(0);
      while (prefix.length < 5 || prefix.length < 5 + prefix.readUInt32BE(1)) {
        const { done, value } = await reader.read();
        assert.equal(done, false, "the Worker accepts the staged workload");
        prefix = Buffer.concat([prefix, Buffer.from(value)]);
      }
      const first = prefix.subarray(0, 5 + prefix.readUInt32BE(1));
      accepted = true;
      assert.deepEqual(messages(first), [{ flags: 0, message: { progress: "accepted" } }]);
      if (callerDeadline) {
        let rest = prefix.subarray(first.length);
        for (let chunk = await reader.read(); !chunk.done; chunk = await reader.read()) {
          rest = Buffer.concat([rest, Buffer.from(chunk.value)]);
        }
        const terminal = messages(rest);
        assert.equal(terminal.length, 1, JSON.stringify(terminal));
        assert.equal(terminal[0].flags, 2);
        assert.equal(terminal[0].message.error.code, "deadline_exceeded");
      }
    } finally {
      await reader.cancel();
      observer.abort();
    }

    const observerEnd = callerDeadline ? "the Connect deadline" : "disconnect";
    assert.equal(await preflight(), null, `the guest is still starting after ${observerEnd}`);
    selected = await waitForSelection();
    assert.equal(selected, receipt.id, "status recovers the original accepted deployment");

    const request = frame({
      sandbox_id: selected, method: "GET", path: fixturePath, headers: [], body: "",
    });
    const output = await successfulStream(call(worker, "WorkloadFetch", request, assertion(actor)));
    assert.equal(output[0]?.Head?.status, 200, JSON.stringify(output));
    const replyWithMarker = Buffer.concat(
      output.slice(1).map(({ Chunk }) => Buffer.from(Chunk.data, "base64")),
    ).toString();
    assert.equal(replyWithMarker.slice(0, reply.length), reply);
    assert.match(replyWithMarker.slice(reply.length), /^[0-9a-f-]{36}\n$/);

    await expectStreamError(await activate(), "invalid_argument", /receipt was already used/);
    const readback = await unary(worker, "WorkloadStatus", receipt, assertion(actor));
    assert.equal(readback.status, 200);
    const status = await readback.json();
    assert.equal(status.ready.id, selected);
    await expectReceiptStatusDenied(worker, actor, receipt);
    assert.equal(await preflight(), selected);
    expectServiceReply(
      await successfulStream(call(worker, "WorkloadFetch", request, assertion(actor))),
      replyWithMarker,
    );
    await stop(selected);
    stopped = true;
    await expectStreamError(await activate(), "invalid_argument", /receipt was already used/);
    for (let read = 0; read < 2; read += 1) {
      const historical = await unary(worker, "WorkloadStatus", receipt, assertion(actor));
      assert.equal(historical.status, 200);
      assert.deepEqual(await historical.json(), { inactive: status.ready });
    }
    assert.equal(await preflight(), null, "receipt readback does not restart a stopped workload");
    console.log(`After ${observerEnd}, receipt readback preserves the startup marker and does not restart a stopped workload.`);
  } finally {
    const id = stopped ? await preflight()
      : selected ?? (accepted ? await waitForSelection() : await preflight());
    if (id) await stop(id);
  }
}

// See the operator guide section on activation after the client disconnects.
async function checkTerminationDuringActivation(worker, actor, method) {
  const requirements = { ...privateRequirements, name: `activation-${method.toLowerCase()}` };
  const receipt = await stageProgram(worker, actor, "termination fixture\n", requirements, 4);
  const signal = AbortSignal.timeout(30_000);
  const activation = await call(
    worker, "WorkloadActivate", frame(receipt), assertion(actor), {}, service, signal,
  );
  assert.equal(activation.status, 200);
  const reader = activation.body.getReader();
  try {
    let body = Buffer.alloc(0);
    while (body.length < 5 || body.length < 5 + body.readUInt32BE(1)) {
      const { done, value } = await reader.read();
      assert.equal(done, false, "the workload must reach acceptance");
      body = Buffer.concat([body, value]);
    }
    const first = body.subarray(0, 5 + body.readUInt32BE(1));
    assert.deepEqual(messages(first), [{ flags: 0, message: { progress: "accepted" } }]);

    const preflight = () => unary(worker, "WorkloadPreflight", requirements, assertion(actor));
    const before = await preflight();
    assert.equal(before.status, 200);
    assert.equal((await before.json()).existing_id, null, "termination must start before selection");

    const termination = unary(worker, method, { sandbox_id: receipt.id }, assertion(actor));
    const readActivation = async () => {
      for (let chunk = await reader.read(); !chunk.done; chunk = await reader.read()) {
        body = Buffer.concat([body, chunk.value]);
      }
      return messages(body);
    };
    const [reply, events] = await Promise.all([termination, readActivation()]);
    assert.equal(reply.status, 200, await reply.clone().text());
    await reply.body?.cancel();
    assert.equal(events.at(-1)?.flags, 2);
    assert.equal(events.at(-1).message.error, undefined);
    assert.deepEqual(events.filter(event => event.message.ready).map(event => event.message.ready.id), [receipt.id]);

    const after = await preflight();
    assert.equal(after.status, 200);
    assert.equal((await after.json()).existing_id, null, `${method} must remove the selected workload`);
    console.log(`${method} during accepted container activation leaves no selected workload.`);
  } finally {
    await reader.cancel();
  }
}

const sessionPath = "http://fixture.test/ewe-sandbox/personal/v1/session";
const session = (worker, actor) => worker.dispatchFetch(sessionPath, {
  headers: { "CF-Access-JWT-Assertion": assertion(actor) },
});
const oldActor = { ...actors[0], app: "old-fixture", account: undefined };
const mismatched = { ...actors[0], app: "wrong-owner", email: actors[1].email };
for (const actor of [oldActor, mismatched]) {
  const worker = start(actor);
  try {
    const denied = await session(worker, actor);
    assert.equal(denied.status, 503);
    await denied.body?.cancel();
  } finally {
    await worker.dispose();
  }
}

for (const actor of [oldActor, mismatched, actors[0]]) {
  const token = "local-worker-test";
  const worker = start({ ...actor, token });
  try {
    const response = await worker.dispatchFetch("http://fixture.test" + service + "Probe", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: "{}",
    });
    if (actor === actors[0]) {
      assert.equal(response.status, 200, await response.clone().text());
      assert.deepEqual((await response.json()).personal_host, {
        version: 2, account: actor.account, owner: actor.email, name: "fixture",
      });
    } else {
      assert.equal(response.status, 503);
      await response.body?.cancel();
    }
  } finally {
    await worker.dispose();
  }
}
console.log("Token and Access reject incomplete identities and mismatched Worker fingerprints.");

const transferWorker = start(actors[0]);
try {
  await checkWorkloadTransferLimits(transferWorker, actors[0]);
} finally {
  await transferWorker.dispose();
}

const workers = actors.map(start);
try {
  const [first, second] = workers;
  const [alice, bob] = actors;
  for (const [index, worker] of workers.entries()) {
    const actor = actors[index];
    const response = await session(worker, actor);
    assert.equal(response.status, 200);
    assert.deepEqual(await response.json(), {
      host: { version: 2, account: actor.account, name: "fixture", owner: actor.email },
      signed_in_email: actor.email,
      application: actor.app,
      audience: actor.app,
    });
    const foreign = await session(worker, actors[1 - index]);
    assert.equal(foreign.status, 401);
    await foreign.body?.cancel();
  }
  console.log("Verified same-named personal plane bindings in separate accounts. An obsolete binding is rejected.");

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
  await checkReceiptCollision(first, alice);
  if (serviceImage) {
    await checkPrivateServices(workers);
    await checkDetachedActivation(workers[0], actors[0]);
    await checkDetachedActivation(workers[0], actors[0], 2000);
    await checkTerminationDuringActivation(workers[0], actors[0], "Stop");
    await checkTerminationDuringActivation(workers[0], actors[0], "Kill");
  }
} finally {
  await Promise.all(workers.map((worker) => worker.dispose()));
}
