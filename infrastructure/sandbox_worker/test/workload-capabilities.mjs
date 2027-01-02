// Guide: ../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-worker-to-project.md#check-named-workload-capabilities-locally
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { realpath } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const require = createRequire(await realpath(process.env.EWE_WRANGLER_BIN));
const { Miniflare, convertV4MiniflareOptions } = require("miniflare");
const modulesRoot = resolve(process.env.EWE_WORKER_MODULE_DIR);
const account = "a".repeat(32);
const owner = "owner@example.test";
const runtime = { base: { Oci: "registry.example.test/python:3.12" }, entries: ["python3"] };
const workers = ["rust", "javascript", "javascript_with_wasm"];

function identity(plane) {
  const digest = createHash("sha256").update("ewe-sandbox-personal-host-v2");
  for (const field of [account, owner, plane]) {
    const bytes = Buffer.from(field);
    const length = Buffer.alloc(8);
    length.writeBigUInt64BE(BigInt(bytes.length));
    digest.update(length).update(bytes);
  }
  const name = "ewe-ph-" + digest.digest("hex").slice(0, 56);
  const project = createHash("sha256").update(account).update(Buffer.of(0)).update(name).digest("hex");
  return { name, project };
}

function fixture(plane, program, validOrigin = true) {
  const { name, project } = identity(plane);
  const token = `${plane}-local-fixture`;
  const bindings = {
    EWE_SANDBOX_ACCOUNT_ID: account,
    EWE_SANDBOX_HOST_NAME: plane,
    EWE_SANDBOX_OWNER_EMAIL: owner,
    SANDBOX_HOST_IDENTITY: project,
    SANDBOX_TOKEN: token,
    AGENT_RPC_PUBLIC_URL: `https://${validOrigin ? name : "wrong-worker"}.fixture.workers.dev`,
  };
  if (program) bindings.SANDBOX_PROGRAM_RUNTIME = JSON.stringify(program);
  const worker = new Miniflare(convertV4MiniflareOptions({
    name: plane,
    compatibilityDate: "2026-05-12",
    modulesRoot,
    modules: [
      { type: "ESModule", path: resolve(modulesRoot, "index.js") },
      { type: "CompiledWasm", path: resolve(modulesRoot, "index_bg.wasm") },
    ],
    durableObjects: {
      SANDBOX: { className: "SandboxDo", useSQLite: true },
      SANDBOX_INDEX: { className: "SandboxIndexDo", useSQLite: true },
    },
    bindings,
    outboundService() {
      assert.fail("capability discovery must not call a provider");
    },
  }));
  return { worker, token, project };
}

function probe(target, authorized = true) {
  const headers = { "Content-Type": "application/json", "Connect-Protocol-Version": "1" };
  if (authorized) headers.Authorization = `Bearer ${target.token}`;
  return target.worker.dispatchFetch("http://fixture.test/ewe.sandbox.control.v1.SandboxService/Probe", {
    method: "POST",
    headers,
    body: "{}",
  });
}

async function verify(target, expected) {
  const response = await probe(target);
  assert.equal(response.status, 200, await response.clone().text());
  const body = await response.json();
  assert.equal(body.host_identity, target.project);
  assert.deepEqual(body.workload_capabilities, expected);
}

const fixtures = [];
try {
  const workerOnly = fixture("worker-only", null);
  fixtures.push(workerOnly);
  const mixed = fixture("worker-and-program", runtime);
  fixtures.push(mixed);
  const programOnly = fixture("program-only", runtime, false);
  fixtures.push(programOnly);

  const unauthorized = await probe(workerOnly, false);
  assert.equal(unauthorized.status, 401);
  await unauthorized.body?.cancel();
  await verify(workerOnly, { workers });
  await verify(mixed, { program: { arch: "x86_64", runtime }, workers });
  await verify(programOnly, { program: { arch: "x86_64", runtime } });
} finally {
  await Promise.all(fixtures.map(({ worker }) => worker.dispose()));
}
console.log("Authenticated probes report only the named formats configured for each project.");
