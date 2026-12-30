/**
 * Official OpenAI SDK adapter using `openai`.
 *
 * Streams text chunks, assembled tool calls, usage updates, and completion
 * events through the host-mediated guarded fetch bridge.
 */

import OpenAI from "openai";
import type {
  ChatCompletionCreateParamsStreaming,
  ChatCompletionMessageParam,
  ChatCompletionTool,
  ChatCompletionToolChoiceOption,
} from "openai/resources/chat/completions";

import {
  type FetchMetadataTracker,
  type ProviderHost,
  type WireMessage,
  type WireRequest,
  type WireTool,
  type WireToolChoice,
  wrapTrackedFetch,
} from "./protocol.js";

function mapOpenAiMessages(
  systemPrompt: string | undefined,
  messages: WireMessage[],
): ChatCompletionMessageParam[] {
  const mapped: ChatCompletionMessageParam[] = [];
  if (systemPrompt && systemPrompt.length > 0) {
    mapped.push({ role: "system", content: systemPrompt });
  }

  for (const msg of messages) {
    if (msg.role === "system") {
      mapped.push({ role: "system", content: msg.content });
      continue;
    }
    if (msg.role === "user") {
      mapped.push({ role: "user", content: msg.content });
      continue;
    }
    if (msg.role === "assistant") {
      mapped.push({
        role: "assistant",
        content: msg.content ?? null,
        ...(msg.toolCalls && msg.toolCalls.length > 0
          ? {
              tool_calls: msg.toolCalls.map((call) => ({
                id: call.id,
                type: "function" as const,
                function: {
                  name: call.name,
                  arguments: call.arguments,
                },
              })),
            }
          : {}),
      });
      continue;
    }
    if (msg.role === "tool") {
      mapped.push({
        role: "tool",
        tool_call_id: msg.toolCallId,
        content: msg.content,
      });
    }
  }

  return mapped;
}

function mapOpenAiTools(tools: WireTool[] | undefined): ChatCompletionTool[] | undefined {
  if (!tools || tools.length === 0) {
    return undefined;
  }
  return tools.map((tool) => ({
    type: "function",
    function: {
      name: tool.name,
      description: tool.description,
      parameters: tool.parameters,
    },
  }));
}

function mapOpenAiToolChoice(
  choice: WireToolChoice | undefined,
): ChatCompletionToolChoiceOption | undefined {
  if (!choice) {
    return undefined;
  }
  switch (choice.kind) {
    case "auto":
      return "auto";
    case "none":
      return "none";
    case "required":
      return "required";
    case "function":
      return {
        type: "function",
        function: { name: choice.name },
      };
  }
}

function normalizeFinishReason(raw: string | null | undefined): string {
  switch (raw) {
    case "stop":
      return "stop";
    case "length":
      return "length";
    case "tool_calls":
    case "function_call":
      return "tool_use";
    default:
      return raw && raw.length > 0 ? raw : "stop";
  }
}

interface PendingOpenAiToolCall {
  id: string;
  name: string;
  arguments: string;
}

export async function runOpenAiRequest(
  host: ProviderHost,
  request: WireRequest,
  tracker: FetchMetadataTracker,
): Promise<void> {
  let apiKey: string;
  if (host.auth.mode === "api_key") {
    apiKey = host.auth.key;
  } else if (host.auth.mode === "bearer_token") {
    apiKey = host.auth.token;
  } else {
    host.fail("authentication", "OpenAI SDK requires api_key or bearer_token authentication");
    return;
  }

  const client = new OpenAI({
    apiKey,
    baseURL: request.baseUrl ?? "https://api.openai.com/v1",
    fetch: wrapTrackedFetch(host.fetch, tracker),
    maxRetries: 0,
    dangerouslyAllowBrowser: true,
  });

  const params: ChatCompletionCreateParamsStreaming = {
    model: request.model,
    messages: mapOpenAiMessages(request.systemPrompt, request.messages),
    stream: true,
    stream_options: { include_usage: true },
    ...(request.params?.maxTokens !== undefined
      ? { max_tokens: request.params.maxTokens }
      : {}),
    ...(request.params?.temperature !== undefined
      ? { temperature: request.params.temperature }
      : {}),
    ...(request.params?.topP !== undefined ? { top_p: request.params.topP } : {}),
    ...(request.params?.stopSequences && request.params.stopSequences.length > 0
      ? { stop: request.params.stopSequences }
      : {}),
  };

  const tools = mapOpenAiTools(request.tools);
  if (tools) {
    params.tools = tools;
    const toolChoice = mapOpenAiToolChoice(request.toolChoice);
    if (toolChoice) {
      params.tool_choice = toolChoice;
    }
  }

  const stream = await client.chat.completions.create(params, {
    signal: host.signal,
  });

  const pendingTools = new Map<number, PendingOpenAiToolCall>();
  let stopReason = "stop";

  for await (const chunk of stream) {
    const choice = chunk.choices?.[0];
    if (choice) {
      const delta = choice.delta;
      if (delta?.content && delta.content.length > 0) {
        await host.emit({
          payload: {
            type: "text_chunk",
            text: delta.content,
          },
        });
      }

      if (delta?.tool_calls) {
        for (const tc of delta.tool_calls) {
          const idx = tc.index ?? 0;
          const existing = pendingTools.get(idx) ?? {
            id: tc.id ?? `call_${idx}`,
            name: "",
            arguments: "",
          };
          if (tc.id) {
            existing.id = tc.id;
          }
          if (tc.function?.name) {
            existing.name += tc.function.name;
          }
          if (tc.function?.arguments) {
            existing.arguments += tc.function.arguments;
          }
          pendingTools.set(idx, existing);
        }
      }

      if (choice.finish_reason) {
        stopReason = normalizeFinishReason(choice.finish_reason);
      }
    }

    if (chunk.usage) {
      const inputTokens = chunk.usage.prompt_tokens ?? 0;
      const outputTokens = chunk.usage.completion_tokens ?? 0;
      const totalTokens = chunk.usage.total_tokens ?? inputTokens + outputTokens;
      await host.emit({
        payload: {
          type: "usage_update",
          input_tokens: inputTokens,
          output_tokens: outputTokens,
          total_tokens: totalTokens,
        },
      });
    }
  }

  const orderedIndices = [...pendingTools.keys()].sort((a, b) => a - b);
  for (const idx of orderedIndices) {
    const call = pendingTools.get(idx);
    if (!call) {
      continue;
    }
    await host.emit({
      payload: {
        type: "tool_call",
        id: call.id,
        name: call.name,
        arguments: call.arguments.length > 0 ? call.arguments : "{}",
      },
    });
  }

  await host.emit({
    payload: {
      type: "completion",
      stop_reason: stopReason,
    },
  });
}
