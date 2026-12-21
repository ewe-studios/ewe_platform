const model = "pair-fixture";
const encoder = new TextEncoder();

function failure(status, message) {
  return Response.json({ error: { message } }, {
    status,
    headers: { "Cache-Control": "no-store" },
  });
}

async function acceptsKey(request, key) {
  const supplied = request.headers.get("Authorization") ?? "";
  const [provided, expected] = await Promise.all([
    crypto.subtle.digest("SHA-256", encoder.encode(supplied)),
    crypto.subtle.digest("SHA-256", encoder.encode(`Bearer ${key}`)),
  ]);
  return crypto.subtle.timingSafeEqual(provided, expected);
}

async function readInput(request, limit) {
  if (!request.body) {
    return failure(400, "Send a JSON request.");
  }

  const reader = request.body.getReader();
  const decoder = new TextDecoder("utf-8", { fatal: true });
  let size = 0;
  let text = "";
  try {
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      size += value.byteLength;
      if (size > limit) {
        await reader.cancel();
        return failure(413, "The request exceeds the fixture limit.");
      }
      text += decoder.decode(value, { stream: true });
    }
    return JSON.parse(text + decoder.decode());
  } catch {
    return failure(400, "Send a complete JSON request.");
  } finally {
    reader.releaseLock();
  }
}

function matchesFixtureHistory(messages, side, reply) {
  if (!Array.isArray(messages)) return false;
  const otherPrefix = side === "a" ? "paired-owner-b-" : "paired-owner-a-";
  if (messages.some((message) => typeof message?.content !== "string"
    || message.content.includes(otherPrefix))) {
    return false;
  }

  const firstPrompt = { role: "user", content: `paired-owner-${side}-first` };
  const history = messages.filter((message) => message.role !== "system");
  const permitted = [[firstPrompt]];
  if (side === "a") {
    permitted.push([
      firstPrompt,
      { role: "assistant", content: reply },
      { role: "user", content: "paired-owner-a-second" },
    ]);
  }
  return permitted.some((turns) => turns.length === history.length
    && turns.every((turn, index) => {
      const received = history[index];
      return received.role === turn.role && received.content === turn.content;
    }));
}

function streamReply(text) {
  const firstSpace = text.indexOf(" ");
  const parts = firstSpace < 0 ? [text] : [text.slice(0, firstSpace), text.slice(firstSpace)];
  const frame = (delta, finishReason) => `data: ${JSON.stringify({
    id: "pair-fixture-reply",
    object: "chat.completion.chunk",
    created: 0,
    model,
    choices: [{ index: 0, delta, finish_reason: finishReason }],
  })}\n\n`;
  const events = [
    ...parts.map((content) => frame({ content }, null)),
    frame({}, "stop"),
    "data: [DONE]\n\n",
  ];
  let index = 0;
  const body = new ReadableStream({
    pull(controller) {
      if (index === events.length) {
        controller.close();
      } else {
        controller.enqueue(encoder.encode(events[index++]));
      }
    },
  });
  return new Response(body, {
    headers: { "Content-Type": "text/event-stream", "Cache-Control": "no-store" },
  });
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (url.pathname !== "/v1/chat/completions" || url.search) {
      return failure(404, "The fixture route does not exist.");
    }
    if (request.method !== "POST") {
      return failure(405, "Use POST for model requests.");
    }

    const side = env.PAIR_MODEL_SIDE;
    const key = env.PAIR_MODEL_KEY;
    const reply = env.PAIR_MODEL_REPLY;
    const limit = Number(env.PAIR_MODEL_REQUEST_MAX_BYTES);
    if ((side !== "a" && side !== "b")
      || !/^[a-f0-9]{64}$/.test(key ?? "")
      || typeof reply !== "string"
      || reply.length === 0
      || !Number.isSafeInteger(limit)
      || limit <= 0) {
      return failure(503, "The fixture configuration is incomplete.");
    }
    if (!(await acceptsKey(request, key))) {
      return failure(401, "The fixture credential is invalid.");
    }

    const body = await readInput(request, limit);
    if (body instanceof Response) return body;
    if (body?.model !== model) {
      return failure(400, "Select the pair-fixture model.");
    }
    if (!matchesFixtureHistory(body.messages, side, reply)) {
      return failure(409, "The fixture prompt history does not match.");
    }
    if (body.stream === true) return streamReply(reply);
    return Response.json({
      id: "pair-fixture-reply",
      object: "chat.completion",
      created: 0,
      model,
      choices: [{ index: 0, message: { role: "assistant", content: reply }, finish_reason: "stop" }],
    }, { headers: { "Cache-Control": "no-store" } });
  },
};
