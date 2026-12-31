# Authorization Policies and Capabilities

This guide explains the layered authorization model, real Cedar and scope policy patterns, agent capability narrowing, and fail-closed audit verification.

## Glossary

| Short Form | Full Term |
| --- | --- |
| API | Application Programming Interface |
| AST | Abstract Syntax Tree |
| JSON | JavaScript Object Notation |
| VFS | Virtual File System |
| Wasm | WebAssembly |

## 1. Authorization Mental Model

Every guarded request moves through four strict layers before storage mutates:

1. **Identity**: The caller authenticates with an `Ed25519ActorSigner` and carries a `PrincipalKind` (`Human`, `Agent`, or `Worker`) plus a non-empty `subject`.
2. **Action and Target**: The request names an `action_name`, an `ActionKind` (`Read`, `Write`, or `Destructive`), an optional dot-delimited `resource_scope`, and an `Audience` (`Human`, `Agent`, `Worker`, or `Any`).
3. **Policy Engine**: `ScopeAuthorizer` or `CedarAuthorizer` checks identity, audience, and scope syntax first, then evaluates rules.
4. **Outcome**: The engine returns `AuthDecision::Allow`, `AuthDecision::Deny`, or `AuthDecision::RequireApproval`.

```mermaid
flowchart LR
    Id["Identity (Ed25519 + PrincipalKind + subject)"] --> Target["Action and Target (action_name, ActionKind, scope, Audience)"]
    Target --> Engine["Policy Engine (ScopeAuthorizer or CedarAuthorizer)"]
    Engine --> Allow["Allow"]
    Engine --> Deny["Deny (Opaque + AuthorizationDenied)"]
    Engine --> Approval["RequireApproval (Human Decision -> Consumed)"]
```

*Four-layer authorization pipeline from authenticated caller identity to policy decision.*

### Cedar Evaluation Model and Precedence

`foundation_cedar::CedarAuthorizer` compiles on native hosts and WebAssembly.
It maps each `AuthRequest` into exact Cedar entities and context fields:

| Cedar Field | Value Mapped from `AuthRequest` |
| --- | --- |
| `principal` | `Human::"<subject>"`, `Agent::"<subject>"`, or `Worker::"<subject>"` |
| `action` | `Action::"<action_name>"` |
| `resource` | `Scope::"<resource_scope>"` (or `Scope::"unscoped"` when absent) |
| `context.action_kind` | `"read"`, `"write"`, or `"destructive"` |
| `context.audience` | `"human"`, `"agent"`, `"worker"`, or `"any"` |
| `context.principal_kind` | `"human"`, `"agent"`, or `"worker"` |
| `context.subject` | Exact caller `subject` string |
| `context.resource_scope` | Dot-delimited scope string (or `""` when unscoped) |

Precedence is strict and never ambiguous:

1. `forbid` overrides `RequireApproval` and `permit`.
2. `@require_approval` on any matching `permit` overrides a plain `permit`.
3. Missing, invalid, or expired approval annotations fail closed with `Deny`.

## 2. Writing Policies for Real Use Cases

### Use Case A: Multi-Project and Tenant Scope Isolation

Restrict a worker or agent to `"project-a"` and its dot-delimited sub-scopes (`"project-a.orders"`) while denying `"project-b"`.

With `ScopeAuthorizer`:

```rust
use foundation_auth::{ActionKind, AuthDecision, CapabilityRule, ScopeAuthorizer};

let authorizer = ScopeAuthorizer::default().with_rule(
    CapabilityRule::new(
        "orders.create",
        vec![ActionKind::Read, ActionKind::Write],
        AuthDecision::Allow,
    )
    .with_scope_prefix("project-a"),
);
```

With `CedarAuthorizer`:

```cedar
permit(
    principal == Worker::"worker-project-a",
    action == Action::"orders.create",
    resource
) when {
    context.resource_scope == "project-a" ||
    context.resource_scope like "project-a.*"
};
```

