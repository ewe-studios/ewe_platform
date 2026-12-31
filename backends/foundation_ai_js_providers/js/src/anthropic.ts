/**
 * Official Anthropic SDK adapter using `@anthropic-ai/sdk`.
 *
 * Streams text chunks, tool calls, usage updates, and completion events
 * incrementally through the host-mediated guarded fetch bridge.
 */

import Anthropic from "@anthropic-ai/sdk";
import type {
  MessageCreateParamsStreaming,
  MessageParam,
  Tool,
  ToolChoice,
  ContentBlockParam,
} from "@anthropic-ai/sdk/resources/messages";

import {
  type FetchMetadataTracker,
  type ProviderHost,
  type WireMessage,
  type WireRequest,
  type WireTool,
  type WireToolChoice,
  wrapTrackedFetch,
} from "./protocol.js";

function mapAnthropicMessages(messages: WireMessage[]): {
  systemParts: string[];
  mapped: MessageParam[];
} {
  const systemParts: string[] = [];
  const mapped: MessageParam[] = [];

  for (const msg of messages) {
    if (msg.role === "system") {
      if (msg.content.length > 0) {
        systemParts.push(msg.content);
      }
      continue;
    }

    if (msg.role === "user") {
      mapped.push({
        role: "user",
        content: msg.content,
      });
      continue;
    }

    if (msg.role === "assistant") {
      const blocks: ContentBlockParam[] = [];
      if (msg.content && msg.content.length > 0) {
        blocks.push({ type: "text", text: msg.content });
      }
      if (msg.toolCalls) {
        for (const call of msg.toolCalls) {
          let parsedInput: Record<string, unknown> = {};
          try {
            const parsed = JSON.parse(call.arguments);
            if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) {
              parsedInput = parsed as Record<string, unknown>;
            }
          } catch {
            parsedInput = {};
          }
          blocks.push({
            type: "tool_use",
            id: call.id,
            name: call.name,
            input: parsedInput,
          });
        }
      }
      if (blocks.length > 0) {
        mapped.push({ role: "assistant", content: blocks });
      }
      continue;
    }

    if (msg.role === "tool") {
      mapped.push({
        role: "user",
        content: [
          {
            type: "tool_result",
            tool_use_id: msg.toolCallId,
            content: msg.content,
            is_error: msg.isError ?? false,
          },
        ],
      });
    }
  }

  return { systemParts, mapped };
}

function mapAnthropicTools(tools: WireTool[] | undefined): Tool[] | undefined {
  if (!tools || tools.length === 0) {
    return undefined;
  }
  return tools.map((tool) => {
    const schema = tool.parameters ?? {};
    const properties =
      typeof schema.properties === "object" && schema.properties !== null
        ? (schema.properties as Record<string, unknown>)
        : {};
    const required = Array.isArray(schema.required)
      ? schema.required.filter((item): item is string => typeof item === "string")
      : undefined;

    return {
      name: tool.name,
      description: tool.description,
      input_schema: {
        type: "object",
        properties,
        ...(required && required.length > 0 ? { required } : {}),
      },
    };
  });
}

function mapAnthropicToolChoice(choice: WireToolChoice | undefined): ToolChoice | undefined {
  if (!choice) {
    return undefined;
  }
  switch (choice.kind) {
    case "auto":
      return { type: "auto" };
    case "none":
      return { type: "none" };
    case "required":
      return { type: "any" };
    case "function":
      return { type: "tool", name: choice.name };
  }
}

function normalizeStopReason(raw: string | null | undefined): string {
  switch (raw) {
    case "end_turn":
    case "stop_sequence":
      return "stop";
    case "max_tokens":
      return "length";
    case "tool_use":
      return "tool_use";
    default:
      return raw && raw.length > 0 ? raw : "stop";
  }
}

interface PendingToolBlock {
  id: string;
  name: string;
  jsonFragments: string[];
}

