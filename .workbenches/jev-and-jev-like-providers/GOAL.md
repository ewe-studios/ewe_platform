# jev-and-jev-like-providers

## North star

Callers in `foundation_ai` evaluate application state and optional image assets against typed questions (`noul`, `choice`, `score`, and `box`) through one shared System One decision contract.
They receive strongly typed answers with calibrated probabilities from TypeSafe Artificial Intelligence (AI) Jev, Cloudflare Clef, and Qwen-backed Jev-compatible providers without parsing generated text.

## Context

`backends/foundation_ai` provides `ModelProvider`, `Model`, `ProviderRouter`, and `EmbeddingProvider` for chat generation, tool calls, and embeddings.
System One decision models evaluate an input `state` and optional named image `assets` against a map of typed `questions` in one pass and return structured answers, probabilities, confidence scores, bounding boxes, and token usage.

## What we want

- As a `foundation_ai` caller, I want one typed System One decision interface for `state`, optional image `assets`, and named `questions` (`noul`, `choice`, `score`, `box`).
- As a caller, I want a TypeSafe AI Jev provider (`POST /v1/systemone`) that returns typed answers, probabilities, confidence scores, bounding boxes, and token usage.
- As a caller, I want Cloudflare Workers AI support for Jev-compatible Clef models over Hypertext Transfer Protocol (HTTP) and Workers bindings.
- As a caller, I want support for Qwen-backed Jev-compatible decision models through configurable endpoints or local backends.

## Activities across the stories

- Story 01 defines the shared System One decision contract (`DecisionProvider`, `DecisionModel`, and an object-safe router adapter) and implements the TypeSafe AI Jev provider.
- Later stories add Cloudflare Workers AI Clef (HTTP and binding), Qwen-backed Jev-compatible providers, and platform integration across `agentic_v2`, `foundation_ai_agentrpc`, and `ewe_sandbox`.

## Longer-term wants

None.