### Use Case B: Audience Boundaries

Enforce caller category boundaries before business rules run.
For example, allow only `Human` principals to decide approvals and only `Worker` principals to run background compaction.

```cedar
permit(
    principal,
    action == Action::"approvals.decide",
    resource
) when {
    context.principal_kind == "human" &&
    context.audience == "human"
};

permit(
    principal,
    action == Action::"storage.compact",
    resource
) when {
    context.principal_kind == "worker" &&
    context.audience == "worker"
};
```

### Use Case C: Human-in-the-Loop Approvals (`RequireApproval`)

Gate financial or destructive mutations with `@require_approval`.
Supply `target_scope`, `reason`, and either `ttl_ms` or `expires_at_ms`.

```cedar
@require_approval("target_scope=org.eu;reason=human signoff required for refund;ttl_ms=300000")
permit(
    principal == Agent::"agent-billing",
    action == Action::"payments.refund",
    resource
) when {
    context.action_kind == "write" &&
    (context.resource_scope == "org.eu" || context.resource_scope like "org.eu.*")
};
```

`PromiseServer` enforces three safety invariants on every approval:

1. **Human-only non-self-approval**: Only a `PrincipalKind::Human` principal can call `decide_approval`, and callers cannot approve their own requests.
2. **Input-hash binding**: Resubmission checks the canonical request hash so the caller cannot alter parameters after approval.
3. **Single-use consumption**: Resubmission transitions `Approved` to `Consumed` atomically so any replay fails.

### Use Case D: Hard Guardrails (`forbid`)

Use `forbid` to block dangerous operations unconditionally, even when another `permit` rule matches.

```cedar
forbid(
    principal,
    action,
    resource
) when {
    context.principal_kind == "agent" &&
    context.action_kind == "destructive"
};
```

Load bounded policies at startup with `CedarPolicyLimits`:

```rust
use std::sync::Arc;

use foundation_auth::Authorizer;
use foundation_cedar::{CedarAuthorizer, CedarPolicyLimits};

let cedar = CedarAuthorizer::from_policy_str(
    policy_text,
    CedarPolicyLimits::default()
        .with_max_policy_bytes(65_536)
        .with_max_ast_depth(32),
)?;
let authorizer: Arc<dyn Authorizer> = Arc::new(cedar);
```

### Use Case E: Agent Capabilities and Sub-Agent Delegation

In `foundation_ai::agentic_v2`, agent conversations never strip capabilities dynamically at runtime.
Instead, every conversation receives an immutable capability boundary at creation time:

- `ToolActionRegistry`: Holds validated `ToolDescriptor` definitions, each carrying an `action_name`, `version`, optional `scope`, JSON Schema, and `CapabilityRule`.
- `AgenticHandle` and `ScopedVfsHandle`: `ScopedVfsHandle` is a zero-state facade that routes `vfs.read`, `vfs.write`, and `vfs.edit` through `AgenticHandle::call_action` inside the conversation's assigned VFS scope.
- `ConversationHandle::spawn_sub_agent`: Verifies transitive non-escalation before creating a child conversation.
  A sub-agent can request only a subset of its parent's `granted_tools` and an equal or narrower `vfs_scope`.
  Any escalation attempt fails immediately with `AgenticV2Error::UnauthorizedEscalation`.

## 3. Auditing and Fail-Closed Verification

Every guarded server mutation passes through a fail-closed guard audit door:

1. The server writes `GuardAuditStatus::Pending` before mutating state.
   If the audit write fails, the mutation aborts.
2. After the operation completes, the server updates the record to `GuardAuditStatus::Succeeded` or `GuardAuditStatus::Failed`.
3. Every `Deny` decision records an `AuthorizationDenied` probing event and returns an opaque error without leaking whether the target exists.

Monitor `PromiseServer::list_guard_audit_entries()` (or your `StreamGuardAuditRecorder` on stream hosts) for spikes in `AuthorizationDenied` entries to detect scope probing early.
