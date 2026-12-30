/**
 * Official Google Gemini SDK adapter using `@google/genai/web`.
 *
 * Streams text chunks, function calls, usage metadata, and completion events
 * through the host-mediated guarded fetch bridge.
 */

import {
  FunctionCallingConfigMode,
  GoogleGenAI,
  type Content,
  type FunctionDeclaration,
  type GenerateContentConfig,
  type HttpOptions,
  type Part,
} from "@google/genai/web";

import {
  type FetchMetadataTracker,
  type ProviderHost,
  type WireMessage,
  type WireRequest,
  type WireTool,
  type WireToolChoice,
  wrapTrackedFetch,
} from "./protocol.js";

function mapGeminiContents(messages: WireMessage[]): {
  systemParts: string[];
  contents: Content[];
} {
  const systemParts: string[] = [];
  const contents: Content[] = [];

  for (const msg of messages) {
    if (msg.role === "system") {
      if (msg.content.length > 0) {
        systemParts.push(msg.content);
      }
      continue;
    }

    if (msg.role === "user") {
      contents.push({
        role: "user",
        parts: [{ text: msg.content }],
      });
      continue;
    }

    if (msg.role === "assistant") {
      const parts: Part[] = [];
      if (msg.content && msg.content.length > 0) {
        parts.push({ text: msg.content });
      }
      if (msg.toolCalls) {
        for (const call of msg.toolCalls) {
          let parsedArgs: Record<string, unknown> = {};
          try {
            const parsed = JSON.parse(call.arguments);
            if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) {
              parsedArgs = parsed as Record<string, unknown>;
            }
          } catch {
            parsedArgs = {};
          }
          parts.push({
            functionCall: {
              id: call.id,
              name: call.name,
              args: parsedArgs,
            },
          });
        }
      }
      if (parts.length > 0) {
        contents.push({ role: "model", parts });
      }
      continue;
    }

    if (msg.role === "tool") {
      let responseObj: Record<string, unknown>;
      try {
        const parsed = JSON.parse(msg.content);
        if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) {
          responseObj = parsed as Record<string, unknown>;
        } else {
          responseObj = { output: msg.content };
        }
      } catch {
        responseObj = { output: msg.content };
      }
      contents.push({
        role: "user",
        parts: [
          {
            functionResponse: {
              id: msg.toolCallId,
              name: msg.name,
              response: responseObj,
            },
          },
        ],
      });
    }
  }

  return { systemParts, contents };
}

function mapGeminiTools(tools: WireTool[] | undefined): FunctionDeclaration[] | undefined {
  if (!tools || tools.length === 0) {
    return undefined;
  }
  return tools.map((tool) => ({
    name: tool.name,
    description: tool.description,
    parametersJsonSchema: tool.parameters,
  }));
}

function mapGeminiToolConfig(
  choice: WireToolChoice | undefined,
): GenerateContentConfig["toolConfig"] {
  if (!choice) {
    return undefined;
  }
  switch (choice.kind) {
    case "auto":
      return {
        functionCallingConfig: {
          mode: FunctionCallingConfigMode.AUTO,
        },
      };
    case "none":
      return {
        functionCallingConfig: {
          mode: FunctionCallingConfigMode.NONE,
        },
      };
    case "required":
      return {
        functionCallingConfig: {
          mode: FunctionCallingConfigMode.ANY,
        },
      };
    case "function":
      return {
        functionCallingConfig: {
          mode: FunctionCallingConfigMode.ANY,
          allowedFunctionNames: [choice.name],
        },
      };
  }
}

function normalizeFinishReason(raw: string | undefined): string {
  switch (raw) {
    case "STOP":
      return "stop";
    case "MAX_TOKENS":
      return "length";
    default:
      return raw && raw.length > 0 ? raw.toLowerCase() : "stop";
  }
}