export async function runAnthropicRequest(
  host: ProviderHost,
  request: WireRequest,
  tracker: FetchMetadataTracker,
): Promise<void> {
  const clientOptions: ConstructorParameters<typeof Anthropic>[0] = {
    baseURL: request.baseUrl ?? "https://api.anthropic.com",
    fetch: wrapTrackedFetch(host.fetch, tracker),
    maxRetries: 0,
    dangerouslyAllowBrowser: true,
  };

  if (host.auth.mode === "api_key") {
    clientOptions.apiKey = host.auth.key;
  } else if (host.auth.mode === "bearer_token") {
    clientOptions.authToken = host.auth.token;
    clientOptions.apiKey = null;
  } else {
    host.fail("authentication", "Anthropic SDK requires api_key or bearer_token authentication");
    return;
  }

  const client = new Anthropic(clientOptions);
  const { systemParts, mapped } = mapAnthropicMessages(request.messages);
  const allSystem = [
    ...(request.systemPrompt ? [request.systemPrompt] : []),
    ...systemParts,
  ].join("\n\n");

  const params: MessageCreateParamsStreaming = {
    model: request.model,
    max_tokens: request.params?.maxTokens ?? 1024,
    messages: mapped,
    stream: true,
    ...(allSystem.length > 0 ? { system: allSystem } : {}),
    ...(request.params?.temperature !== undefined
      ? { temperature: request.params.temperature }
      : {}),
    ...(request.params?.topP !== undefined ? { top_p: request.params.topP } : {}),
    ...(request.params?.stopSequences && request.params.stopSequences.length > 0
      ? { stop_sequences: request.params.stopSequences }
      : {}),
  };

  const tools = mapAnthropicTools(request.tools);
  if (tools) {
    params.tools = tools;
    const toolChoice = mapAnthropicToolChoice(request.toolChoice);
    if (toolChoice) {
      params.tool_choice = toolChoice;
    }
  }

  const stream = await client.messages.create(params, {
    signal: host.signal,
  });

  const pendingTools = new Map<number, PendingToolBlock>();
  let inputTokens = 0;
  let outputTokens = 0;
  let stopReason = "stop";
  let emittedUsage = false;

  for await (const event of stream) {
    if (event.type === "message_start") {
      inputTokens = event.message.usage?.input_tokens ?? inputTokens;
      outputTokens = event.message.usage?.output_tokens ?? outputTokens;
      continue;
    }

    if (event.type === "content_block_start") {
      if (event.content_block.type === "tool_use") {
        const initialInput =
          event.content_block.input &&
          typeof event.content_block.input === "object" &&
          Object.keys(event.content_block.input).length > 0
            ? [JSON.stringify(event.content_block.input)]
            : [];
        pendingTools.set(event.index, {
          id: event.content_block.id,
          name: event.content_block.name,
          jsonFragments: initialInput,
        });
      }
      continue;
    }

    if (event.type === "content_block_delta") {
      if (event.delta.type === "text_delta" && event.delta.text.length > 0) {
        await host.emit({
          payload: {
            type: "text_chunk",
            text: event.delta.text,
          },
        });
      } else if (event.delta.type === "input_json_delta") {
        const block = pendingTools.get(event.index);
        if (block) {
          block.jsonFragments.push(event.delta.partial_json);
        }
      }
      continue;
    }

    if (event.type === "content_block_stop") {
      const block = pendingTools.get(event.index);
      if (block) {
        pendingTools.delete(event.index);
        const args = block.jsonFragments.length > 0 ? block.jsonFragments.join("") : "{}";
        await host.emit({
          payload: {
            type: "tool_call",
            id: block.id,
            name: block.name,
            arguments: args,
          },
        });
      }
      continue;
    }

    if (event.type === "message_delta") {
      if (event.delta.stop_reason) {
        stopReason = normalizeStopReason(event.delta.stop_reason);
      }
      if (event.usage) {
        outputTokens = event.usage.output_tokens ?? outputTokens;
        if (typeof event.usage.input_tokens === "number") {
          inputTokens = event.usage.input_tokens;
        }
        await host.emit({
          payload: {
            type: "usage_update",
            input_tokens: inputTokens,
            output_tokens: outputTokens,
            total_tokens: inputTokens + outputTokens,
          },
        });
        emittedUsage = true;
      }
    }
  }

  if (!emittedUsage && (inputTokens > 0 || outputTokens > 0)) {
    await host.emit({
      payload: {
        type: "usage_update",
        input_tokens: inputTokens,
        output_tokens: outputTokens,
        total_tokens: inputTokens + outputTokens,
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
