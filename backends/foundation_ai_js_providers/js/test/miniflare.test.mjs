/**
 * Real Cloudflare Workers (`workerd` via `miniflare`) integration tests for
 * `@anthropic-ai/sdk`, `openai`, and `@google/genai` inside `dist/providers.bundle.mjs`.
 */

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import http from "node:http";
import { createRequire } from "node:module";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const pkgRoot = resolve(here, "..");
const repoRoot = resolve(pkgRoot, "../../..");
const require = createRequire(import.meta.url);

const miniflareEntry = require.resolve("miniflare", {
  paths: [pkgRoot, repoRoot],
});
const { Miniflare, convertV4MiniflareOptions } = await import(pathToFileURL(miniflareEntry).href);

const bundleCode = readFileSync(resolve(pkgRoot, "dist/providers.bundle.mjs"), "utf8");

function readBody(req) {
  return new Promise((resolveBody, rejectBody) => {
    const chunks = [];
    req.on("data", (c) => chunks.push(c));
    req.on("end", () => resolveBody(Buffer.concat(chunks).toString("utf8")));
    req.on("error", rejectBody);
  });
}

function startMockVendorServer() {
  const recordedInteractionBodies = [];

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

      // Anthropic Messages SSE endpoint
      if (url.pathname === "/v1/messages") {
        const apiKey = String(req.headers["x-api-key"] ?? req.headers.authorization ?? "");
        if (apiKey.includes("sk-ant-invalid-secret-key")) {
          res.writeHead(401, { "content-type": "application/json" });
          res.end(
            JSON.stringify({
              type: "error",
              error: { type: "authentication_error", message: "invalid x-api-key" },
            }),
          );
          return;
        }
        if (apiKey.includes("sk-ant-ratelimit-secret-key")) {
          res.writeHead(429, {
            "content-type": "application/json",
            "retry-after": "7",
          });
          res.end(
            JSON.stringify({
              type: "error",
              error: { type: "rate_limit_error", message: "rate limit exceeded" },
            }),
          );
          return;
        }

        res.writeHead(200, {
          "content-type": "text/event-stream",
          "cache-control": "no-cache",
          connection: "close",
        });
        const sse = [
          `event: message_start\ndata: ${JSON.stringify({
            type: "message_start",
            message: {
              id: "msg_mf_01",
              type: "message",
              role: "assistant",
              model: body.model ?? "claude-sonnet-4-6",
              content: [],
              stop_reason: null,
              stop_sequence: null,
              usage: { input_tokens: 18, output_tokens: 1 },
            },
          })}\n\n`,
          `event: content_block_start\ndata: ${JSON.stringify({
            type: "content_block_start",
            index: 0,
            content_block: { type: "text", text: "" },
          })}\n\n`,
          `event: content_block_delta\ndata: ${JSON.stringify({
            type: "content_block_delta",
            index: 0,
            delta: { type: "text_delta", text: "Hello " },
          })}\n\n`,
          `event: content_block_delta\ndata: ${JSON.stringify({
            type: "content_block_delta",
            index: 0,
            delta: { type: "text_delta", text: "Anthropic!" },
          })}\n\n`,
          `event: content_block_stop\ndata: ${JSON.stringify({
            type: "content_block_stop",
            index: 0,
          })}\n\n`,
          `event: content_block_start\ndata: ${JSON.stringify({
            type: "content_block_start",
            index: 1,
            content_block: { type: "tool_use", id: "toolu_01", name: "lookup_weather", input: {} },
          })}\n\n`,
          `event: content_block_delta\ndata: ${JSON.stringify({
            type: "content_block_delta",
            index: 1,
            delta: { type: "input_json_delta", partial_json: "{\"city\":" },
          })}\n\n`,
          `event: content_block_delta\ndata: ${JSON.stringify({
            type: "content_block_delta",
            index: 1,
            delta: { type: "input_json_delta", partial_json: "\"Lagos\"}" },
          })}\n\n`,
          `event: content_block_stop\ndata: ${JSON.stringify({
            type: "content_block_stop",
            index: 1,
          })}\n\n`,
          `event: message_delta\ndata: ${JSON.stringify({
            type: "message_delta",
            delta: { stop_reason: "tool_use", stop_sequence: null },
            usage: { output_tokens: 14 },
          })}\n\n`,
          `event: message_stop\ndata: ${JSON.stringify({ type: "message_stop" })}\n\n`,
        ];
        for (const frame of sse) {
          res.write(frame);
        }
        res.end();
        return;
      }

      // OpenAI Chat Completions SSE endpoint
      if (url.pathname === "/v1/chat/completions") {
        const authHeader = String(req.headers.authorization ?? "");
        if (authHeader.includes("sk-openai-invalid-secret")) {
          res.writeHead(401, { "content-type": "application/json" });
          res.end(
            JSON.stringify({
              error: { message: "Incorrect API key provided", type: "invalid_request_error" },
            }),
          );
          return;
        }
        if (authHeader.includes("sk-openai-ratelimit-secret")) {
          res.writeHead(429, {
            "content-type": "application/json",
            "retry-after": "5",
          });
          res.end(
            JSON.stringify({
              error: { message: "Rate limit reached for requests", type: "rate_limit_error" },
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
            id: "chatcmpl_mf_01",
            object: "chat.completion.chunk",
            created: 1700000000,
            model: body.model ?? "gpt-4.1",
            choices: [{ index: 0, delta: { role: "assistant", content: "Hello " }, finish_reason: null }],
          },
          {
            id: "chatcmpl_mf_01",
            object: "chat.completion.chunk",
            created: 1700000000,
            model: body.model ?? "gpt-4.1",
            choices: [{ index: 0, delta: { content: "OpenAI!" }, finish_reason: null }],
          },
          {
            id: "chatcmpl_mf_01",
            object: "chat.completion.chunk",
            created: 1700000000,
            model: body.model ?? "gpt-4.1",
            choices: [
              {
                index: 0,
                delta: {
                  tool_calls: [
                    {
                      index: 0,
                      id: "call_oa_01",
                      type: "function",
                      function: { name: "lookup_weather", arguments: "{\"city\":" },
                    },
                  ],
                },
                finish_reason: null,
              },
            ],
          },
          {
            id: "chatcmpl_mf_01",
            object: "chat.completion.chunk",
            created: 1700000000,
            model: body.model ?? "gpt-4.1",
            choices: [
              {
                index: 0,
                delta: {
                  tool_calls: [
                    {
                      index: 0,
                      function: { arguments: "\"Nairobi\"}" },
                    },
                  ],
                },
                finish_reason: "tool_calls",
              },
            ],
          },
          {
            id: "chatcmpl_mf_01",
            object: "chat.completion.chunk",
            created: 1700000000,
            model: body.model ?? "gpt-4.1",
            choices: [],
            usage: { prompt_tokens: 21, completion_tokens: 11, total_tokens: 32 },
          },
        ];
        for (const chunk of chunks) {
          res.write(`data: ${JSON.stringify(chunk)}\n\n`);
        }
        res.write("data: [DONE]\n\n");
        res.end();
        return;
      }

      // Google Gemini streamGenerateContent SSE endpoint
      if (url.pathname.includes(":streamGenerateContent")) {
        const apiKey = String(req.headers["x-goog-api-key"] ?? url.searchParams.get("key") ?? "");
        if (apiKey === "gem-invalid-secret-key") {
          res.writeHead(401, { "content-type": "application/json" });
          res.end(
            JSON.stringify({
              error: { code: 401, message: "API key not valid", status: "UNAUTHENTICATED" },
            }),
          );
          return;
        }
        if (apiKey === "gem-ratelimit-secret-key") {
          res.writeHead(429, {
            "content-type": "application/json",
            "retry-after": "9",
          });
          res.end(
            JSON.stringify({
              error: { code: 429, message: "Quota exceeded", status: "RESOURCE_EXHAUSTED" },
            }),
          );
          return;
        }

        res.writeHead(200, {
          "content-type": "text/event-stream",
          "cache-control": "no-cache",
          connection: "close",
        });
        const frames = [
          {
            candidates: [
              {
                content: { role: "model", parts: [{ text: "Hello " }] },
              },
            ],
          },
          {
            candidates: [
              {
                content: {
                  role: "model",
                  parts: [
                    { text: "Gemini!" },
                    {
                      functionCall: {
                        id: "gem_call_01",
                        name: "lookup_weather",
                        args: { city: "Accra" },
                      },
                    },
                  ],
                },
                finishReason: "STOP",
              },
            ],
            usageMetadata: {
              promptTokenCount: 15,
              candidatesTokenCount: 12,
              totalTokenCount: 27,
            },
          },
        ];
        for (const frame of frames) {
          res.write(`data: ${JSON.stringify(frame)}\n\n`);
        }
        res.end();
        return;
      }

      // Google Gemini Interactions API SSE endpoint (Antigravity agent)
      if (url.pathname.endsWith("/interactions")) {
        const apiKey = String(req.headers["x-goog-api-key"] ?? url.searchParams.get("key") ?? "");
        if (apiKey === "gem-invalid-secret-key") {
          res.writeHead(401, { "content-type": "application/json" });
          res.end(
            JSON.stringify({
              error: { code: 401, message: "API key not valid", status: "UNAUTHENTICATED" },
            }),
          );
          return;
        }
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
        recordedInteractionBodies.push({ pathname: url.pathname, body });
        res.writeHead(200, {
          "content-type": "text/event-stream",
          "cache-control": "no-cache",
          connection: "close",
        });
        const events = [
          {
            event_type: "interaction.created",
            interaction: {
              id: "inter_mf_01",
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
            delta: { type: "text", text: "Hello " },
          },
          {
            event_type: "step.delta",
            index: 0,
            delta: { type: "text", text: "Antigravity!" },
          },
          {
            event_type: "step.stop",
            index: 0,
          },
          {
            event_type: "step.start",
            index: 1,
            step: {
              type: "function_call",
              id: "ag_call_01",
              name: "lookup_weather",
              arguments: {},
            },
          },
          {
            event_type: "step.delta",
            index: 1,
            delta: { type: "arguments_delta", arguments: "{\"city\":\"Kigali\"}" },
          },
          {
            event_type: "step.stop",
            index: 1,
          },
          {
            event_type: "interaction.completed",
            interaction: {
              id: "inter_mf_01",
              agent: body.agent ?? "antigravity-preview-09-2026",
              status: "completed",
              usage: {
                total_input_tokens: 20,
                total_output_tokens: 13,
                total_tokens: 33,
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
      res.end(JSON.stringify({ error: `unhandled mock path ${url.pathname}` }));
    });

    server.listen(0, "127.0.0.1", () => {
      const addr = server.address();
      resolveServer({ server, port: addr.port, recordedInteractionBodies });
    });
  });
}

const workerEntrypoint = `
import { runProviderRequest } from "./providers.bundle.mjs";

export default {
  async fetch(request) {
    const body = await request.json();
    const allowedOrigin = body.allowedOrigin;
    const events = [];
    let failure = null;
    const controller = new AbortController();

    const guardedFetch = async (input, init) => {
      const targetUrl = typeof input === "string"
        ? input
        : (input && typeof input.url === "string" ? input.url : String(input));
      const parsed = new URL(targetUrl);
      if (parsed.origin !== allowedOrigin) {
        const err = new Error("host '" + parsed.host + "' is not declared in provider allowlist");
        err.name = "PermissionDenied";
        throw err;
      }
      return fetch(input, init);
    };

    const host = {
      providerId: body.request.provider,
      token: "worker-tok-01",
      payload: body.request,
      auth: body.auth,
      signal: controller.signal,
      async emit(event) {
        events.push(event);
      },
      fetch: guardedFetch,
      log() {},
      fail(category, message, retryAfterMs) {
        failure = { category, message, retryAfterMs: retryAfterMs ?? null };
      },
    };

    await runProviderRequest(host, body.request);
    return Response.json({ events, failure });
  },
};
`;

const { server, port, recordedInteractionBodies } = await startMockVendorServer();
const baseUrl = `http://127.0.0.1:${port}`;

const mf = new Miniflare(
  convertV4MiniflareOptions({
    compatibilityDate: "2025-04-01",
    modules: [
      { type: "ESModule", path: "worker.mjs", contents: workerEntrypoint },
      { type: "ESModule", path: "providers.bundle.mjs", contents: bundleCode },
    ],
  }),
);

async function invokeWorker(payload) {
  const resp = await mf.dispatchFetch("https://worker.test/run", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify(payload),
  });
  assert.equal(resp.status, 200, `worker HTTP status must be 200, got ${resp.status}`);
  return resp.json();
}

try {
  // 1. Anthropic happy path (streaming text + tool_call + usage + completion)
  {
    const out = await invokeWorker({
      allowedOrigin: baseUrl,
      auth: { mode: "api_key", key: "sk-ant-valid-secret-key" },
      request: {
        provider: "anthropic",
        model: "claude-sonnet-4-6",
        baseUrl,
        systemPrompt: "Be concise.",
        messages: [{ role: "user", content: "Check weather in Lagos" }],
        tools: [
          {
            name: "lookup_weather",
            description: "Look up weather",
            parameters: { type: "object", properties: { city: { type: "string" } }, required: ["city"] },
          },
        ],
      },
    });
    assert.equal(out.failure, null, `unexpected anthropic failure: ${JSON.stringify(out.failure)}`);
    const payloads = out.events.map((e) => e.payload);
    assert.equal(
      payloads.filter((p) => p.type === "text_chunk").map((p) => p.text).join(""),
      "Hello Anthropic!",
    );
    assert.deepEqual(
      payloads.find((p) => p.type === "tool_call"),
      { type: "tool_call", id: "toolu_01", name: "lookup_weather", arguments: "{\"city\":\"Lagos\"}" },
    );
    assert.deepEqual(
      payloads.find((p) => p.type === "usage_update"),
      { type: "usage_update", input_tokens: 18, output_tokens: 14, total_tokens: 32 },
    );
    assert.deepEqual(payloads.at(-1), { type: "completion", stop_reason: "tool_use" });
  }

  // 2. Anthropic 401 authentication error
  {
    const out = await invokeWorker({
      allowedOrigin: baseUrl,
      auth: { mode: "api_key", key: "sk-ant-invalid-secret-key" },
      request: {
        provider: "anthropic",
        model: "claude-sonnet-4-6",
        baseUrl,
        messages: [{ role: "user", content: "Hi" }],
      },
    });
    assert.equal(out.failure?.category, "authentication", `got: ${JSON.stringify(out)}`);
  }

  // 3. Anthropic 429 rate limit with Retry-After
  {
    const out = await invokeWorker({
      allowedOrigin: baseUrl,
      auth: { mode: "api_key", key: "sk-ant-ratelimit-secret-key" },
      request: {
        provider: "anthropic",
        model: "claude-sonnet-4-6",
        baseUrl,
        messages: [{ role: "user", content: "Hi" }],
      },
    });
    assert.equal(out.failure?.category, "rate_limit");
    assert.equal(out.failure?.retryAfterMs, 7000);
  }

  // 4. OpenAI happy path (streaming text + tool_call + usage + completion)
  {
    const out = await invokeWorker({
      allowedOrigin: baseUrl,
      auth: { mode: "api_key", key: "sk-openai-valid-secret" },
      request: {
        provider: "openai",
        model: "gpt-4.1",
        baseUrl: `${baseUrl}/v1`,
        messages: [{ role: "user", content: "Check weather in Nairobi" }],
        tools: [
          {
            name: "lookup_weather",
            description: "Look up weather",
            parameters: { type: "object", properties: { city: { type: "string" } }, required: ["city"] },
          },
        ],
      },
    });
    assert.equal(out.failure, null, `unexpected openai failure: ${JSON.stringify(out.failure)}`);
    const payloads = out.events.map((e) => e.payload);
    assert.equal(
      payloads.filter((p) => p.type === "text_chunk").map((p) => p.text).join(""),
      "Hello OpenAI!",
    );
    assert.deepEqual(
      payloads.find((p) => p.type === "tool_call"),
      { type: "tool_call", id: "call_oa_01", name: "lookup_weather", arguments: "{\"city\":\"Nairobi\"}" },
    );
    assert.deepEqual(
      payloads.find((p) => p.type === "usage_update"),
      { type: "usage_update", input_tokens: 21, output_tokens: 11, total_tokens: 32 },
    );
    assert.deepEqual(payloads.at(-1), { type: "completion", stop_reason: "tool_use" });
  }

  // 5. OpenAI 401 authentication error
  {
    const out = await invokeWorker({
      allowedOrigin: baseUrl,
      auth: { mode: "api_key", key: "sk-openai-invalid-secret" },
      request: {
        provider: "openai",
        model: "gpt-4.1",
        baseUrl: `${baseUrl}/v1`,
        messages: [{ role: "user", content: "Hi" }],
      },
    });
    assert.equal(out.failure?.category, "authentication", `got: ${JSON.stringify(out)}`);
  }

  // 6. OpenAI 429 rate limit with Retry-After
  {
    const out = await invokeWorker({
      allowedOrigin: baseUrl,
      auth: { mode: "api_key", key: "sk-openai-ratelimit-secret" },
      request: {
        provider: "openai",
        model: "gpt-4.1",
        baseUrl: `${baseUrl}/v1`,
        messages: [{ role: "user", content: "Hi" }],
      },
    });
    assert.equal(out.failure?.category, "rate_limit");
    assert.equal(out.failure?.retryAfterMs, 5000);
  }

  // 7. Gemini happy path (streaming text + tool_call + usage + completion)
  {
    const out = await invokeWorker({
      allowedOrigin: baseUrl,
      auth: { mode: "api_key", key: "gem-valid-secret-key" },
      request: {
        provider: "gemini",
        model: "gemini-2.5-flash",
        baseUrl,
        messages: [{ role: "user", content: "Check weather in Accra" }],
        tools: [
          {
            name: "lookup_weather",
            description: "Look up weather",
            parameters: { type: "object", properties: { city: { type: "string" } }, required: ["city"] },
          },
        ],
      },
    });
    assert.equal(out.failure, null, `unexpected gemini failure: ${JSON.stringify(out.failure)}`);
    const payloads = out.events.map((e) => e.payload);
    assert.equal(
      payloads.filter((p) => p.type === "text_chunk").map((p) => p.text).join(""),
      "Hello Gemini!",
    );
    assert.deepEqual(
      payloads.find((p) => p.type === "tool_call"),
      { type: "tool_call", id: "gem_call_01", name: "lookup_weather", arguments: "{\"city\":\"Accra\"}" },
    );
    assert.deepEqual(
      payloads.find((p) => p.type === "usage_update"),
      { type: "usage_update", input_tokens: 15, output_tokens: 12, total_tokens: 27 },
    );
    assert.deepEqual(payloads.at(-1), { type: "completion", stop_reason: "tool_use" });
  }

  // 8. Gemini 401 authentication error
  {
    const out = await invokeWorker({
      allowedOrigin: baseUrl,
      auth: { mode: "api_key", key: "gem-invalid-secret-key" },
      request: {
        provider: "gemini",
        model: "gemini-2.5-flash",
        baseUrl,
        messages: [{ role: "user", content: "Hi" }],
      },
    });
    assert.equal(out.failure?.category, "authentication", `got: ${JSON.stringify(out)}`);
  }

  // 9. Gemini 429 rate limit with Retry-After
  {
    const out = await invokeWorker({
      allowedOrigin: baseUrl,
      auth: { mode: "api_key", key: "gem-ratelimit-secret-key" },
      request: {
        provider: "gemini",
        model: "gemini-2.5-flash",
        baseUrl,
        messages: [{ role: "user", content: "Hi" }],
      },
    });
    assert.equal(out.failure?.category, "rate_limit");
    assert.equal(out.failure?.retryAfterMs, 9000);
  }

  // 10. Antigravity agent Interactions API streaming via @google/genai
  {
    const out = await invokeWorker({
      allowedOrigin: baseUrl,
      auth: { mode: "api_key", key: "gem-valid-secret-key" },
      request: {
        provider: "gemini",
        model: "antigravity-preview-09-2026",
        baseUrl,
        systemPrompt: "Be concise.",
        messages: [{ role: "user", content: "Check weather in Kigali" }],
        tools: [
          {
            name: "lookup_weather",
            description: "Look up weather",
            parameters: { type: "object", properties: { city: { type: "string" } }, required: ["city"] },
          },
        ],
      },
    });
    assert.equal(out.failure, null, `unexpected antigravity failure: ${JSON.stringify(out.failure)}`);
    const payloads = out.events.map((e) => e.payload);
    assert.equal(
      payloads.filter((p) => p.type === "text_chunk").map((p) => p.text).join(""),
      "Hello Antigravity!",
    );
    assert.deepEqual(
      payloads.find((p) => p.type === "tool_call"),
      { type: "tool_call", id: "ag_call_01", name: "lookup_weather", arguments: "{\"city\":\"Kigali\"}" },
    );
    assert.deepEqual(
      payloads.find((p) => p.type === "usage_update"),
      { type: "usage_update", input_tokens: 20, output_tokens: 13, total_tokens: 33 },
    );
    assert.deepEqual(payloads.at(-1), { type: "completion", stop_reason: "tool_use" });
    assert.equal(recordedInteractionBodies.length, 1);
    assert.equal(recordedInteractionBodies[0].pathname, "/v1beta/interactions");
    assert.deepEqual(recordedInteractionBodies[0].body.environment, { type: "remote" });
  }

  // 10b. Antigravity agent forwards explicit interactionEnvironment override
  {
    const out = await invokeWorker({
      allowedOrigin: baseUrl,
      auth: { mode: "api_key", key: "gem-valid-secret-key" },
      request: {
        provider: "gemini",
        model: "antigravity-preview-09-2026",
        baseUrl,
        interactionEnvironment: { type: "remote", mode: "on_demand" },
        messages: [{ role: "user", content: "Check custom environment" }],
      },
    });
    assert.equal(out.failure, null, `unexpected antigravity override failure: ${JSON.stringify(out.failure)}`);
    assert.equal(recordedInteractionBodies.length, 2);
    assert.equal(recordedInteractionBodies[1].pathname, "/v1beta/interactions");
    assert.deepEqual(recordedInteractionBodies[1].body.environment, {
      type: "remote",
      mode: "on_demand",
    });
  }

  // 11. Per-provider host isolation inside workerd
  {
    const out = await invokeWorker({
      allowedOrigin: "https://api.anthropic.com",
      auth: { mode: "api_key", key: "sk-ant-valid-secret-key" },
      request: {
        provider: "anthropic",
        model: "claude-sonnet-4-6",
        baseUrl,
        messages: [{ role: "user", content: "Hi" }],
      },
    });
    assert.equal(out.failure?.category, "permission_denial");
    assert.ok(!JSON.stringify(out).includes("sk-ant-valid-secret-key"));
  }

  console.log("PASS: All 11 Miniflare workerd official SDK tests succeeded (Anthropic, OpenAI, Gemini, Antigravity Interactions).");
} finally {
  await mf.dispose();
  server.close();
}
