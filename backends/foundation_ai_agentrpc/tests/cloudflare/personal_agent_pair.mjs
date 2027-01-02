// Guide: ../../../foundation_sandbox/docs/guides/cloudflare/how-to-verify-paired-personal-agent-workers.md
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createHash, generateKeyPairSync, sign } from "node:crypto";
import { realpath } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { modelFixture } from "./personal_agent_pair/model_fixture.mjs";

const require = createRequire(await realpath(process.env.EWE_WRANGLER_BIN));
const { Miniflare, convertV4MiniflareOptions } = require("miniflare");
const modulesRoot = resolve(process.env.EWE_WORKER_MODULE_DIR);
const workspace = fileURLToPath(new URL("../../../../", import.meta.url));
const account = "a".repeat(32);
const plane = "paired-agent-fixture";

const start = (options) => new Miniflare(convertV4MiniflareOptions(options));

function personalIdentity(owner) {
  const digest = createHash("sha256").update("ewe-sandbox-personal-host-v2");
  for (const field of [account, owner, plane]) {
    const bytes = Buffer.from(field);
    const length = Buffer.alloc(8);
    length.writeBigUInt64BE(BigInt(bytes.length));
    digest.update(length).update(bytes);
  }
  const script = "ewe-ph-" + digest.digest("hex").slice(0, 56);
  const project = createHash("sha256").update(account).update(Buffer.of(0)).update(script).digest("hex");
  return { script, project };
}

function accessFixture(label, owner, audience) {
  const team = `paired-${label}`;
  const issuer = `https://${team}.cloudflareaccess.com`;
  const { privateKey, publicKey } = generateKeyPairSync("rsa", { modulusLength: 2048 });
  const key = { ...publicKey.export({ format: "jwk" }), kid: `paired-${label}`, alg: "RS256" };
  const encode = (value) => Buffer.from(JSON.stringify(value)).toString("base64url");
  const assertion = () => {
    const issued = Math.floor(Date.now() / 1000);
    const header = encode({ alg: "RS256", kid: key.kid, typ: "JWT" });
    const claims = encode({ iss: issuer, aud: [audience], sub: label, email: owner, iat: issued, exp: issued + 600, type: "app" });
    const message = `${header}.${claims}`;
    return `${message}.${sign("RSA-SHA256", Buffer.from(message), privateKey).toString("base64url")}`;
  };
  return { team, issuer, key, assertion };
}

function startWorker(services, label, side, text) {
  const owner = `${label}@example.test`;
  const audience = `pair-${label}`;
  const { script, project } = personalIdentity(owner);
  const access = accessFixture(label, owner, audience);
  const model = modelFixture(start, label, side, text);
  services.push(model.worker);
  const worker = start({
    name: audience,
    host: "127.0.0.1",
    port: 0,
    compatibilityDate: "2026-05-12",
    compatibilityFlags: ["enable_request_signal"],
    modulesRoot,
    modules: [
      { type: "ESModule", path: resolve(modulesRoot, "index.js") },
      { type: "CompiledWasm", path: resolve(modulesRoot, "index_bg.wasm") },
    ],
    durableObjects: { AGENT_RUNTIME: { className: "AgentDo", useSQLite: true } },
    bindings: {
      EWE_SANDBOX_ACCESS_MODE: "personal",
      EWE_SANDBOX_ACCESS_TEAM: access.team,
      EWE_SANDBOX_ACCESS_AUDIENCE: audience,
      EWE_SANDBOX_ACCESS_APPLICATION: audience,
      EWE_SANDBOX_ACCOUNT_ID: account,
      EWE_SANDBOX_HOST_NAME: plane,
      EWE_SANDBOX_OWNER_EMAIL: owner,
      SANDBOX_HOST_IDENTITY: project,
      AGENT_RPC_LOCAL_PRINCIPAL: script,
      AGENT_RPC_PUBLIC_URL: `https://${script}.fixture.workers.dev`,
      AGENT_RPC_ARCHIVE_KEK: "42".repeat(32),
      AGENT_RPC_MODELS: model.catalog,
      PAIR_MODEL_KEY: model.key,
    },
    outboundService(request) {
      if (request.url === `${access.issuer}/cdn-cgi/access/certs`) {
        assert.equal(request.headers.has("authorization"), false);
        return Response.json({ keys: [access.key] });
      }
      return model.reply(request);
    },
  });
  services.push(worker);
  return { worker, model, assertion: access.assertion, text };
}

async function run(first, second) {
  const env = Object.fromEntries(Object.entries(process.env).filter(([name]) => (
    !name.startsWith("CLOUDFLARE_") && !name.startsWith("CF_PAIRED_AGENT_")
  )));
  for (const [label, fixture] of [["A", first], ["B", second]]) {
    env[`CF_PAIRED_AGENT_${label}_URL`] = (await fixture.worker.ready).href;
    env[`CF_PAIRED_AGENT_${label}_ASSERTION`] = fixture.assertion();
    env[`CF_PAIRED_AGENT_${label}_EXPECTED_TEXT`] = fixture.text;
  }
  const child = spawn("cargo", [
    "test", "--locked", "--profile", "uat", "-p", "foundation_ai_agentrpc",
    "--no-default-features", "--features", "testing", "--test", "mod",
    "cloudflare::personal_agent_pair::paired_local_agent_owners_complete_turns",
    "--", "--ignored", "--exact",
  ], { cwd: workspace, env, stdio: "inherit" });
  const code = await new Promise((resolve, reject) => {
    child.once("error", reject);
    child.once("exit", resolve);
  });
  assert.equal(code, 0, "the positive-only native client test must pass");
  assert.deepEqual(first.model.prompts, [
    ["paired-owner-a-first"],
    ["paired-owner-a-first", "paired-owner-a-second"],
  ]);
  assert.deepEqual(second.model.prompts, [["paired-owner-b-first"]]);
}

const services = [];
try {
  const first = startWorker(services, "first", "a", "first fixture reply");
  const second = startWorker(services, "second", "b", "second fixture reply");
  await run(first, second);
} finally {
  await Promise.all(services.map((worker) => worker.dispose()));
}
console.log("Both owner lists are empty after teardown. Each model received only its owner's history.");
