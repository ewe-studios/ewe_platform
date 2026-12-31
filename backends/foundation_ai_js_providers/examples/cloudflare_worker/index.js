/**
 * Cloudflare Worker example for `foundation_ai_js_providers`.
 *
 * Uses the bundled official OpenAI (`openai`) and Google Gemini (`@google/genai`)
 * Software Development Kit (SDK) adapters with zero Node.js built-ins.
 * Enforces a Cloudflare Access email allowlist and per-provider outbound host
 * isolation on every request.
 */

import { runProviderRequest } from "./providers.bundle.mjs";

const DEFAULT_ALLOWED_EMAILS = [
  "trinoxf@gmail.com",
  "alex.ewetumo@gmail.com",
];

const DEFAULT_OPENAI_MODEL = "gpt-6.3-astra";
const DEFAULT_GEMINI_MODEL = "gemini-4-neon";
const DEFAULT_ANTIGRAVITY_AGENT = "antigravity-preview-09-2026";

const ALLOWED_PRODUCTION_HOSTS = {
  openai: "api.openai.com",
  gemini: "generativelanguage.googleapis.com",
};

const VALID_PROVIDERS = new Set(["openai", "gemini", "antigravity", "both"]);

function jsonResponse(payload, status = 200) {
  return new Response(JSON.stringify(payload), {
    status,
    headers: {
      "content-type": "application/json; charset=utf-8",
      "cache-control": "no-store",
    },
  });
}

function normalizeEmail(raw) {
  if (typeof raw !== "string") {
    return "";
  }
  return raw.trim().toLowerCase();
}

function readAllowedEmails(env) {
  const configured = typeof env?.ALLOWED_EMAILS === "string" ? env.ALLOWED_EMAILS : "";
  const parsed = configured
    .split(",")
    .map(normalizeEmail)
    .filter((entry) => entry.length > 0);
  if (parsed.length > 0) {
    return new Set(parsed);
  }
  return new Set(DEFAULT_ALLOWED_EMAILS);
}

function checkAccessIdentity(request, env) {
  const email = normalizeEmail(request.headers.get("Cf-Access-Authenticated-User-Email"));
  const allowedEmails = readAllowedEmails(env);
  if (!email || !allowedEmails.has(email)) {
    return null;
  }
  return email;
}

function readSecret(env, name) {
  const value = env?.[name];
  if (typeof value !== "string") {
    return "";
  }
  return value.trim();
}

function resolveLoopbackOrigin(env) {
  const raw = typeof env?.TEST_LOOPBACK_ORIGIN === "string" ? env.TEST_LOOPBACK_ORIGIN.trim() : "";
  if (!raw) {
    return null;
  }
  let parsed;
  try {
    parsed = new URL(raw);
  } catch {
    return null;
  }
  if (parsed.protocol !== "http:" || parsed.hostname !== "127.0.0.1") {
    return null;
  }
  return parsed.origin;
}

function createGuardedFetch(providerKind, loopbackOrigin) {
  const expectedHost = ALLOWED_PRODUCTION_HOSTS[providerKind];
  return async (input, init) => {
    const rawUrl =
      typeof input === "string"
        ? input
        : input && typeof input.url === "string"
          ? input.url
          : String(input);
    const parsed = new URL(rawUrl);

    if (loopbackOrigin) {
      if (parsed.origin !== loopbackOrigin) {
        const err = new Error(
          `host '${parsed.host}' is not declared in provider allowlist`,
        );
        err.name = "PermissionDenied";
        throw err;
      }
      return fetch(input, init);
    }

    if (parsed.protocol !== "https:" || parsed.hostname !== expectedHost) {
      const err = new Error(
        `host '${parsed.host}' is not declared in provider allowlist`,
      );
      err.name = "PermissionDenied";
      throw err;
    }
    return fetch(input, init);
  };
}

