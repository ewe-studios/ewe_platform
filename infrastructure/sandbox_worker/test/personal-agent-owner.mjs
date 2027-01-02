// See ../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md#check-personal-agent-owner-authorization-locally.
import assert from "node:assert/strict";
import { createHash, generateKeyPairSync, sign } from "node:crypto";
import { realpath } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const require = createRequire(await realpath(process.env.EWE_WRANGLER_BIN));
const { Miniflare, convertV4MiniflareOptions } = require("miniflare");
const modulesRoot = resolve(process.env.EWE_WORKER_MODULE_DIR);
const account = "a".repeat(32);
const owner = "owner@example.test";
const plane = "agent-authorization-fixture";
const team = "fixture";
const issuer = `https://${team}.cloudflareaccess.com`;
const audience = "personal-agent-owner";
const digest = createHash("sha256").update("ewe-sandbox-personal-host-v2");
for (const field of [account, owner, plane]) {
  const bytes = Buffer.from(field);
  const length = Buffer.alloc(8);
  length.writeBigUInt64BE(BigInt(bytes.length));
  digest.update(length).update(bytes);
}
const workerName = "ewe-ph-" + digest.digest("hex").slice(0, 56);
const project = createHash("sha256").update(account).update(Buffer.of(0)).update(workerName).digest("hex");

const { privateKey, publicKey } = generateKeyPairSync("rsa", { modulusLength: 2048 });
const publicJwk = { ...publicKey.export({ format: "jwk" }), kid: "fixture", alg: "RS256" };
const encode = (value) => Buffer.from(JSON.stringify(value)).toString("base64url");

function assertion(email, subject) {
  const time = Math.floor(Date.now() / 1000);
  const message = [
    encode({ alg: "RS256", kid: publicJwk.kid, typ: "JWT" }),
    encode({ aud: [audience], iss: issuer, iat: time, exp: time + 60, sub: subject, email, type: "app" }),
  ].join(".");
  return message + "." + sign("RSA-SHA256", Buffer.from(message), privateKey).toString("base64url");
}

function worker(name, bindings) {
  return new Miniflare(convertV4MiniflareOptions({
    name,
    compatibilityDate: "2026-05-12",
    compatibilityFlags: ["enable_request_signal"],
    modulesRoot,
    modules: [
      { type: "ESModule", path: resolve(modulesRoot, "index.js") },
      { type: "CompiledWasm", path: resolve(modulesRoot, "index_bg.wasm") },
    ],
    durableObjects: { AGENT_RUNTIME: { className: "AgentDo", useSQLite: true } },
    bindings: { AGENT_RPC_ARCHIVE_KEK: "42".repeat(32), ...bindings },
    outboundService(request) {
      assert.equal(request.url, issuer + "/cdn-cgi/access/certs");
      assert.equal(request.headers.has("authorization"), false);
      return Response.json({ keys: [publicJwk] });
    },
  }));
}

const personal = worker(audience, {
  EWE_SANDBOX_ACCESS_MODE: "personal",
  EWE_SANDBOX_ACCESS_TEAM: team,
  EWE_SANDBOX_ACCESS_AUDIENCE: audience,
  EWE_SANDBOX_ACCESS_APPLICATION: audience,
  EWE_SANDBOX_ACCOUNT_ID: account,
  EWE_SANDBOX_HOST_NAME: plane,
  EWE_SANDBOX_OWNER_EMAIL: owner,
  SANDBOX_HOST_IDENTITY: project,
  AGENT_RPC_LOCAL_PRINCIPAL: workerName,
  AGENT_RPC_PUBLIC_URL: `https://${workerName}.fixture.workers.dev`,
});
const token = worker("token-agent-owner", {
  SANDBOX_TOKEN: "local-fixture-only",
  AGENT_RPC_LOCAL_PRINCIPAL: "token-fixture",
  AGENT_RPC_PUBLIC_URL: "https://token-fixture.example.test",
});

function capabilities(service, credentials) {
  return service.dispatchFetch("http://fixture.test/ewe.agent_rpc.v1.AgentService/GetCapabilities", {
    method: "POST",
    headers: { "Content-Type": "application/json", "Connect-Protocol-Version": "1", ...credentials },
    body: "{}",
  });
}

try {
  const accepted = await capabilities(personal, { "CF-Access-JWT-Assertion": assertion(owner, "owner") });
  assert.equal(accepted.status, 200, await accepted.clone().text());
  await accepted.body?.cancel();

  const collaborator = assertion("grantee@example.test", "grantee");
  const denied = await capabilities(personal, { "CF-Access-JWT-Assertion": collaborator });
  assert.equal(denied.status, 401, await denied.clone().text());
  await denied.body?.cancel();

  const authorized = await capabilities(token, { Authorization: "Bearer local-fixture-only" });
  assert.equal(authorized.status, 200, await authorized.clone().text());
  await authorized.body?.cancel();

  const badToken = await capabilities(token, { Authorization: "Bearer wrong" });
  assert.equal(badToken.status, 401, await badToken.clone().text());
  await badToken.body?.cancel();
  console.log("Personal agent dispatch requires the verified owner. Token-mode agent dispatch retains its authentication.");
} finally {
  await Promise.all([personal.dispose(), token.dispose()]);
}
