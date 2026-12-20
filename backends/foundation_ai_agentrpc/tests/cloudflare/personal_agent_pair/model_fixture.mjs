import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";

const scriptPath = fileURLToPath(new URL(
  "../../../../../infrastructure/sandbox_worker/test/fixtures/paired-agent-model/worker.mjs",
  import.meta.url,
));

// Give each Worker a distinct model route, secret, reply, and prompt history.
export function modelFixture(start, owner, side, text) {
  const base = `https://${owner}.model.fixture.test`;
  const key = createHash("sha256").update(`${owner}-local-model-fixture`).digest("hex");
  const model = "pair-fixture";
  const prompts = [];
  const worker = start({
    name: `paired-${owner}-model`,
    modules: true,
    scriptPath,
    host: "127.0.0.1",
    port: 0,
    compatibilityDate: "2026-05-12",
    bindings: {
      PAIR_MODEL_KEY: key,
      PAIR_MODEL_REPLY: text,
      PAIR_MODEL_SIDE: side,
      PAIR_MODEL_REQUEST_MAX_BYTES: "16384",
    },
  });
  const catalog = JSON.stringify([{
    name: model,
    provider: "openai",
    model_id: model,
    base_url: base,
    api_key_secret: { kind: "worker_secret", name: "PAIR_MODEL_KEY" },
  }]);

  async function reply(request) {
    assert.ok(request.url === `${base}/v1/chat/completions`, "the Worker must call its own model route");
    assert.ok(request.headers.get("authorization") === `Bearer ${key}`, "the model key must match its route");
    assert.ok(!request.headers.has("cf-access-jwt-assertion"), "the owner assertion must stay at the Worker");
    assert.equal(request.method, "POST");
    const body = await request.clone().json();
    assert.equal(body.model, model);
    assert.equal(body.stream, true);
    prompts.push(body.messages.filter(({ role }) => role === "user").map(({ content }) => content));
    return worker.dispatchFetch(request.url, {
      method: request.method,
      headers: request.headers,
      body: request.body,
      duplex: "half",
    });
  }

  return { worker, catalog, key, prompts, reply };
}
