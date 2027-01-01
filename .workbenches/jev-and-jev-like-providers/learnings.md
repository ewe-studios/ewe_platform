# Learnings

## Index

- [Dedicated decision traits isolate System One models from chat traits](#dedicated-decision-traits-isolate-system-one-models-from-chat-traits)
- [Linked worktrees require explicit feature flags when llama.cpp submodule is absent](#linked-worktrees-require-explicit-feature-flags-when-llamacpp-submodule-is-absent)
- [Cloudflare Workers AI binding requires typed structs instead of JSON maps](#cloudflare-workers-ai-binding-requires-typed-structs-instead-of-json-maps)
- [Upstream TypeSafe SystemOne API v0.7.6 wire contract and live validation](#upstream-typesafe-systemone-api-v076-wire-contract-and-live-validation)
- [Live Qwen GGUF validation exposed three native llamacpp.rs bugs](#live-qwen-gguf-validation-exposed-three-native-llamacpprs-bugs)

## Dedicated decision traits isolate System One models from chat traits

`ModelProvider` and `Model` in `backends/foundation_ai/src/types/base_types.rs` assume conversational inputs (`ModelInteraction`), sampling controls (`ModelParams`), streaming `Vec<Messages>`, and `ToolFormatter`.
Defining sibling `DecisionProvider`, `DecisionModel`, and `DecisionRouter` traits reuses `AuthProvider`, `ModelId`, `ModelSpec`, `UsageReport`, `ImageContent`, `Ctx`, and `DynNetClient` with zero changes to chat contracts.

## Linked worktrees require explicit feature flags when llama.cpp submodule is absent

Default features on `foundation_ai` enable `llamacpp`, which fails in `infrastructure/llama-bindings/build.rs` when `tools/llama.cpp` is not initialized in a linked worktree.
Initializing `tools/llama.cpp` (`--depth 1`) and placing `/opt/homebrew/bin` on `PATH` for `cmake` allows full `--features "multi,llamacpp"` builds on macOS, while `--no-default-features --features testing-mock` preserves `foundation_ai_agentrpc_dst` compatibility (issue `#1383`).

## Cloudflare Workers AI binding requires typed structs instead of JSON maps

`serde_wasm_bindgen` converts `serde_json::Value` maps into JavaScript `Map` objects that Workers AI rejects.
`BindingClefProvider` serializes a typed `ClefBindingInput` struct rather than untyped JSON maps.

## Upstream TypeSafe SystemOne API v0.7.6 wire contract and live validation

Auditing `typesafe-sdk-python` v0.7.6 and verifying live against `https://api.typesafe.ai/v1/systemone` (`jev-1.14.0`) established:
- `Noul` criteria serialize inside `"criteria": { "true", "false" }` (omitted when both are absent), and `NoulAnswer` returns `"noul": f64`.
- `BoxAnswer` returns `"box": { "left", "top", "right", "bottom" }` with nullable `confidence: Option<f64>`.
- Inline image assets serialize as `{"type": "image", "format", "data_base64"}`, default `max_asset_bytes` is 16 MiB, and TypeSafe enforces image dimensions between 280 and 1568 pixels.
- Default model is `"jev-latest"` and `Usage` token fields can be `null`.

## Live Qwen GGUF validation exposed three native llamacpp.rs bugs

Running `live_llamacpp_qwen_gguf_evaluates_noul_choice_and_score` on `qwen2.5-1.5b-instruct-q4_k_m.gguf` exposed and fixed three native `llamacpp.rs` bugs:
- `batch.add_sequence(&tokens, 0, true)` aborted with `GGML_ASSERT(n_tokens_all <= cparams.n_batch)` on prompts longer than `n_batch`; replaced with chunked `decode_prompt_tokens` bounded by `ctx.n_batch()`.
- `sampler.sample(ctx, 0)` read logits from index `0` instead of `-1` (the final evaluated token) in `generate_text` and `stream_next`.
- `LlamaBackendConfig::to_context_params` omitted `with_n_threads_batch(self.n_threads as i32)`.
