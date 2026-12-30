# Data models for 05-auth-compliance-and-router-presets

This document defines the Rust data models under `backends/foundation_ai/src/backends/compliance.rs` and `backends/foundation_ai_js_providers/src/routing.rs` from [the compliance and router presets feature](../../features/05-auth-compliance-and-router-presets.md).
Story 05 uses in-memory compliance and routing models with no database persistence.

## Model inventory

| Model | Purpose | Owner | Related law |
| --- | --- | --- | --- |
| `ProviderLayer`, `ComplianceAuthKind` | Classifies the three provider layers and non-secret authentication kinds | `foundation_ai::backends::compliance` | Law L3 |
| `CompliancePolicy` | Holds configurable bounds, forbidden credential markers, and mode flags | Caller configuration | Law L2, Law L4 |
| `ComplianceAuthDescriptor` | Captures non-secret authentication metadata without retaining secret bytes | Preflight validation | Law L1, Law L2, Law L5 |
| `ComplianceError` | Reports structured validation and routing failures with zero secret values | Compliance layer | Law L5 |
| `PreflightVerdict`, `ComplianceAuditReport` | Records per-provider approvals and zero-CLI-scraping verification | Preflight validation | Law L1 |
| `ProtocolRouterPreset`, `ProtocolRouterBuilder`, `BuiltProtocolRouter` | Wires validated Agent Client Protocol (ACP) and Agent2Agent (A2A) providers into `ProviderRouter` | `foundation_ai::backends::compliance` | Law L1, Law L6 |
| `JsRouterPreset`, `MultiLayerRouterBuilder`, `BuiltMultiLayerRouter` | Wires validated JavaScript (JS) Software Development Kit (SDK), ACP, and A2A providers into one `ProviderRouter` | `foundation_ai_js_providers::routing` | Law L1, Law L6 |

## Model definition for `CompliancePolicy`

| Field | Type | Default | Validation rule |
| --- | --- | --- | --- |
| `forbidden_origin_markers` | `Vec<String>` | 12 Command Line Interface (CLI) and keychain markers | Must be non-empty with zero blank items |
| `min_credential_length` | `usize` | `1` | Must be `> 0` |
| `max_provider_name_len` | `usize` | `128` | Must be `> 0` |
| `max_registered_providers` | `usize` | `64` | Must be `> 0` |
| `allow_acp_subscription_harness` | `bool` | `true` | Controls `AcpHarnessManagedSubscription` |
| `allow_a2a_public_discovery` | `bool` | `true` | Applies to discovery-only preflight only |
| `require_non_empty_provider_name` | `bool` | `true` | Rejects blank provider names when true |
| `min_redaction_secret_len` | `usize` | `6` | Must be `> 0` |

## Three-layer compliance and routing flow

```mermaid
flowchart LR
    JS["Layer 1: Official JS SDKs (Anthropic, OpenAI, Gemini)"] --> BUILDER["MultiLayerRouterBuilder"]
    ACP["Layer 2: Pure-Rust ACP Harnesses (stdio JSON-RPC 2.0)"] --> BUILDER
    A2A["Layer 3: Pure-Rust A2A Remote Agents (HTTP and SSE)"] --> BUILDER
    BUILDER --> VALIDATOR["AuthPreflightValidator (CompliancePolicy)"]
    VALIDATOR -->|Approved| REPORT["ComplianceAuditReport"]
    VALIDATOR -->|Rejected| ERR["ComplianceError (Zero Secrets)"]
    REPORT --> ROUTER["foundation_ai::ProviderRouter"]
```

*`MultiLayerRouterBuilder` audits every provider across all three layers through `AuthPreflightValidator` fail-closed before constructing one unified `ProviderRouter`.*