export async function runGeminiRequest(
  host: ProviderHost,
  request: WireRequest,
  tracker: FetchMetadataTracker,
): Promise<void> {
  const httpOptions: HttpOptions = {
    baseUrl: request.baseUrl ?? "https://generativelanguage.googleapis.com",
    fetch: wrapTrackedFetch(host.fetch, tracker),
    retryOptions: { attempts: 1 },
  };

  let apiKey = "";
  if (host.auth.mode === "api_key") {
    apiKey = host.auth.key;
  } else if (host.auth.mode === "bearer_token") {
    httpOptions.headers = {
      Authorization: `Bearer ${host.auth.token}`,
    };
    apiKey = "bearer-token-mode";
  } else if (host.auth.mode === "cloud_credentials") {
    const token = host.auth.session_token ?? host.auth.secret_access_key ?? "";
    if (!token) {
      host.fail("authentication", "Gemini cloud credentials require a token or secret");
      return;
    }
    httpOptions.headers = {
      Authorization: `Bearer ${token}`,
      "x-goog-user-project": host.auth.access_key_id,
    };
    apiKey = "cloud-credentials-mode";
  }

  const ai = new GoogleGenAI({
    apiKey,
    httpOptions,
  });

  const { systemParts, contents } = mapGeminiContents(request.messages);
  const allSystem = [
    ...(request.systemPrompt ? [request.systemPrompt] : []),
    ...systemParts,
  ].join("\n\n");

  const config: GenerateContentConfig = {
    abortSignal: host.signal,
    ...(allSystem.length > 0 ? { systemInstruction: allSystem } : {}),
    ...(request.params?.maxTokens !== undefined
      ? { maxOutputTokens: request.params.maxTokens }
      : {}),
    ...(request.params?.temperature !== undefined
      ? { temperature: request.params.temperature }
      : {}),
    ...(request.params?.topP !== undefined ? { topP: request.params.topP } : {}),
    ...(request.params?.stopSequences && request.params.stopSequences.length > 0
      ? { stopSequences: request.params.stopSequences }
      : {}),
  };

  const declarations = mapGeminiTools(request.tools);
  if (declarations) {
    config.tools = [{ functionDeclarations: declarations }];
    const toolConfig = mapGeminiToolConfig(request.toolChoice);
    if (toolConfig) {
      config.toolConfig = toolConfig;
    }
  }

  const responseStream = await ai.models.generateContentStream({
    model: request.model,
    contents,
    config,
  });

  let stopReason = "stop";
  let emittedToolCall = false;
  let toolCounter = 0;

  for await (const chunk of responseStream) {
    const candidate = chunk.candidates?.[0];
    const parts = candidate?.content?.parts ?? [];

    for (const part of parts) {
      if (typeof part.text === "string" && part.text.length > 0) {
        await host.emit({
          payload: {
            type: "text_chunk",
            text: part.text,
          },
        });
      }
      if (part.functionCall && part.functionCall.name) {
        const callId = part.functionCall.id ?? `gemini_call_${toolCounter++}`;
        const argsJson = JSON.stringify(part.functionCall.args ?? {});
        emittedToolCall = true;
        await host.emit({
          payload: {
            type: "tool_call",
            id: callId,
            name: part.functionCall.name,
            arguments: argsJson,
          },
        });
      }
    }

    if (chunk.usageMetadata) {
      const inputTokens = chunk.usageMetadata.promptTokenCount ?? 0;
      const outputTokens = chunk.usageMetadata.candidatesTokenCount ?? 0;
      const totalTokens = chunk.usageMetadata.totalTokenCount ?? inputTokens + outputTokens;
      await host.emit({
        payload: {
          type: "usage_update",
          input_tokens: inputTokens,
          output_tokens: outputTokens,
          total_tokens: totalTokens,
        },
      });
    }

    if (candidate?.finishReason) {
      stopReason = normalizeFinishReason(String(candidate.finishReason));
    }
  }

  if (emittedToolCall && stopReason === "stop") {
    stopReason = "tool_use";
  }

  await host.emit({
    payload: {
      type: "completion",
      stop_reason: stopReason,
    },
  });
}
