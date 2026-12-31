/**
 * Integration tests for the Cloudflare Access + `ewe_sandbox` Worker example.
 *
 * Executes the real `index.js` and `providers.bundle.mjs` inside Cloudflare
 * `workerd` via `miniflare` against a local test upstream stub server.
 */

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import http from "node:http";
import { createRequire } from "node:module";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const exampleRoot = resolve(here, "..");
const jsPkgRoot = resolve(exampleRoot, "../../js");
const repoRoot = resolve(exampleRoot, "../../../..");
const require = createRequire(import.meta.url);

const miniflareEntry = require.resolve("miniflare", {
  paths: [jsPkgRoot, repoRoot],
});
const { Miniflare, convertV4MiniflareOptions } = await import(
  pathToFileURL(miniflareEntry).href
);

const workerSource = readFileSync(resolve(exampleRoot, "index.js"), "utf8");
const bundleSource = readFileSync(resolve(exampleRoot, "providers.bundle.mjs"), "utf8");

function readBody(req) {
  return new Promise((resolveBody, rejectBody) => {
    const chunks = [];
    req.on("data", (chunk) => chunks.push(chunk));
    req.on("end", () => resolveBody(Buffer.concat(chunks).toString("utf8")));
    req.on("error", rejectBody);
  });
}

function parseSseFrames(rawText) {
  const frames = [];
  const blocks = rawText.split("\n\n").filter((block) => block.trim().length > 0);
  for (const block of blocks) {
    let eventName = "message";
    const dataLines = [];
    for (const line of block.split("\n")) {
      if (line.startsWith("event:")) {
        eventName = line.slice("event:".length).trim();
      } else if (line.startsWith("data:")) {
        dataLines.push(line.slice("data:".length).trim());
      }
    }
    if (dataLines.length > 0) {
      frames.push({
        event: eventName,
        data: JSON.parse(dataLines.join("\n")),
      });
    }
  }
  return frames;
}

function startUpstreamStub() {
  const recordedRequests = [];

  return new Promise((resolveServer) => {
    const server = http.createServer(async (req, res) => {
      const url = new URL(req.url ?? "/", "http://127.0.0.1");
      const bodyText = await readBody(req);
      let body = {};
      try {
        body = bodyText ? JSON.parse(bodyText) : {};
      } catch {
        body = {};
      }

      recordedRequests.push({
        method: req.method,
        pathname: url.pathname,
        model: body.model ?? body.agent ?? null,
        environment: body.environment ?? null,
      });

      // OpenAI Chat Completions SSE endpoint (gpt-6.3-astra)
      if (url.pathname === "/v1/chat/completions") {
        const auth = String(req.headers.authorization ?? "");
        if (auth.includes("sk-openai-bad-leak-9999")) {
          res.writeHead(401, { "content-type": "application/json" });
          res.end(
            JSON.stringify({
              error: {
                message: "Rejected key sk-openai-bad-leak-9999 with Bearer sk-openai-bad-leak-9999",
                type: "authentication_error",
              },
            }),
          );
          return;
        }

        res.writeHead(200, {
          "content-type": "text/event-stream",
          "cache-control": "no-cache",
          connection: "close",
        });
        const chunks = [
          {
            id: "chatcmpl_cf_01",
            object: "chat.completion.chunk",
            created: 1760000000,
            model: body.model ?? "gpt-6.3-astra",
            choices: [
              {
                index: 0,
                delta: { role: "assistant", content: "Astra " },
                finish_reason: null,
              },
            ],
          },
          {
            id: "chatcmpl_cf_01",
            object: "chat.completion.chunk",
            created: 1760000000,
            model: body.model ?? "gpt-6.3-astra",
            choices: [
              {
                index: 0,
                delta: { content: "streams!" },
                finish_reason: "stop",
              },
            ],
          },
          {
            id: "chatcmpl_cf_01",
            object: "chat.completion.chunk",
            created: 1760000000,
            model: body.model ?? "gpt-6.3-astra",
            choices: [],
            usage: { prompt_tokens: 14, completion_tokens: 8, total_tokens: 22 },
          },
        ];
        for (const chunk of chunks) {
          res.write(`data: ${JSON.stringify(chunk)}\n\n`);
        }
        res.write("data: [DONE]\n\n");
        res.end();
        return;
      }

      // Google Gemini streamGenerateContent SSE endpoint (gemini-4-neon)
      if (url.pathname.includes(":streamGenerateContent")) {
        res.writeHead(200, {
          "content-type": "text/event-stream",
          "cache-control": "no-cache",
          connection: "close",
        });
        const frames = [
          {
            candidates: [
              {
                content: { role: "model", parts: [{ text: "Neon " }] },
              },
            ],
          },
          {
            candidates: [
              {
                content: { role: "model", parts: [{ text: "streams!" }] },
                finishReason: "STOP",
              },
            ],
            usageMetadata: {
              promptTokenCount: 16,
              candidatesTokenCount: 9,
              totalTokenCount: 25,
            },
          },
        ];
        for (const frame of frames) {
          res.write(`data: ${JSON.stringify(frame)}\n\n`);
        }
        res.end();
        return;
      }

      // Google Gemini Interactions API SSE endpoint (antigravity-preview-09-2026)
      if (url.pathname.endsWith("/interactions")) {
        if (!body.environment) {
          res.writeHead(400, { "content-type": "application/json" });
          res.end(
            JSON.stringify({
              error: {
                code: 400,
                message: "Missing required field 'environment'",
                status: "INVALID_ARGUMENT",
              },
            }),
          );
          return;
        }
        res.writeHead(200, {
          "content-type": "text/event-stream",
          "cache-control": "no-cache",
          connection: "close",
        });
        const events = [
          {
            event_type: "interaction.created",
            interaction: {
              id: "inter_cf_01",
              agent: body.agent ?? "antigravity-preview-09-2026",
              status: "in_progress",
            },
          },
          {
            event_type: "step.start",
            index: 0,
            step: { type: "model_output", content: [] },
          },
          {
            event_type: "step.delta",
            index: 0,
            delta: { type: "text", text: "Antigravity " },
          },
          {
            event_type: "step.delta",
            index: 0,
            delta: { type: "text", text: "agent ready!" },
          },
          {
            event_type: "step.stop",
            index: 0,
          },
          {
            event_type: "interaction.completed",
            interaction: {
              id: "inter_cf_01",
              agent: body.agent ?? "antigravity-preview-09-2026",
              status: "completed",
              usage: {
                total_input_tokens: 19,
                total_output_tokens: 11,
                total_tokens: 30,
              },
            },
          },
        ];
        for (const ev of events) {
          res.write(`data: ${JSON.stringify(ev)}\n\n`);
        }
        res.write("data: [DONE]\n\n");
        res.end();
        return;
      }

      res.writeHead(404, { "content-type": "application/json" });
      res.end(JSON.stringify({ error: `unexpected path ${url.pathname}` }));
    });

    server.listen(0, "127.0.0.1", () => {
      const addr = server.address();
      resolveServer({ server, port: addr.port, recordedRequests });
    });
  });
}

