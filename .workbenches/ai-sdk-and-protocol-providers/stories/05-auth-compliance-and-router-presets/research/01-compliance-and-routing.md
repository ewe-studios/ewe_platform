---
approved: true
approved-by: user
approval-quote: "just finish them all, dont wait for my approval, its all approved"
session-id: bf40b5cc-a465-4b0e-be36-168790bad0d7
content-sha256: 7b15ba9367651987c03eff0f1856322b0c505758174deafd881b94694a10b174
---

# Story 05 authentication compliance and three-layer router presets

## Owner decision

The owner approved all remaining stories with quote `"just finish them all, dont wait for my approval, its all approved"` in session `bf40b5cc-a465-4b0e-be36-168790bad0d7`.
The owner also confirmed Option A: keep `foundation_ai_js_providers` separate from `foundation_ai` and make three-layer routing effortless.

## Dependency architecture (Option A)

- `foundation_ai` stays free of JavaScript (JS) runtime dependencies (`deno_core`, `wasm-bindgen`).
- `foundation_ai::backends::compliance` defines the shared compliance primitives (`ProviderLayer`, `ComplianceAuthKind`, `ComplianceAuthDescriptor`, `CompliancePolicy`, `ComplianceError`, `PreflightVerdict`, `ComplianceAuditReport`, `AuthPreflightValidator`) plus `ProtocolRouterPreset` and `ProtocolRouterBuilder` for Agent Client Protocol (ACP) and Agent2Agent (A2A) providers.
- `foundation_ai_js_providers` depends on `foundation_ai` and exposes `foundation_ai_js_providers::routing` (`JsRouterPreset`, `MultiLayerRouterBuilder`, `BuiltMultiLayerRouter`).
- Callers import `MultiLayerRouterBuilder` from `foundation_ai_js_providers` to register official JS Software Development Kit (SDK) providers, pure-Rust ACP harnesses, and pure-Rust A2A remote agents into one `foundation_ai::ProviderRouter`.

## Compliance and fail-closed guarantees

- **Zero secret retention**: `ComplianceAuthDescriptor` stores only non-secret flags, trimmed lengths, and matched policy marker names. Raw Application Programming Interface (API) keys and bearer tokens never enter `ComplianceAuthDescriptor`, `PreflightVerdict`, or `ComplianceError`.
- **Zero local Command Line Interface (CLI) credential scraping**: `CompliancePolicy` configures forbidden origin markers (`.claude`, `.codex`, `.gemini`, `keychain`, `credentials.json`, `oauth_creds.json`, `auth.json`, `security find-generic-password`, `cli_token_extract`, `secret-tool`, `kwallet`, `credential-manager`) with builder methods and zero hardcoded code-path constants.
- **Layer compatibility**: Each `ProviderLayer` accepts only its matching `ComplianceAuthKind` variants. Mismatched pairs fail with `ComplianceError::LayerAuthMismatch`.
- **Remote A2A execution protection**: `A2aAuthMode::None` fails for execution and router registration, and succeeds only for discovery-only preflight when `allow_unauthenticated_discovery` is explicitly true.
- **Cross-target parity**: Both `compliance.rs` and `routing.rs` compile cleanly on native hosts and WebAssembly (`wasm32-unknown-unknown --no-default-features`).

## Database decision

Story 05 requires no database persistence (`plans/db/` omitted).
Compliance policies, audit reports, and routers operate in memory.