function redactSecrets(message, secrets) {
  let sanitized = String(message ?? "");
  const sorted = secrets
    .filter((secret) => typeof secret === "string" && secret.length >= 4)
    .sort((a, b) => b.length - a.length);

  for (const secret of sorted) {
    sanitized = sanitized.split(secret).join("<redacted>");
  }
  sanitized = sanitized.replace(/Bearer\s+[^\s"',;)}]+/gi, "Bearer <redacted>");
  return sanitized;
}

function buildWireBaseUrl(providerKind, loopbackOrigin) {
  if (!loopbackOrigin) {
    return undefined;
  }
  if (providerKind === "openai") {
    return `${loopbackOrigin}/v1`;
  }
  return loopbackOrigin;
}

function validateStreamBody(body) {
  if (!body || typeof body !== "object" || Array.isArray(body)) {
    return { error: "Request body must be a JSON object" };
  }
  const provider = body.provider;
  if (typeof provider !== "string" || !VALID_PROVIDERS.has(provider)) {
    return {
      error: "Field 'provider' must be 'openai', 'gemini', 'antigravity', or 'both'",
    };
  }
  const prompt = typeof body.prompt === "string" ? body.prompt.trim() : "";
  if (!prompt) {
    return { error: "Field 'prompt' must be a non-empty string" };
  }
  if (body.system !== undefined && typeof body.system !== "string") {
    return { error: "Field 'system' must be a string when provided" };
  }
  if (body.model !== undefined && (typeof body.model !== "string" || !body.model.trim())) {
    return { error: "Field 'model' must be a non-empty string when provided" };
  }
  if (
    body.openaiModel !== undefined &&
    (typeof body.openaiModel !== "string" || !body.openaiModel.trim())
  ) {
    return { error: "Field 'openaiModel' must be a non-empty string when provided" };
  }
  if (
    body.geminiModel !== undefined &&
    (typeof body.geminiModel !== "string" || !body.geminiModel.trim())
  ) {
    return { error: "Field 'geminiModel' must be a non-empty string when provided" };
  }
  if (body.maxTokens !== undefined) {
    if (!Number.isSafeInteger(body.maxTokens) || body.maxTokens <= 0) {
      return { error: "Field 'maxTokens' must be a positive integer when provided" };
    }
  }
  let environment;
  if (body.environment !== undefined) {
    if (typeof body.environment === "string") {
      const trimmedEnv = body.environment.trim();
      if (!trimmedEnv) {
        return {
          error: "Field 'environment' must be a non-empty string or an object when provided",
        };
      }
      environment = trimmedEnv;
    } else if (
      body.environment &&
      typeof body.environment === "object" &&
      !Array.isArray(body.environment)
    ) {
      environment = body.environment;
    } else {
      return {
        error: "Field 'environment' must be a non-empty string or an object when provided",
      };
    }
  }
  return {
    value: {
      provider,
      prompt,
      model: body.model?.trim(),
      openaiModel: body.openaiModel?.trim(),
      geminiModel: body.geminiModel?.trim(),
      system: body.system,
      maxTokens: body.maxTokens,
      environment,
    },
  };
}

function buildExecutionTargets(spec, openaiKey, geminiKey, loopbackOrigin) {
  const params = spec.maxTokens !== undefined ? { maxTokens: spec.maxTokens } : undefined;
  const baseMessages = [{ role: "user", content: spec.prompt }];
  const targets = [];

  if (spec.provider === "openai" || spec.provider === "both") {
    const model =
      spec.provider === "both"
        ? (spec.openaiModel ?? DEFAULT_OPENAI_MODEL)
        : (spec.model ?? spec.openaiModel ?? DEFAULT_OPENAI_MODEL);
    targets.push({
      label: "openai",
      wireProvider: "openai",
      model,
      apiKey: openaiKey,
      wireRequest: {
        provider: "openai",
        model,
        baseUrl: buildWireBaseUrl("openai", loopbackOrigin),
        systemPrompt: spec.system,
        messages: baseMessages,
        params,
      },
    });
  }

  if (spec.provider === "gemini" || spec.provider === "both") {
    const model =
      spec.provider === "both"
        ? (spec.geminiModel ?? DEFAULT_GEMINI_MODEL)
        : (spec.model ?? spec.geminiModel ?? DEFAULT_GEMINI_MODEL);
    targets.push({
      label: "gemini",
      wireProvider: "gemini",
      model,
      apiKey: geminiKey,
      wireRequest: {
        provider: "gemini",
        model,
        baseUrl: buildWireBaseUrl("gemini", loopbackOrigin),
        ...(spec.environment !== undefined
          ? { interactionEnvironment: spec.environment }
          : {}),
        systemPrompt: spec.system,
        messages: baseMessages,
        params,
      },
    });
  }

  if (spec.provider === "antigravity") {
    const model = spec.model ?? DEFAULT_ANTIGRAVITY_AGENT;
    targets.push({
      label: "antigravity",
      wireProvider: "gemini",
      model,
      apiKey: geminiKey,
      wireRequest: {
        provider: "gemini",
        model,
        baseUrl: buildWireBaseUrl("gemini", loopbackOrigin),
        ...(spec.environment !== undefined
          ? { interactionEnvironment: spec.environment }
          : {}),
        systemPrompt: spec.system,
        messages: baseMessages,
        params,
      },
    });
  }

  return targets;
}

function handleHealth(authenticatedEmail, env) {
  const openaiConfigured = readSecret(env, "OPENAI_API_KEY").length > 0;
  const geminiConfigured = readSecret(env, "GEMINI_API_KEY").length > 0;

  return jsonResponse({
    ok: true,
    authenticatedEmail,
    zeroCliTokenExtraction: true,
    providers: {
      openai: {
        configured: openaiConfigured,
        defaultModel: DEFAULT_OPENAI_MODEL,
      },
      gemini: {
        configured: geminiConfigured,
        defaultModel: DEFAULT_GEMINI_MODEL,
        antigravityAgent: DEFAULT_ANTIGRAVITY_AGENT,
      },
    },
  });
}

async function handleStream(request, env, ctx) {
  let rawBody;
  try {
    rawBody = await request.json();
  } catch {
    return jsonResponse({ error: "invalid_request", message: "Invalid JSON body" }, 400);
  }

  const parsed = validateStreamBody(rawBody);
  if (parsed.error) {
    return jsonResponse({ error: "invalid_request", message: parsed.error }, 400);
  }
  const spec = parsed.value;

  const openaiKey = readSecret(env, "OPENAI_API_KEY");
  const geminiKey = readSecret(env, "GEMINI_API_KEY");
  const missingSecrets = [];

  if ((spec.provider === "openai" || spec.provider === "both") && !openaiKey) {
    missingSecrets.push("OPENAI_API_KEY");
  }
  if (
    (spec.provider === "gemini" ||
      spec.provider === "antigravity" ||
      spec.provider === "both") &&
    !geminiKey
  ) {
    missingSecrets.push("GEMINI_API_KEY");
  }
  if (missingSecrets.length > 0) {
    return jsonResponse(
      {
        error: "missing_secret",
        missingSecrets,
        message: `Required Cloudflare Worker secret is not configured: ${missingSecrets.join(", ")}`,
      },
      503,
    );
  }

  const configuredSecrets = [openaiKey, geminiKey].filter((value) => value.length > 0);
  const loopbackOrigin = resolveLoopbackOrigin(env);
  const targets = buildExecutionTargets(spec, openaiKey, geminiKey, loopbackOrigin);

  const { readable, writable } = new TransformStream();
  const writer = writable.getWriter();
  const encoder = new TextEncoder();
  const controller = new AbortController();

  const onRequestAbort = () => {
    controller.abort();
  };
  if (request.signal) {
    if (request.signal.aborted) {
      controller.abort();
    } else {
      request.signal.addEventListener("abort", onRequestAbort, { once: true });
    }
  }

  let writeChain = Promise.resolve();
  let streamClosed = false;

  const writeSse = (eventName, payload) => {
    if (streamClosed) {
      return Promise.resolve();
    }
    const frame = `event: ${eventName}\ndata: ${JSON.stringify(payload)}\n\n`;
    writeChain = writeChain
      .then(() => writer.write(encoder.encode(frame)))
      .catch(() => {
        streamClosed = true;
      });
    return writeChain;
  };

  const runTarget = async (target) => {
    const guardedFetch = createGuardedFetch(target.wireProvider, loopbackOrigin);
    const host = {
      providerId: target.label,
      token: `cf-worker-${target.label}`,
      payload: target.wireRequest,
      auth: { mode: "api_key", key: target.apiKey },
      signal: controller.signal,
      async emit(envelope) {
        const payload = envelope?.payload;
        if (!payload || typeof payload.type !== "string") {
          return;
        }
        await writeSse(payload.type, {
          provider: target.label,
          model: target.model,
          ...payload,
        });
      },
      fetch: guardedFetch,
      log() {},
      fail(category, message, retryAfterMs) {
        const safeMessage = redactSecrets(message, configuredSecrets);
        void writeSse("error", {
          type: "error",
          provider: target.label,
          model: target.model,
          category,
          message: safeMessage,
          retry_after_ms: retryAfterMs ?? null,
        });
      },
    };

    try {
      await runProviderRequest(host, target.wireRequest);
    } catch (err) {
      const safeMessage = redactSecrets(err?.message ?? String(err), configuredSecrets);
      await writeSse("error", {
        type: "error",
        provider: target.label,
        model: target.model,
        category: "adapter_runtime",
        message: safeMessage,
        retry_after_ms: null,
      });
    }
  };

  const streamTask = (async () => {
    try {
      await Promise.all(targets.map(runTarget));
      await writeChain;
    } finally {
      if (request.signal) {
        request.signal.removeEventListener("abort", onRequestAbort);
      }
      if (!streamClosed) {
        streamClosed = true;
        await writer.close().catch(() => {});
      }
    }
  })();

  if (ctx && typeof ctx.waitUntil === "function") {
    ctx.waitUntil(streamTask);
  }

  return new Response(readable, {
    status: 200,
    headers: {
      "content-type": "text/event-stream; charset=utf-8",
      "cache-control": "no-cache, no-store",
      "x-accel-buffering": "no",
    },
  });
}

export default {
  async fetch(request, env, ctx) {
    const authenticatedEmail = checkAccessIdentity(request, env);
    if (!authenticatedEmail) {
      return jsonResponse(
        {
          error: "forbidden",
          message: "Cloudflare Access identity is not allowed",
        },
        403,
      );
    }

    const url = new URL(request.url);
    if (url.pathname === "/health") {
      if (request.method !== "GET") {
        return jsonResponse({ error: "method_not_allowed", message: "Use GET for /health" }, 405);
      }
      return handleHealth(authenticatedEmail, env);
    }

    if (url.pathname === "/v1/stream") {
      if (request.method !== "POST") {
        return jsonResponse(
          { error: "method_not_allowed", message: "Use POST for /v1/stream" },
          405,
        );
      }
      return handleStream(request, env, ctx);
    }

    return jsonResponse({ error: "not_found", message: "Route not found" }, 404);
  },
};