function createWorkerInstance(bindings) {
  return new Miniflare(
    convertV4MiniflareOptions({
      compatibilityDate: "2025-04-01",
      compatibilityFlags: ["enable_request_signal"],
      bindings,
      modules: [
        { type: "ESModule", path: "index.js", contents: workerSource },
        { type: "ESModule", path: "providers.bundle.mjs", contents: bundleSource },
      ],
    }),
  );
}

const { server, port, recordedRequests } = await startUpstreamStub();
const loopbackOrigin = `http://127.0.0.1:${port}`;

const mf = createWorkerInstance({
  ALLOWED_EMAILS: "trinoxf@gmail.com,alex.ewetumo@gmail.com",
  OPENAI_API_KEY: "sk-openai-workerd-secret-1234",
  GEMINI_API_KEY: "gem-workerd-secret-5678",
  TEST_LOOPBACK_ORIGIN: loopbackOrigin,
});

const mfMissingSecrets = createWorkerInstance({
  ALLOWED_EMAILS: "trinoxf@gmail.com,alex.ewetumo@gmail.com",
  TEST_LOOPBACK_ORIGIN: loopbackOrigin,
});

const mfRedaction = createWorkerInstance({
  ALLOWED_EMAILS: "trinoxf@gmail.com,alex.ewetumo@gmail.com",
  OPENAI_API_KEY: "sk-openai-bad-leak-9999",
  GEMINI_API_KEY: "gem-workerd-secret-5678",
  TEST_LOOPBACK_ORIGIN: loopbackOrigin,
});

