# Data models for 02-official-js-sdk-providers

## Wire contract models

All three official providers serialize `foundation_ai::types::ModelInteraction` and `Option<ModelParams>` into one shared JavaScript Object Notation (JSON) wire payload.

| Type | Fields | Validation and behavior |
| --- | --- | --- |
| `OfficialProviderKind` | `Anthropic`, `OpenAi`, `Gemini` | Maps to lowercase wire string (`"anthropic"`, `"openai"`, `"gemini"`), default vendor hostname, and `ModelProviders` variant |
| `WireRequest` | `provider`, `model`, `base_url`, `api_version`, `system_prompt`, `messages`, `tools`, `tool_choice`, `params` | `model` must be non-empty; `messages` serializes user, system, assistant, tool call, and tool result turns |
| `WireMessage` | Tagged enum: `System`, `User`, `Assistant`, `Tool` | Preserves assistant tool calls and tool result correlation identifiers across all three SDKs |
| `WireTool` | `name`, `description`, `parameters` | Derived from `foundation_ai::types::Tool::function_spec()` |
| `WireToolChoice` | `Auto`, `None`, `Required`, `Function { name }` | Translates cleanly to Anthropic `tool_choice`, OpenAI `tool_choice`, and Gemini `toolConfig` |
| `WireParams` | `max_tokens`, `temperature`, `top_p`, `stop_sequences` | Optional generation controls mapped from `ModelParams` |

## Rust provider configuration models

Each official vendor exposes a dedicated typed configuration struct that implements `foundation_ai::types::AuthProvider`.

| Config type | Default host | Default base URL | Allowed `AuthModeKind` values |
| --- | --- | --- | --- |
| `AnthropicJsConfig` | `api.anthropic.com` | `https://api.anthropic.com` | `ApiKey`, `BearerToken` |
| `OpenAiJsConfig` | `api.openai.com` | `https://api.openai.com/v1` | `ApiKey`, `BearerToken` |
| `GeminiJsConfig` | `generativelanguage.googleapis.com` | `https://generativelanguage.googleapis.com` | `ApiKey`, `BearerToken`, `CloudCredentials` |

### Security and permission invariants

1. Every config carries an explicit `AuthMode` and never reads operating system (OS) environment variables or local command line interface (CLI) credential stores.
2. `Debug` formatting on every config redacts all secret credential fields via `AuthMode`'s redacted `Debug` implementation.
3. Default `PermissionProfile` allows only the vendor's canonical Hypertext Transfer Protocol Secure (HTTPS) host on port `443`.
4. Overriding `base_url` with a loopback `http://127.0.0.1:<port>` or `http://localhost:<port>` endpoint requires explicit `allow_loopback_http: true` opt-in for local tests and binds only that exact port.
5. Overriding `base_url` with a custom HTTPS endpoint restricts the allowlist to that single validated canonical host and port.

## Rust provider and model aggregates

| Type | Traits implemented | Responsibilities |
| --- | --- | --- |
| `AnthropicJsProvider` | `ModelProvider`, `RoutableProvider` | Registers `"anthropic"` in `JsProviderRuntime`, serves `claude-*` models, and creates `AnthropicJsModel` handles |
| `OpenAiJsProvider` | `ModelProvider`, `RoutableProvider` | Registers `"openai"` in `JsProviderRuntime`, serves `gpt-*`, `o1*`, `o3*`, `o4*` models, and creates `OpenAiJsModel` handles |
| `GeminiJsProvider` | `ModelProvider`, `RoutableProvider` | Registers `"gemini"` in `JsProviderRuntime`, serves `gemini-*` models, and creates `GeminiJsModel` handles |
| `AnthropicJsModel` / `OpenAiJsModel` / `GeminiJsModel` | `Model` (`spec`, `tool_formatter`, `descriptor`, `costing`, `generate`, `generate_async`, `stream`) | Converts `ModelInteraction` into `WireRequest`, launches isolated executions, and streams `ModelStreamBox` |
| `JsProviderRouterExt` | Extension trait on `ProviderRouterBuilder` | Adds `.with_js_provider(...)` and `register_js_provider(...)` one-line registration helpers |

## Error mapping

| `StructuredError` category | `GenerationError` mapping | Retryable |
| --- | --- | --- |
| `Authentication` | `GenerationError::Backend` with redacted summary | `false` |
| `RateLimit` | `GenerationError::Backend` preserving `retry_after_ms` | `true` |
| `PermissionDenial` | `GenerationError::Backend` with redacted summary | `false` |
| `InvalidRequest` / `UnknownProvider` | `GenerationError::Generic` | `false` |
| `NetworkTransport` / `UpstreamProvider` / `Timeout` | `GenerationError::Backend` | `true` |
| `AdapterRuntime` / `ResourceLimit` / `Cancellation` | `GenerationError::Backend` | `false` |
