/**
 * Shared host-agnostic wire contract between Rust runtimes and official
 * JavaScript (JS) provider Software Development Kit (SDK) adapters.
 *
 * This module runs identically inside embedded V8 (`deno_core`) and
 * Cloudflare Workers (`workerd` / `miniflare`).
 */

export type ProviderKind = "anthropic" | "openai" | "gemini";

export type WireAuth =
  | { mode: "api_key"; key: string }
  | { mode: "bearer_token"; token: string }
  | {
      mode: "cloud_credentials";
      access_key_id: string;
      secret_access_key?: string | null;
      session_token?: string | null;
      private_key?: string | null;
      region: string;
    };

export interface WireToolCallMessage {
  id: string;
  name: string;
  arguments: string;
}

export type WireMessage =
  | { role: "system"; content: string }
  | { role: "user"; content: string }
  | {
      role: "assistant";
      content?: string;
      toolCalls?: WireToolCallMessage[];
    }
  | {
      role: "tool";
      toolCallId: string;
      name: string;
      content: string;
      isError?: boolean;
    };

export interface WireTool {
  name: string;
  description: string;
  parameters: Record<string, unknown>;
}

export type WireToolChoice =
  | { kind: "auto" }
  | { kind: "none" }
  | { kind: "required" }
  | { kind: "function"; name: string };

export interface WireParams {
  maxTokens?: number;
  temperature?: number;
  topP?: number;
  stopSequences?: string[];
}

export interface WireRequest {
  provider: ProviderKind;
  model: string;
  baseUrl?: string;
  apiVersion?: string;
  interactionEnvironment?: string | Record<string, unknown>;
  systemPrompt?: string;
  messages: WireMessage[];
  tools?: WireTool[];
  toolChoice?: WireToolChoice;
  params?: WireParams;
}

export type StreamEventPayload =
  | { type: "text_chunk"; text: string }
  | { type: "tool_call"; id: string; name: string; arguments: string }
  | {
      type: "usage_update";
      input_tokens: number;
      output_tokens: number;
      total_tokens: number;
    }
  | { type: "completion"; stop_reason: string };

export interface StreamEventEnvelope {
  payload: StreamEventPayload;
  metadata?: Record<string, string>;
}

export type ErrorCategoryCode =
  | "invalid_request"
  | "unknown_provider"
  | "authentication"
  | "permission_denial"
  | "rate_limit"
  | "network_transport"
  | "upstream_provider"
  | "adapter_runtime"
  | "resource_limit"
  | "timeout"
  | "cancellation";

export interface MappedSdkError {
  category: ErrorCategoryCode;
  message: string;
  retryAfterMs?: number;
}

export interface ProviderHost {
  readonly providerId: string;
  readonly token: string;
  readonly payload: unknown;
  readonly auth: WireAuth;
  readonly signal: AbortSignal;
  emit(event: StreamEventEnvelope, overrideToken?: string): Promise<void>;
  fetch: typeof fetch;
  log(level: string, message: string): void;
  fail(category: ErrorCategoryCode, message: string, retryAfterMs?: number): void;
}

export interface FetchMetadataTracker {
  lastStatus?: number;
  lastRetryAfterMs?: number;
}

/**
 * Parses a positive whole-millisecond retry delay from standard HTTP headers.
 */
export function parseRetryAfterHeaderMs(raw: string | null | undefined): number | undefined {
  if (!raw) {
    return undefined;
  }
  const trimmed = raw.trim();
  if (!trimmed) {
    return undefined;
  }
  if (trimmed.endsWith("ms")) {
    const parsed = Number.parseInt(trimmed.slice(0, -2).trim(), 10);
    return Number.isSafeInteger(parsed) && parsed > 0 ? parsed : undefined;
  }
  if (trimmed.endsWith("s")) {
    const parsed = Number.parseInt(trimmed.slice(0, -1).trim(), 10);
    return Number.isSafeInteger(parsed) && parsed > 0 ? parsed * 1000 : undefined;
  }
  if (/^\d+$/.test(trimmed)) {
    const parsed = Number.parseInt(trimmed, 10);
    return Number.isSafeInteger(parsed) && parsed > 0 ? parsed * 1000 : undefined;
  }
  return undefined;
}

/**
 * Extracts a positive whole-millisecond retry delay from a Headers-like object.
 */