try {
  // 1. Missing Cf-Access-Authenticated-User-Email header returns 403 on /health and /v1/stream.
  {
    const healthResp = await mf.dispatchFetch("https://worker.test/health");
    assert.equal(healthResp.status, 403);
    const healthJson = await healthResp.json();
    assert.equal(healthJson.error, "forbidden");

    const streamResp = await mf.dispatchFetch("https://worker.test/v1/stream", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ provider: "openai", prompt: "hello" }),
    });
    assert.equal(streamResp.status, 403);
  }

  // 2. Unauthorized email returns 403 on /health and /v1/stream.
  {
    const resp = await mf.dispatchFetch("https://worker.test/health", {
      headers: { "Cf-Access-Authenticated-User-Email": "intruder@example.com" },
    });
    assert.equal(resp.status, 403);
    const body = await resp.json();
    assert.equal(body.error, "forbidden");

    const streamResp = await mf.dispatchFetch("https://worker.test/v1/stream", {
      method: "POST",
      headers: {
        "content-type": "application/json",
        "Cf-Access-Authenticated-User-Email": "intruder@example.com",
      },
      body: JSON.stringify({ provider: "gemini", prompt: "hello" }),
    });
    assert.equal(streamResp.status, 403);
  }

  // 3. Both allowlisted emails succeed on GET /health (including case normalization).
  for (const email of ["trinoxf@gmail.com", "Alex.Ewetumo@GMAIL.com"]) {
    const resp = await mf.dispatchFetch("https://worker.test/health", {
      headers: { "Cf-Access-Authenticated-User-Email": email },
    });
    assert.equal(resp.status, 200);
    const data = await resp.json();
    assert.equal(data.ok, true);
    assert.equal(data.authenticatedEmail, email.trim().toLowerCase());
    assert.equal(data.zeroCliTokenExtraction, true);
    assert.deepEqual(data.providers, {
      openai: { configured: true, defaultModel: "gpt-6.3-astra" },
      gemini: {
        configured: true,
        defaultModel: "gemini-4-neon",
        antigravityAgent: "antigravity-preview-09-2026",
      },
    });
  }

  // 4. POST /v1/stream with provider "openai" streams gpt-6.3-astra via openai SDK.
  {
    const resp = await mf.dispatchFetch("https://worker.test/v1/stream", {
      method: "POST",
      headers: {
        "content-type": "application/json",
        "Cf-Access-Authenticated-User-Email": "trinoxf@gmail.com",
      },
      body: JSON.stringify({
        provider: "openai",
        prompt: "Summarize edge isolation",
        system: "Be brief.",
        maxTokens: 128,
      }),
    });
    assert.equal(resp.status, 200);
    assert.match(resp.headers.get("content-type") ?? "", /^text\/event-stream/);
    const frames = parseSseFrames(await resp.text());
    const text = frames
      .filter((f) => f.event === "text_chunk")
      .map((f) => f.data.text)
      .join("");
    assert.equal(text, "Astra streams!");
    assert.equal(frames.find((f) => f.event === "usage_update")?.data.total_tokens, 22);
    assert.equal(frames.find((f) => f.event === "completion")?.data.model, "gpt-6.3-astra");
    assert.equal(frames.find((f) => f.event === "error"), undefined);
  }

  // 5. POST /v1/stream with provider "gemini" streams gemini-4-neon via @google/genai.
  {
    const resp = await mf.dispatchFetch("https://worker.test/v1/stream", {
      method: "POST",
      headers: {
        "content-type": "application/json",
        "Cf-Access-Authenticated-User-Email": "alex.ewetumo@gmail.com",
      },
      body: JSON.stringify({
        provider: "gemini",
        prompt: "Summarize Gemini streaming",
      }),
    });
    assert.equal(resp.status, 200);
    const frames = parseSseFrames(await resp.text());
    const text = frames
      .filter((f) => f.event === "text_chunk")
      .map((f) => f.data.text)
      .join("");
    assert.equal(text, "Neon streams!");
    assert.equal(frames.find((f) => f.event === "usage_update")?.data.total_tokens, 25);
    assert.equal(frames.find((f) => f.event === "completion")?.data.model, "gemini-4-neon");
    assert.equal(frames.find((f) => f.event === "error"), undefined);
  }

  // 6. POST /v1/stream with provider "antigravity" streams antigravity-preview-09-2026.
  {
    const resp = await mf.dispatchFetch("https://worker.test/v1/stream", {
      method: "POST",
      headers: {
        "content-type": "application/json",
        "Cf-Access-Authenticated-User-Email": "trinoxf@gmail.com",
      },
      body: JSON.stringify({
        provider: "antigravity",
        prompt: "Run agent check",
      }),
    });
    assert.equal(resp.status, 200);
    const frames = parseSseFrames(await resp.text());
    const text = frames
      .filter((f) => f.event === "text_chunk")
      .map((f) => f.data.text)
      .join("");
    assert.equal(text, "Antigravity agent ready!");
    assert.equal(frames.find((f) => f.event === "usage_update")?.data.total_tokens, 30);
    assert.equal(
      frames.find((f) => f.event === "completion")?.data.model,
      "antigravity-preview-09-2026",
    );
    assert.equal(frames.find((f) => f.event === "error"), undefined);
  }

  // 6b. POST /v1/stream with provider "antigravity" forwards optional body.environment.
  {
    const resp = await mf.dispatchFetch("https://worker.test/v1/stream", {
      method: "POST",
      headers: {
        "content-type": "application/json",
        "Cf-Access-Authenticated-User-Email": "trinoxf@gmail.com",
      },
      body: JSON.stringify({
        provider: "antigravity",
        prompt: "Run agent check with custom environment",
        environment: { type: "remote", mode: "on_demand" },
      }),
    });
    assert.equal(resp.status, 200);
    const frames = parseSseFrames(await resp.text());
    assert.equal(frames.find((f) => f.event === "error"), undefined);
  }

  // 7. POST /v1/stream with provider "both" streams both gpt-6.3-astra and gemini-4-neon.
  {
    const resp = await mf.dispatchFetch("https://worker.test/v1/stream", {
      method: "POST",
      headers: {
        "content-type": "application/json",
        "Cf-Access-Authenticated-User-Email": "alex.ewetumo@gmail.com",
      },
      body: JSON.stringify({
        provider: "both",
        prompt: "Compare both models",
      }),
    });
    assert.equal(resp.status, 200);
    const frames = parseSseFrames(await resp.text());
    const openaiText = frames
      .filter((f) => f.event === "text_chunk" && f.data.provider === "openai")
      .map((f) => f.data.text)
      .join("");
    const geminiText = frames
      .filter((f) => f.event === "text_chunk" && f.data.provider === "gemini")
      .map((f) => f.data.text)
      .join("");
    assert.equal(openaiText, "Astra streams!");
    assert.equal(geminiText, "Neon streams!");
    const completedProviders = new Set(
      frames.filter((f) => f.event === "completion").map((f) => f.data.provider),
    );
    assert.deepEqual(completedProviders, new Set(["openai", "gemini"]));
  }

  // 8. Missing API key secrets return 503 naming the missing secret without leaking secrets.
  {
    const openaiMissing = await mfMissingSecrets.dispatchFetch("https://worker.test/v1/stream", {
      method: "POST",
      headers: {
        "content-type": "application/json",
        "Cf-Access-Authenticated-User-Email": "trinoxf@gmail.com",
      },
      body: JSON.stringify({ provider: "openai", prompt: "hello" }),
    });
    assert.equal(openaiMissing.status, 503);
    const openaiMissingJson = await openaiMissing.json();
    assert.equal(openaiMissingJson.error, "missing_secret");
    assert.deepEqual(openaiMissingJson.missingSecrets, ["OPENAI_API_KEY"]);

    const bothMissing = await mfMissingSecrets.dispatchFetch("https://worker.test/v1/stream", {
      method: "POST",
      headers: {
        "content-type": "application/json",
        "Cf-Access-Authenticated-User-Email": "alex.ewetumo@gmail.com",
      },
      body: JSON.stringify({ provider: "both", prompt: "hello" }),
    });
    assert.equal(bothMissing.status, 503);
    const bothMissingJson = await bothMissing.json();
    assert.deepEqual(bothMissingJson.missingSecrets, ["OPENAI_API_KEY", "GEMINI_API_KEY"]);
  }

  // 9. Upstream error messages redact configured API keys before emitting SSE error events.
  {
    const resp = await mfRedaction.dispatchFetch("https://worker.test/v1/stream", {
      method: "POST",
      headers: {
        "content-type": "application/json",
        "Cf-Access-Authenticated-User-Email": "trinoxf@gmail.com",
      },
      body: JSON.stringify({ provider: "openai", prompt: "trigger 401" }),
    });
    assert.equal(resp.status, 200);
    const rawSse = await resp.text();
    assert.ok(
      !rawSse.includes("sk-openai-bad-leak-9999"),
      `SSE output leaked secret: ${rawSse}`,
    );
    const frames = parseSseFrames(rawSse);
    const errFrame = frames.find((f) => f.event === "error");
    assert.ok(errFrame, "expected SSE error frame on 401");
    assert.equal(errFrame.data.category, "authentication");
    assert.ok(errFrame.data.message.includes("<redacted>"));
  }

  // Verify real upstream model names reached the stub server.
  const observedModels = new Set(recordedRequests.map((r) => r.model).filter(Boolean));
  assert.ok(observedModels.has("gpt-6.3-astra"));
  assert.ok(observedModels.has("antigravity-preview-09-2026"));
  assert.ok(
    recordedRequests.some((r) => r.pathname.includes("gemini-4-neon:streamGenerateContent")),
  );
  const interactionRequests = recordedRequests.filter(
    (r) => r.method === "POST" && r.pathname === "/v1beta/interactions",
  );
  assert.equal(interactionRequests.length, 2);
  assert.deepEqual(interactionRequests[0].environment, { type: "remote" });
  assert.deepEqual(interactionRequests[1].environment, {
    type: "remote",
    mode: "on_demand",
  });

  console.log(
    "PASS: All 9 Cloudflare Worker workerd tests succeeded (Access guard, /health, OpenAI gpt-6.3-astra, Gemini gemini-4-neon, Antigravity antigravity-preview-09-2026, dual stream, missing secret 503, secret redaction).",
  );
} finally {
  await mf.dispose();
  await mfMissingSecrets.dispose();
  await mfRedaction.dispose();
  server.close();
}
