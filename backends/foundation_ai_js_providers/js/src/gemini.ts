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
  type Interactions,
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

function mapInteractionInput(
  messages: WireMessage[],
): Interactions.InteractionCreateParams.CreateAgentInteractionParamsStreaming["input"] {
  const steps: Interactions.Step[] = [];
  let singleUserText: string | undefined;
  let nonSystemCount = 0;

  for (const msg of messages) {
    if (msg.role === "system") {
      continue;
    }
    nonSystemCount += 1;

    if (msg.role === "user") {
      if (nonSystemCount === 1) {
        singleUserText = msg.content;
      } else {
        singleUserText = undefined;
      }
      steps.push({
        type: "user_input",
        content: [{ type: "text", text: msg.content }],
      });
      continue;
    }

    singleUserText = undefined;
    if (msg.role === "assistant") {
      if (msg.content && msg.content.length > 0) {
        steps.push({
          type: "model_output",
          content: [{ type: "text", text: msg.content }],
        });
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
          steps.push({
            type: "function_call",
            id: call.id,
            name: call.name,
            arguments: parsedArgs,
          });
        }
      }
      continue;
    }

    if (msg.role === "tool") {
      steps.push({
        type: "function_result",
        call_id: msg.toolCallId,
        name: msg.name,
        result: msg.content,
        ...(msg.isError !== undefined ? { is_error: msg.isError } : {}),
      });
    }
  }

  if (nonSystemCount === 1 && singleUserText !== undefined) {
    return singleUserText;
  }
  return steps;
}

function mapInteractionTools(
  tools: WireTool[] | undefined,
): Interactions.InteractionCreateParams.CreateAgentInteractionParamsStreaming["tools"] {
  if (!tools || tools.length === 0) {
    return undefined;
  }
  return tools.map((tool) => ({
    type: "function" as const,
    name: tool.name,
    description: tool.description,
    parameters: tool.parameters,
  }));
}

async function emitInteractionUsage(
  host: ProviderHost,
  usage: Interactions.Usage | undefined,
): Promise<void> {
  if (!usage) {
    return;
  }
  const inputTokens = usage.total_input_tokens ?? usage.initial_input_tokens ?? 0;
  const outputTokens = usage.total_output_tokens ?? 0;
  const totalTokens = usage.total_tokens ?? inputTokens + outputTokens;
  await host.emit({
    payload: {
      type: "usage_update",
      input_tokens: inputTokens,
      output_tokens: outputTokens,
      total_tokens: totalTokens,
    },
  });
}

function resolveInteractionEnvironment(
  raw: WireRequest["interactionEnvironment"],
): Interactions.Environment | string {
  if (typeof raw === "string") {
    const trimmed = raw.trim();
    if (trimmed.length > 0) {
      return trimmed;
    }
  } else if (raw && typeof raw === "object" && !Array.isArray(raw)) {
    return raw as Interactions.Environment;
  }
  return { type: "remote" };
}

async function runAntigravityInteraction(
  ai: GoogleGenAI,
  host: ProviderHost,
  request: WireRequest,
  allSystem: string,
): Promise<void> {
  const agentConfig: Interactions.AntigravityAgentConfig = {
    type: "antigravity",
    ...(request.params?.maxTokens !== undefined
      ? { max_total_tokens: String(request.params.maxTokens) }
      : {}),
  };

  const tools = mapInteractionTools(request.tools);
  const input = mapInteractionInput(request.messages);
  const environment = resolveInteractionEnvironment(request.interactionEnvironment);

  const responseStream = await ai.interactions.create(
    {
      api_version: "v1beta",
      agent: request.model,
      agent_config: agentConfig,
      environment,
      input,
      stream: true,
      ...(allSystem.length > 0 ? { system_instruction: allSystem } : {}),
      ...(tools ? { tools } : {}),
    },
    {
      signal: host.signal,
      retries: { strategy: "none" },
    },
  );

  let stopReason = "stop";
  let emittedToolCall = false;
  const pendingCalls = new Map<
    number,
    { id: string; name: string; initialArgs?: Record<string, unknown>; streamedArgs: string }
  >();

  const flushToolCall = async (index: number): Promise<void> => {
    const pending = pendingCalls.get(index);
    if (!pending) {
      return;
    }
    pendingCalls.delete(index);
    const argsJson =
      pending.streamedArgs.length > 0
        ? pending.streamedArgs
        : JSON.stringify(pending.initialArgs ?? {});
    emittedToolCall = true;
    await host.emit({
      payload: {
        type: "tool_call",
        id: pending.id,
        name: pending.name,
        arguments: argsJson,
      },
    });
  };

  for await (const event of responseStream) {
    switch (event.event_type) {
      case "step.start": {
        const step = event.step;
        if (step.type === "function_call") {
          pendingCalls.set(event.index, {
            id: step.id,
            name: step.name,
            initialArgs: step.arguments,
            streamedArgs: "",
          });
        } else if (step.type === "model_output" && step.content) {
          for (const part of step.content) {
            if (part.type === "text" && typeof part.text === "string" && part.text.length > 0) {
              await host.emit({
                payload: {
                  type: "text_chunk",
                  text: part.text,
                },
              });
            }
          }
        }
        break;
      }
      case "step.delta": {
        const delta = event.delta;
        if (delta.type === "text" && typeof delta.text === "string" && delta.text.length > 0) {
          await host.emit({
            payload: {
              type: "text_chunk",
              text: delta.text,
            },
          });
        } else if (
          delta.type === "arguments_delta" &&
          typeof delta.arguments === "string"
        ) {
          const pending = pendingCalls.get(event.index);
          if (pending) {
            pending.streamedArgs += delta.arguments;
          }
        }
        await emitInteractionUsage(host, event.metadata?.total_usage);
        break;
      }
      case "step.stop": {
        await flushToolCall(event.index);
        await emitInteractionUsage(host, event.usage ?? event.step_usage);
        break;
      }
      case "interaction.status_update": {
        await emitInteractionUsage(host, event.usage);
        if (event.status === "failed") {
          host.fail("upstream_provider", "Antigravity interaction failed");
          return;
        }
        if (event.status === "cancelled") {
          host.fail("cancellation", "Antigravity interaction cancelled");
          return;
        }
        break;
      }
      case "interaction.completed": {
        await emitInteractionUsage(host, event.interaction.usage);
        if (event.interaction.status === "failed") {
          host.fail("upstream_provider", "Antigravity interaction failed");
          return;
        }
        if (event.interaction.status === "cancelled") {
          host.fail("cancellation", "Antigravity interaction cancelled");
          return;
        }
        if (event.interaction.status === "incomplete") {
          stopReason = "length";
        } else if (event.interaction.status === "requires_action") {
          stopReason = "tool_use";
        }
        break;
      }
      case "error": {
        const errMsg =
          event.error?.message ?? event.error?.code ?? "Antigravity interaction error";
        host.fail("upstream_provider", errMsg);
        return;
      }
      default:
        break;
    }
  }

  for (const index of Array.from(pendingCalls.keys())) {
    await flushToolCall(index);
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

  if (request.model.startsWith("antigravity-")) {
    await runAntigravityInteraction(ai, host, request, allSystem);
    return;
  }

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