export function extractRetryAfterMs(headers: unknown): number | undefined {
  if (!headers || typeof headers !== "object") {
    return undefined;
  }
  const readHeader = (name: string): string | null | undefined => {
    const candidate = headers as { get?: (k: string) => string | null };
    if (typeof candidate.get === "function") {
      return candidate.get(name);
    }
    const record = headers as Record<string, unknown>;
    for (const [k, v] of Object.entries(record)) {
      if (k.toLowerCase() === name && typeof v === "string") {
        return v;
      }
    }
    return undefined;
  };

  const explicitMs = readHeader("retry-after-ms");
  if (explicitMs) {
    const parsed = Number.parseInt(explicitMs.trim(), 10);
    if (Number.isSafeInteger(parsed) && parsed > 0) {
      return parsed;
    }
  }
  return parseRetryAfterHeaderMs(readHeader("retry-after"));
}

/**
 * Wraps the host guarded fetch function to capture HTTP status and retry headers
 * for consistent error mapping across all three official vendor SDKs.
 */
export function wrapTrackedFetch(
  hostFetch: typeof fetch,
  tracker: FetchMetadataTracker,
): typeof fetch {
  return (async (input: RequestInfo | URL, init?: RequestInit): Promise<Response> => {
    const response = await hostFetch(input, init);
    tracker.lastStatus = response.status;
    tracker.lastRetryAfterMs = extractRetryAfterMs(response.headers);
    return response;
  }) as typeof fetch;
}

/**
 * Maps an official SDK exception or host guard error to a structured category.
 */
export function mapSdkError(err: unknown, tracker?: FetchMetadataTracker): MappedSdkError {
  const errObj = (err && typeof err === "object" ? err : {}) as Record<string, unknown>;
  const name = typeof errObj.name === "string" ? errObj.name : "";
  const rawMessage =
    typeof errObj.message === "string" && errObj.message.length > 0
      ? errObj.message
      : String(err);

  // Preserve sandbox permission denials before generic network error heuristics.
  if (
    name === "PermissionDenied" ||
    rawMessage.includes("PermissionDenied") ||
    rawMessage.includes("not declared in provider allowlist") ||
    rawMessage.includes("blocked by sandbox policy") ||
    rawMessage.includes("is forbidden")
  ) {
    return {
      category: "permission_denial",
      message: rawMessage,
    };
  }

  if (
    name === "AbortError" ||
    name === "APIUserAbortError" ||
    rawMessage.toLowerCase().includes("aborted") ||
    rawMessage.toLowerCase().includes("cancelled")
  ) {
    return {
      category: "cancellation",
      message: rawMessage,
    };
  }

  const statusFromErr =
    typeof errObj.status === "number" && Number.isFinite(errObj.status)
      ? errObj.status
      : typeof errObj.statusCode === "number" && Number.isFinite(errObj.statusCode)
        ? errObj.statusCode
        : undefined;
  const status = statusFromErr ?? tracker?.lastStatus;

  if (status === 401 || status === 403 || name === "AuthenticationError" || name === "PermissionDeniedError") {
    return {
      category: "authentication",
      message: rawMessage,
    };
  }

  if (status === 429 || name === "RateLimitError") {
    const retryAfterMs =
      extractRetryAfterMs(errObj.headers) ?? tracker?.lastRetryAfterMs;
    return {
      category: "rate_limit",
      message: rawMessage,
      retryAfterMs,
    };
  }

  if (status === 400 || status === 422 || name === "BadRequestError" || name === "UnprocessableEntityError") {
    return {
      category: "invalid_request",
      message: rawMessage,
    };
  }

  if (status !== undefined && status >= 500) {
    return {
      category: "upstream_provider",
      message: rawMessage,
    };
  }

  if (
    name === "APIConnectionTimeoutError" ||
    rawMessage.toLowerCase().includes("timed out")
  ) {
    return {
      category: "timeout",
      message: rawMessage,
    };
  }

  if (
    name === "APIConnectionError" ||
    rawMessage.includes("TCP connect") ||
    rawMessage.includes("TLS") ||
    rawMessage.includes("DNS") ||
    rawMessage.includes("network")
  ) {
    return {
      category: "network_transport",
      message: rawMessage,
    };
  }

  if (status !== undefined) {
    return {
      category: "upstream_provider",
      message: rawMessage,
    };
  }

  return {
    category: "adapter_runtime",
    message: rawMessage,
  };
}
