# Plan for 05-auth-compliance-and-router-presets

## Scope

This plan specifies the unified authentication compliance preflight validator and three-layer router presets for [the compliance and router presets feature](../../../features/05-auth-compliance-and-router-presets.md).

- **Affected crates**:
  - `backends/foundation_ai` (`src/backends/compliance.rs`, `src/backends/mod.rs`)
  - `backends/foundation_ai_js_providers` (`src/routing.rs`, `src/lib.rs`, `tests/compliance_router_*.rs`)
- **Option A boundary**: `foundation_ai` owns shared compliance validation and protocol routing (`ProtocolRouterBuilder`), while `foundation_ai_js_providers` owns three-layer composition (`MultiLayerRouterBuilder`) without circular dependencies.
- **Cross-target support**: Both modules compile on native hosts and WebAssembly (`wasm32-unknown-unknown --no-default-features`).

## Models and research

- Data models follow [the compliance and routing data models](../../data-models/05-auth-compliance-and-router-presets.md).
- Architecture decisions follow [the approved compliance and routing research note](../../../research/01-compliance-and-routing.md).

## Code layout

| File path | Responsibility |
| --- | --- |
| `backends/foundation_ai/src/backends/compliance.rs` | `ProviderLayer`, `ComplianceAuthKind`, `ComplianceAuthDescriptor`, `CompliancePolicy`, `ComplianceError`, `PreflightVerdict`, `ComplianceAuditReport`, `AuthPreflightValidator`, `ProtocolRouterPreset`, `ProtocolRouterBuilder`, `BuiltProtocolRouter` |
| `backends/foundation_ai/src/backends/mod.rs` | Exports `pub mod compliance;` |
| `backends/foundation_ai_js_providers/src/routing.rs` | `JsRouterPreset`, `MultiLayerRouterBuilder`, `BuiltMultiLayerRouter`, `descriptor_from_js_auth` |
| `backends/foundation_ai_js_providers/src/lib.rs` | Exports `pub mod routing;` and re-exports multi-layer routing types |
| `backends/foundation_ai_js_providers/tests/compliance_router_acceptance.rs` | Executable specification for all 8 Story 05 scenarios |
| `backends/foundation_ai_js_providers/tests/compliance_router_units.rs` | `proptest` property tests covering auth matrix, forbidden CLI paths, secret-free errors, and fail-closed router builds |
| `backends/foundation_ai_js_providers/tests/compliance_router_e2e.rs` | Real three-layer end-to-end proof combining embedded V8 official JavaScript (JS) Software Development Kits (SDKs), real `python3` Agent Client Protocol (ACP) `stdio` harness, and real loopback Hypertext Transfer Protocol (HTTP) and Server-Sent Events (SSE) Agent2Agent (A2A) server inside one `ProviderRouter` |

## Executable specification

```text
acceptance-source: backends/foundation_ai_js_providers/tests/compliance_router_acceptance.rs
acceptance-package: foundation_ai_js_providers
acceptance-target: compliance_router_acceptance
```

| Scenario | Rust test |
| --- | --- |
| Explicit authentication preflight approves valid credentials across all three layers | `compliance_router_host::explicit_authentication_preflight_approves_valid_credentials_across_all_three_layers` |
| Missing or empty authentication fails preflight before registration | `compliance_router_host::missing_or_empty_authentication_fails_preflight_before_registration` |
| Local CLI credential store and keychain origins reject with forbidden origin error | `compliance_router_host::local_cli_credential_store_and_keychain_origins_reject_with_forbidden_origin_error` |
| Mismatched provider layer and authentication kind reject during preflight | `compliance_router_host::mismatched_provider_layer_and_authentication_kind_reject_during_preflight` |
| Unauthenticated remote agent execution rejects while public discovery requires opt-in | `compliance_router_host::unauthenticated_remote_agent_execution_rejects_while_public_discovery_requires_opt_in` |
| Compliance validation errors redact all secret values | `compliance_router_host::compliance_validation_errors_redact_all_secret_values` |
| Protocol router builder registers validated ACP and A2A providers fail closed | `compliance_router_host::protocol_router_builder_registers_validated_acp_and_a2a_providers_fail_closed` |
| Multi-layer router builder enforces preset coverage and routes across all three layers | `compliance_router_host::multi_layer_router_builder_enforces_preset_coverage_and_routes_across_all_three_layers` |

## Owner approval

- **Decision**: Approved by owner (`"just finish them all, dont wait for my approval, its all approved"`, session `bf40b5cc-a465-4b0e-be36-168790bad0d7`).
