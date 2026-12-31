/**
 * Single host-agnostic entry point for Anthropic, OpenAI, and Google Gemini
 * official SDK providers.
 *
 * Runs identically inside:
 * 1. Embedded native V8 (`deno_core`) via `globalThis.__eweProvider`.
 * 2. Cloudflare Workers (`workerd` / `miniflare`) via `runProviderRequest(host, request)`.
 */

import { runAnthropicRequest } from "./anthropic.js";
import { runGeminiRequest } from "./gemini.js";
import { runOpenAiRequest } from "./openai.js";
import {
  type FetchMetadataTracker,
  type ProviderHost,
  type WireRequest,
  mapSdkError,
} from "./protocol.js";

export type {
  ErrorCategoryCode,
  MappedSdkError,
  ProviderHost,
  ProviderKind,
  StreamEventEnvelope,
  StreamEventPayload,
  WireAuth,
  WireMessage,
  WireParams,
  WireRequest,
  WireTool,
  WireToolCallMessage,
  WireToolChoice,
} from "./protocol.js";
export { extractRetryAfterMs, mapSdkError, parseRetryAfterHeaderMs } from "./protocol.js";

function isWireRequest(value: unknown): value is WireRequest {
  if (!value || typeof value !== "object") {
    return false;
  }
  const obj = value as Record<string, unknown>;
  return (
    (obj.provider === "anthropic" ||
      obj.provider === "openai" ||
      obj.provider === "gemini") &&
    typeof obj.model === "string" &&
    obj.model.length > 0 &&
    Array.isArray(obj.messages)
  );
}

/**
 * Dispatches one provider request through the matching official vendor SDK.
 */
export async function runProviderRequest(
  host: ProviderHost,
  request: WireRequest,
): Promise<void> {
  const tracker: FetchMetadataTracker = {};
  try {
    switch (request.provider) {
      case "anthropic":
        await runAnthropicRequest(host, request, tracker);
        return;
      case "openai":
        await runOpenAiRequest(host, request, tracker);
        return;
      case "gemini":
        await runGeminiRequest(host, request, tracker);
        return;
    }
  } catch (err) {
    const mapped = mapSdkError(err, tracker);
    host.fail(mapped.category, mapped.message, mapped.retryAfterMs);
  }
}

/**
 * Executes the active request from `globalThis.__eweProvider` inside embedded V8.
 */
export async function runFromGlobalBridge(): Promise<void> {
  const globalRecord = globalThis as Record<string, unknown>;
  const host = globalRecord.__eweProvider as ProviderHost | undefined;
  if (!host) {
    return;
  }
  if (!isWireRequest(host.payload)) {
    host.fail(
      "invalid_request",
      "provider request payload must include provider, non-empty model, and messages array",
    );
    return;
  }
  await runProviderRequest(host, host.payload);
}

// Auto-run when evaluated inside an isolated native V8 execution context.
if (
  typeof globalThis !== "undefined" &&
  (globalThis as Record<string, unknown>).__eweProvider !== undefined
) {
  void runFromGlobalBridge();
}
