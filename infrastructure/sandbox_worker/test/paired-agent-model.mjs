// See fixtures/paired-agent-model/README.md for the local check and provider cleanup.
import assert from "node:assert/strict";
import { realpath } from "node:fs/promises";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";

const require = createRequire(await realpath(process.env.EWE_WRANGLER_BIN));
const { Miniflare, convertV4MiniflareOptions } = require("miniflare");
const scriptPath = fileURLToPath(new URL("./fixtures/paired-agent-model/worker.mjs", import.meta.url));
const keyA = "a1".repeat(32);
const keyB = "b2".repeat(32);
const promptA = { role: "user", content: "paired-owner-a-first" };
const promptB = { role: "user", content: "paired-owner-b-first" };
const followupA = { role: "user", content: "paired-owner-a-second" };
const replyA = "first fixture reply";
const replyB = "second fixture reply";
const answerA = { role: "assistant", content: replyA };

function worker(name, side, key, reply) {
  return new Miniflare(convertV4MiniflareOptions({
    name,
    modules: true,
    scriptPath,
    host: "127.0.0.1",
    port: 0,
    compatibilityDate: "2026-05-12",
    bindings: {
      PAIR_MODEL_SIDE: side,
      PAIR_MODEL_KEY: key,
      PAIR_MODEL_REPLY: reply,
      PAIR_MODEL_REQUEST_MAX_BYTES: "1024",
    },
  }));
}

function request(fixture, key, options = {}) {
  const { method = "POST", pathname = "/v1/chat/completions", ...body } = options;
  return fixture.dispatchFetch(`http://fixture.test${pathname}`, {
    method,
    headers: {
      Authorization: `Bearer ${key}`,
      "Content-Type": "application/json",
    },
    body: method === "POST" ? JSON.stringify({ model: "pair-fixture", stream: true, ...body }) : undefined,
  });
}

async function verifyStream(fixture, key, expected, messages) {
  const response = await request(fixture, key, { messages });
  assert.equal(response.status, 200);
  assert.equal(response.headers.get("Content-Type"), "text/event-stream");
  const payloads = (await response.text()).trimEnd().split("\n\n").map((event) => {
    assert.ok(event.startsWith("data: "));
    return event.slice(6);
  });
  assert.equal(payloads.pop(), "[DONE]");
  const frames = payloads.map((payload) => JSON.parse(payload).choices[0]);
  assert.deepEqual(frames.map((frame) => frame.finish_reason), [null, null, "stop"]);
  assert.equal(frames.map((frame) => frame.delta.content ?? "").join(""), expected);
}

const first = worker("first-model-fixture", "a", keyA, replyA);
const second = worker("second-model-fixture", "b", keyB, replyB);
try {
  await Promise.all([
    verifyStream(first, keyA, replyA, [promptA]),
    verifyStream(second, keyB, replyB, [promptB]),
  ]);
  await verifyStream(first, keyA, replyA, [promptA, answerA, followupA]);
  const response = await request(first, keyA, { stream: false, messages: [promptA] });
  assert.equal(response.status, 200);
  assert.equal((await response.json()).choices[0].message.content, replyA);

  for (const [fixture, key, options, expected] of [
    [first, "invalid-fixture-key", {}, 401],
    [first, keyB, {}, 401],
    [second, keyA, {}, 401],
    [first, keyA, { pathname: "/other" }, 404],
    [first, keyA, { method: "GET" }, 405],
    [second, keyB, { model: "foreign-model" }, 400],
    [first, keyA, { messages: [followupA] }, 409],
    [first, keyA, { messages: [promptA, { role: "assistant", content: replyB }, followupA] }, 409],
    [first, keyA, { messages: [promptB, promptA] }, 409],
    [second, keyB, { messages: [promptA, promptB] }, 409],
    [second, keyB, { messages: [{ role: "system", content: promptA.content }, promptB] }, 409],
    [second, keyB, { messages: [{ content: "x".repeat(2048) }] }, 413],
  ]) {
    const result = await request(fixture, key, options);
    assert.equal(result.status, expected, await result.clone().text());
    await result.body?.cancel();
  }
  console.log("Both local model routes verify isolated prompt history before streaming their fixed replies.");
} finally {
  await Promise.all([first.dispose(), second.dispose()]);
}
