// See the operator workflow in ../../../backends/foundation_sandbox/docs/guides/how-to-deploy-a-remote-workload.md.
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
const base = { Oci: "docker.io/library/python@sha256:" + "a".repeat(64) };
const service = "/ewe.sandbox.control.v1.SandboxService/";
const privateHeader = "ewe-forwarded-workload-owner";
const fixturePortPath = "/__fixture/saved-service-port";
const fixturePort = 8021;
// This fixture writes only the selected service port. The production Worker still
// validates assertions, stages and activates the workload, and binds its owner.
const fixtureModule = `
  import production, { SandboxDo, SandboxIndexDo } from "./index.js";
  export { SandboxIndexDo };
  export default production;
  export class FixtureSandboxDo extends SandboxDo {
    constructor(state, env) {
      super(state, env);
      this.fixtureStorage = state.storage;
    }
    async fetch(request) {
      if (request.method === "PUT" && new URL(request.url).pathname === "${fixturePortPath}") {
        await this.fixtureStorage.put("workload:service-port", [${fixturePort & 255}, ${fixturePort >> 8}]);
        return new Response(null, { status: 204 });
      }
      return super.fetch(request);
    }
  }
`;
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
      ...(serviceImage ? [{ type: "ESModule", path: resolve(modulesRoot, "private-fixture.mjs"), contents: fixtureModule }] : []),
      { type: "ESModule", path: resolve(modulesRoot, "index.js") },
      { type: "CompiledWasm", path: resolve(modulesRoot, wasm) },
    ],
    ...(serviceImage ? { containerEngine: dockerHost } : {}),
    durableObjects: {
      SANDBOX: {
        className: serviceImage ? "FixtureSandboxDo" : "SandboxDo", useSQLite: true,
        ...(serviceImage ? { container: { imageName: serviceImage } } : {}),
      },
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

async function privateService(worker, actor) {
  const dir = await mkdtemp(join(process.cwd(), ".private-service-fixture-"));
  const reply = "only-the-service-owner\n";
  const recipe = `FROM oci:${base.Oci}\nCMD ["python3", "service.py"]\n`;
  let id;
  try {
    await writeFile(join(dir, "Sandboxfile"), recipe);
    await writeFile(join(dir, "service.py"), 'print("fixture workload activated")\n');
    const files = execFileSync("tar", ["--format", "ustar", "-cf", "-", "-C", dir, "Sandboxfile", "service.py"]);
    const archive = gzipSync(files);
    const hash = (value) => createHash("sha256").update(value).digest("hex");
    const stage = Buffer.concat([
      frame({ Begin: {
        requirements: {
          name: "private-fixture", kind: { Program: { arch: "x86_64" } },
          runtime: { base, entry: "python3" },
        },
        length: archive.length, sha256: hash(archive),
        manifest: { sandboxfile_sha256: hash(recipe), startup: ["python3", "service.py"], service_port: null },
      } }),
      frame({ Chunk: [...archive] }),
    ]);
    const [receipt] = await successfulStream(call(worker, "WorkloadStage", stage, assertion(actor)));
    const events = await successfulStream(call(worker, "WorkloadActivate", frame(receipt), assertion(actor)));
    id = events.find((event) => event.ready)?.ready?.id;
    assert.equal(id, receipt.id, JSON.stringify(events));
    const namespace = await worker.getDurableObjectNamespace("SANDBOX");
    const selectedPort = await namespace.get(namespace.idFromName(id)).fetch("http://fixture.test" + fixturePortPath, {
      method: "PUT",
    });
    assert.equal(selectedPort.status, 204);

    const request = frame({ sandbox_id: id, method: "GET", path: "/version", headers: [], body: "" });
    const output = await successfulStream(call(worker, "WorkloadFetch", request, assertion(actor)));
    assert.equal(output[0]?.Head?.status, 200, JSON.stringify(output));
    const body = Buffer.concat(output.slice(1).map(({ Chunk }) => Buffer.from(Chunk.data, "base64")));
    assert.equal(body.toString(), reply);
    for (const token of [undefined, assertion(actor, { sub: "different-owner" })]) {
      await expectUnauthenticated(await call(worker, "WorkloadFetch", request, token, {
        [privateHeader]: JSON.stringify({ project: actor.project, fingerprint: Array(32).fill(7) }),
      }));
    }
    console.log("The owner gets the private service reply. Anonymous and foreign-subject requests fail.");
  } finally {
    try {
      if (id) {
        const response = await worker.dispatchFetch("http://fixture.test" + service + "Stop", {
          method: "POST",
          headers: { "Content-Type": "application/json", "CF-Access-JWT-Assertion": assertion(actor) },
          body: JSON.stringify({ sandbox_id: id }),
        });
        if (response.status !== 200) assert.fail(await response.text());
        await response.body?.cancel();
      }
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  }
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
  if (serviceImage) await privateService(first, alice);
} finally {
  await Promise.all(workers.map((worker) => worker.dispose()));
}
