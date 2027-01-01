# Learnings

## Index

- [Dedicated decision traits isolate System One models from chat traits](#dedicated-decision-traits-isolate-system-one-models-from-chat-traits)
- [Linked worktrees require explicit feature flags when llama.cpp submodule is absent](#linked-worktrees-require-explicit-feature-flags-when-llamacpp-submodule-is-absent)
- [Cloudflare Workers AI binding requires typed structs instead of JSON maps](#cloudflare-workers-ai-binding-requires-typed-structs-instead-of-json-maps)

## Dedicated decision traits isolate System One models from chat traits

`ModelProvider` and `Model` in `backends/foundation_ai/src/types/base_types.rs` assume conversational inputs (`ModelInteraction`), sampling controls (`ModelParams`), streaming `Vec<Messages>`, and `ToolFormatter`.
Defining sibling `DecisionProvider`, `DecisionModel`, and `DecisionRouter` traits reuses `AuthProvider`, `ModelId`, `ModelSpec`, `UsageReport`, `ImageContent`, `Ctx`, and `DynNetClient` with zero changes to chat contracts.

## Linked worktrees require explicit feature flags when llama.cpp submodule is absent

Default features on `foundation_ai` enable `llamacpp`, which fails in `infrastructure/llama-bindings/build.rs` when `tools/llama.cpp` is not initialized in a linked worktree.
Running `--no-default-features --features multi` and `--no-default-features --features testing-mock` verifies cloud providers and preserves `foundation_ai_agentrpc_dst` compatibility (issue `#1383`).

## Cloudflare Workers AI binding requires typed structs instead of JSON maps

`serde_wasm_bindgen` converts `serde_json::Value` maps into JavaScript `Map` objects that Workers AI rejects.
Story 02 (`BindingClefProvider`) must serialize a typed `ClefBindingInput` struct rather than untyped JSON maps.
