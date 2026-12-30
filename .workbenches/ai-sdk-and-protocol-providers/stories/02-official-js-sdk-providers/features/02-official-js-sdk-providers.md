# Official JavaScript vendor SDK providers

## Feature overview

This feature defines executable behavior for official Anthropic, OpenAI, and Google Gemini providers running inside the isolated JavaScript (JS) provider runtime.
All three providers share one host-agnostic TypeScript (TS) adapter package backed by the official vendor Software Development Kits (SDKs).
Each provider enforces explicit authentication modes, strict per-provider host isolation, secret redaction, and parity across native hosts and edge workers.

## Domain laws

- **Law L1 (Official streaming output)**: Each official provider streams incremental text chunks, assembled tool calls, token usage updates, and a terminal completion event in contiguous order.
- **Law L2 (Vendor error mapping)**: Each official provider maps unauthorized responses to authentication errors and throttled responses to rate limit errors with positive whole-millisecond retry delays.
- **Law L3 (Per-provider host isolation)**: Each official provider permits outbound requests only to its own declared vendor host and rejects undeclared hosts with permission denial.
- **Law L4 (Secret redaction)**: Official provider errors, diagnostic logs, and stream events never expose explicit credentials.
- **Law L5 (Cross-environment parity)**: Native hosts and edge workers produce matching event sequences and structured error categories for all three official providers.

## Scenarios

```gherkin
Feature: Official JavaScript vendor SDK providers

  Scenario: Anthropic provider streams text chunks and usage updates
    Given an Anthropic provider configured with an explicit authentication key
    When a caller streams a text generation request through the Anthropic provider
    Then the runtime delivers ordered Anthropic text chunks, usage updates, and completion

  Scenario: Anthropic provider emits tool call events from streaming output
    Given an Anthropic provider configured with a weather tool declaration
    When a caller streams a tool request through the Anthropic provider
    Then the runtime delivers an Anthropic tool call event with parsed arguments and completion

  Scenario: Anthropic provider maps authentication error and rate limit with retry delay
    Given an Anthropic provider facing unauthorized and rate limited vendor responses
    When a caller executes Anthropic requests that trigger authentication and rate limit failures
    Then the runtime maps authentication and rate limit errors with positive retry delay

  Scenario: OpenAI provider streams text chunks and usage updates
    Given an OpenAI provider configured with an explicit authentication key
    When a caller streams a text generation request through the OpenAI provider
    Then the runtime delivers ordered OpenAI text chunks, usage updates, and completion

  Scenario: OpenAI provider emits tool call events from streaming output
    Given an OpenAI provider configured with a weather tool declaration
    When a caller streams a tool request through the OpenAI provider
    Then the runtime delivers an OpenAI tool call event with parsed arguments and completion

  Scenario: OpenAI provider maps authentication error and rate limit with retry delay
    Given an OpenAI provider facing unauthorized and rate limited vendor responses
    When a caller executes OpenAI requests that trigger authentication and rate limit failures
    Then the runtime maps authentication and rate limit errors with positive retry delay

  Scenario: Gemini provider streams text chunks and usage updates
    Given a Gemini provider configured with an explicit authentication key
    When a caller streams a text generation request through the Gemini provider
    Then the runtime delivers ordered Gemini text chunks, usage updates, and completion

  Scenario: Gemini provider emits tool call events from streaming output
    Given a Gemini provider configured with a weather tool declaration
    When a caller streams a tool request through the Gemini provider
    Then the runtime delivers a Gemini tool call event with parsed arguments and completion

  Scenario: Gemini provider maps authentication error and rate limit with retry delay
    Given a Gemini provider facing unauthorized and rate limited vendor responses
    When a caller executes Gemini requests that trigger authentication and rate limit failures
    Then the runtime maps authentication and rate limit errors with positive retry delay

  Scenario: Each provider isolates outbound access to its declared host
    Given separate Anthropic, OpenAI, and Gemini providers registered in one runtime
    When an Anthropic execution targets an undeclared OpenAI host
    Then the runtime rejects the cross-provider request with permission denial

  Scenario: Official provider failures redact explicit secrets from errors and logs
    Given an official provider configured with an explicit secret credential
    When the vendor rejects the request and echoes secret text in error output
    Then the runtime redacts the secret from every error message and diagnostic log

  Scenario: Native host and edge worker deliver matching official provider outcomes
    Given identical official provider requests prepared for native host and edge worker
    When both environments stream responses across Anthropic, OpenAI, and Gemini
    Then both environments deliver matching event types and structured error categories
```
