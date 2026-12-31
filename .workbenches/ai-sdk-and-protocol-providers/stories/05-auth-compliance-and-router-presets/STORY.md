---
status: completed
completed: 2026-12-31
---

# Enforce authentication compliance and three-layer router presets

## Product goals

- [North star](../../GOAL.md#north-star)
- [What we want](../../GOAL.md#what-we-want)
- [Hard compliance rules](../../GOAL.md#hard-compliance-rules)

## Context

`foundation_ai` runs three distinct provider layers under one routing interface.
The first layer executes official vendor JavaScript (JS) Software Development Kits (SDKs) in `foundation_ai_js_providers`.
The second layer drives external Command Line Interface (CLI) coding harnesses over the Agent Client Protocol (ACP).
The third layer delegates remote work to agents speaking the Agent2Agent (A2A) protocol.
The owner confirmed Option A: keep `foundation_ai_js_providers` separate from `foundation_ai` and provide effortless three-layer router presets.
Story 05 has no visual User Interface (UI) and requires no `design/` directory.

## Rust runtime

Valtron

## Owner's outcome

As an Artificial Intelligence (AI) platform developer, I want one unified authentication compliance preflight validator and ergonomic router presets across all three layers.
I can then enforce explicit authentication, block local CLI credential store scraping, redact secrets from every error, and route requests through one `ProviderRouter`.

## Start

A caller configures explicit credentials for official JS SDK providers, pure-Rust ACP harnesses, and pure-Rust A2A remote agents.
The caller passes those providers to `ProtocolRouterBuilder` or `MultiLayerRouterBuilder` with a `CompliancePolicy` and preset selection.

## Behaviours

- B1: `AuthPreflightValidator` validates `ComplianceAuthDescriptor` values across `JsSdk`, `AcpHarness`, and `A2aRemoteAgent` before execution or registration.
- B2: Preflight validation rejects missing authentication and empty secret credentials fail-closed.
- B3: Preflight validation blocks local CLI credential store files and Operating System (OS) keychain paths (`.claude`, `.codex`, `.gemini`, `keychain`, `credentials.json`).
- B4: Preflight validation rejects any authentication kind that does not belong to the declared `ProviderLayer`.
- B5: Unauthenticated A2A mode (`A2aAuthMode::None`) fails for execution and routing, and passes discovery only with explicit public discovery opt-in.
- B6: `ComplianceError` and message sanitization never leak raw Application Programming Interface (API) keys or bearer tokens in `Display` or `Debug` output.
- B7: `ProtocolRouterBuilder` in `foundation_ai` registers validated `AcpProvider` and `A2aProvider` instances fail-closed into `ProviderRouter`.
- B8: `MultiLayerRouterBuilder` in `foundation_ai_js_providers` wires official JS SDKs, ACP harnesses, and A2A remote agents into one `ProviderRouter` and verifies `JsRouterPreset` coverage.

## Examples

### Example: Build a compliant three-layer router and route to every layer

I configure Anthropic and OpenAI JS SDK providers, a local ACP harness, and a remote A2A agent with explicit credentials.
I register all three layers into `MultiLayerRouterBuilder::full_three_layer()` and call `build()`.
The builder approves all three layers with zero CLI token extraction and returns one `ProviderRouter`.

#### Narratives

1. I register official JS SDK providers, an ACP harness provider, and a remote A2A agent provider on `MultiLayerRouterBuilder`.
2. I call `preflight_audit()` and confirm every provider receives `PreflightVerdict::Approved`.
3. I call `build()` to obtain `BuiltMultiLayerRouter` containing one `ProviderRouter` and its `ComplianceAuditReport`.
4. I resolve and stream models from all three layers through that single `ProviderRouter`.

#### Activities

- Audit compliance: Validate explicit authentication and zero CLI credential scraping across all layers.
- Route requests: Resolve and stream models across JS SDK, ACP, and A2A layers from one router.

### Example: Reject forbidden CLI credential store origins and missing authentication fail-closed

I attempt to register a provider with a credential origin referencing `~/.claude/.credentials.json` or with missing authentication.
`AuthPreflightValidator` rejects the provider before router construction and omits every secret from the returned error.

#### Narratives

1. I stage an ACP or JS SDK provider whose credential metadata references a local CLI credential file or keychain.
2. `AuthPreflightValidator` returns `ComplianceError::ForbiddenCredentialOrigin` with only the matched policy marker.
3. I attempt to build a `MultiLayerRouterBuilder` with an unconfigured provider or an incomplete preset.
4. `build()` fails closed without constructing a partial `ProviderRouter`.

#### Activities

- Block scraping: Reject local CLI credential stores and OS keychains before execution.
- Fail closed: Refuse router creation whenever any provider or preset requirement fails.

## Entities and aggregates

- **Compliance policy**: Holds configurable bounds, forbidden credential markers, and mode flags with documented defaults.
- **Compliance auth descriptor**: Holds non-secret metadata for one provider layer and authentication mode.
- **Auth preflight validator**: Evaluates descriptors against the compliance policy and emits `PreflightVerdict` or `ComplianceError`.
- **Protocol router builder**: Wires validated ACP and A2A providers into `ProviderRouter` inside `foundation_ai`.
- **Multi-layer router builder**: Wires validated JS SDK, ACP, and A2A providers into one `ProviderRouter` inside `foundation_ai_js_providers`.

## End

Every router build across all three provider layers enforces explicit authentication, guarantees zero CLI token extraction, redacts secrets on error, and routes streaming models cleanly.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | research-approval | during-writing | Research note carries owner approval and matching body hash. |
| 02 | 02-docs | after-writing | Every local link resolves and every fence balances. |
| 03 | 03-scenario-parity | after-story | Every Gherkin scenario maps cleanly to `compliance_router_acceptance.rs`. |

## Authority and boundaries

- This story owns `backends/foundation_ai/src/backends/compliance.rs`, `backends/foundation_ai_js_providers/src/routing.rs`, and `backends/foundation_ai_js_providers/tests/compliance_router_*.rs`.
- This story does not modify Story 01 through Story 04 workbench records or provider transport implementations.
- Story 05 has no visual User Interface (UI) and requires no `design/` directory.
