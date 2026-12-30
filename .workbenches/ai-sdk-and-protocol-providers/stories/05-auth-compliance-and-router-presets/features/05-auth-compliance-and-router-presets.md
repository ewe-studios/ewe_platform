# Feature: Enforce authentication compliance and three-layer router presets

## Context

`foundation_ai` enforces explicit authentication and zero local Command Line Interface (CLI) credential store scraping across three provider layers.
The three layers are official JavaScript (JS) Software Development Kits (SDKs), pure-Rust Agent Client Protocol (ACP) harnesses, and pure-Rust Agent2Agent (A2A) remote agents.
Compliance preflight runs fail-closed before provider execution or router registration and never leaks secrets in errors.
Both `ProtocolRouterBuilder` and `MultiLayerRouterBuilder` compile on native hosts and WebAssembly (WASM) targets.

## Scenarios

```gherkin
Feature: Enforce authentication compliance and three-layer router presets

  Rule: Explicit authentication preflight validates all three layers and rejects missing, empty, mismatched, or scraped credentials

    Scenario: Explicit authentication preflight approves valid credentials across all three layers
      Given explicit authentication descriptors for JS SDK, ACP harness, and A2A remote agent layers
      When the caller validates all three descriptors through the authentication preflight validator
      Then preflight validation approves every layer with zero CLI credential store access

    Scenario: Missing or empty authentication fails preflight before registration
      Given provider descriptors with missing authentication and empty secret values
      When the caller runs authentication preflight validation on each invalid descriptor
      Then preflight validation rejects missing and empty credentials before registration

    Scenario: Local CLI credential store and keychain origins reject with forbidden origin error
      Given provider descriptors referencing local CLI credential files and operating system keychains
      When the caller runs authentication preflight validation on those credential origins
      Then preflight validation rejects every local CLI store and keychain origin with a forbidden origin error

    Scenario: Mismatched provider layer and authentication kind reject during preflight
      Given provider descriptors pairing each architectural layer with an authentication kind from another layer
      When the caller validates the mismatched layer and authentication descriptors
      Then preflight validation rejects every mismatched pair with a layer auth mismatch error

    Scenario: Unauthenticated remote agent execution rejects while public discovery requires opt-in
      Given a remote A2A agent descriptor using unauthenticated public discovery mode
      When the caller checks preflight validation for execution, unopted discovery, and opted-in discovery
      Then execution and unopted discovery fail while opted-in public discovery succeeds

    Scenario: Compliance validation errors redact all secret values
      Given provider configurations carrying secret keys, bearer tokens, and forbidden path secrets
      When preflight validation and message sanitization report failures for those configurations
      Then no compliance error display or debug output contains any raw secret value

  Rule: Protocol and multi-layer router builders enforce fail-closed compliance and preset coverage across all three layers

    Scenario: Protocol router builder registers validated ACP and A2A providers fail closed
      Given valid and invalid ACP harness and remote A2A agent providers for a protocol router
      When the caller builds protocol routers with and without valid explicit authentication
      Then the valid protocol router builds with an approved audit report and invalid providers fail closed

    Scenario: Multi-layer router builder enforces preset coverage and routes across all three layers
      Given official JS SDK providers, an ACP harness provider, and a remote A2A agent provider
      When the caller audits and builds preset routers and resolves models across all three layers
      Then incomplete presets reject fail closed and the full three-layer router resolves every layer cleanly
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Validate preflight | Behaviour | Caller runs `AuthPreflightValidator::validate`. | Approves compliant explicit credentials or rejects missing, empty, mismatched, or scraped credentials. |
| Audit router providers | Behaviour | Caller runs `preflight_audit`. | Validates every staged provider fail-closed and verifies required preset layer coverage. |
| Build protocol router | Behaviour | Caller runs `ProtocolRouterBuilder::build`. | Audits ACP and A2A providers and registers them into `ProviderRouter`. |
| Build multi-layer router | Behaviour | Caller runs `MultiLayerRouterBuilder::build`. | Audits JS SDK, ACP, and A2A providers and wires all three layers into one `ProviderRouter`. |
| Sanitize error text | Entity | Compliance layer formats an error or diagnostic reason. | Replaces secret values and bearer tokens with `<redacted>`. |

## Scope

### Inside

- `ProviderLayer`, `ComplianceAuthKind`, `ComplianceAuthDescriptor`, `CompliancePolicy`, `ComplianceError`, `PreflightVerdict`, `ComplianceAuditReport`, and `AuthPreflightValidator` in `foundation_ai`.
- `ProtocolRouterPreset`, `BuiltProtocolRouter`, and `ProtocolRouterBuilder` in `foundation_ai`.
- `JsRouterPreset`, `BuiltMultiLayerRouter`, `MultiLayerRouterBuilder`, and `descriptor_from_js_auth` in `foundation_ai_js_providers`.
- Fail-closed preflight enforcement, secret-free error formatting, and end-to-end three-layer routing across JS SDK, ACP, and A2A.

### Outside

- Modifying official vendor JS SDK bundle internals or protocol wire codecs.
- Reading or migrating local CLI credential files or OS keychains.
- Visual User Interface (UI) elements.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Every provider in any router requires a passing `PreflightVerdict::Approved` before registration. |
| L2 | Bound | Any credential origin, header, environment variable, argument, or secret path matching a forbidden CLI store or keychain marker fails immediately. |
| L3 | Bound | Each `ProviderLayer` accepts only its matching `ComplianceAuthKind` variants. |
| L4 | Bound | Remote A2A execution and router registration never permit `A2aAuthMode::None`. |
| L5 | Bound | `ComplianceError` never stores or prints raw secret values in `Display` or `Debug`. |
| L6 | Linkage | `MultiLayerRouterBuilder` wires all three layers into one `foundation_ai::ProviderRouter` without creating a circular crate dependency. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Zero routers build when any staged provider fails `AuthPreflightValidator`. |
| I2 | Zero raw secret bytes appear inside `ComplianceAuthDescriptor`, `PreflightVerdict`, or `ComplianceError`. |
| I3 | `JsRouterPreset::FullThreeLayer` fails unless `JsSdk`, `AcpHarness`, and `A2aRemoteAgent` are all approved. |
| I4 | Both `foundation_ai::backends::compliance` and `foundation_ai_js_providers::routing` compile on native hosts and `wasm32-unknown-unknown --no-default-features`. |
