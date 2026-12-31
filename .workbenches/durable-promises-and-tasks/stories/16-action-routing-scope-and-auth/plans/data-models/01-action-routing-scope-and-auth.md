# Data models for action routing, scope filtering, and authorization

Feature: [01-action-routing-scope-and-auth.md](../../features/01-action-routing-scope-and-auth.md).

## Glossary

| Term | Definition |
| --- | --- |
| Abstract Syntax Tree (AST) | The tree structure that represents a parsed Cedar policy expression. |
| American Standard Code for Information Interchange (ASCII) | The standard 7-bit character set used for scope grammar validation. |
| Coordinated Universal Time (UTC) | The reference time standard used for Unix millisecond timestamps. |
| JavaScript Object Notation (JSON) | A text data format used for audit details and durable event stream payloads. |
| User Interface (UI) | A visual screen or control surface that displays approval requests to a human operator. |
| WebAssembly (Wasm) | A portable compilation target (`wasm32-unknown-unknown`) verified in continuous integration. |

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| `ExecutionTarget` | Chooses local execution or remote execution for one task creation | `foundation_core::durable::promises::shared::routing` | `L1`, `L2`, `L3` |
| `ActionDescriptor` / `NamedAction` | Unified action identity carrying name, version, and optional scope | `foundation_core::durable::promises::shared::client` | `L1`, `L5` |
| `ActionRoutingTable` | Runtime routing table with exact and dot-delimited category prefix rules | `foundation_core::durable::promises::shared::routing` | `L2`, `L3`, `L4`, `I1` |
| `Promise.scope` / `WorkerConfig.scope` | Optional validated scope on promises and workers | `foundation_core::durable::promises::shared::{types, worker}` | `L5`, `L6`, `I2` |
| `PrincipalKind` / `AuthPrincipal` | Caller identity with kind (`Human`, `Agent`, `Worker`) and non-empty subject | `foundation_auth::authz` | `L7`, `L8`, `I3` |
| `ActionKind` / `Audience` | Guarded action metadata declaring mutation class and eligible caller kinds | `foundation_auth::authz` | `L7`, `L10`, `I3` |
| `CapabilityRule` / `AuthRequest` / `AuthDecision` | Authorization input, rule, and three-way evaluation result | `foundation_auth::authz` | `L7`, `L8`, `L9`, `I3`, `I4` |
| `CedarPolicyLimits` | Configured maximum policy byte size and AST depth bounds | `foundation_cedar::authz` | `L15`, `I10` |
| `ApprovalRequest` / `ApprovalStatus` / `ApprovalDecision` | Approval lifecycle record, states, and human-only decision payload | `foundation_core::durable::promises::shared::types` | `L11`, `L12`, `L13`, `I6`, `I7`, `I8`, `I9` |
| `GuardAuditEntry` / `AuditEventType` | Durable audit records for denied calls, mutations, and approval events | `foundation_core::durable::promises::shared::types` | `L9`, `L10`, `L11`, `L12`, `I4`, `I5`, `I6` |

## Model definition for `ExecutionTarget` and `ActionRoutingTable`

Identity: `ExecutionTarget` is a value enum (`Local` or `Remote`).
`ActionRoutingTable` owns interior mutability (`Arc<RwLock<...>>`) and is stored independently on a client or a server.
`DurableTaskClient` and `PromiseServer` each expose one `routing(&self) -> &ActionRoutingTable` getter with no forwarding methods.
Uniqueness: each table holds at most one rule for each exact action name and each category prefix.
Lifetime: exists for the lifetime of its owning client or server.
Operations: `new`, `snapshot`, `default_target`, `set_default_target`, `set_route`, `remove_route`, `target_for`, `resolve`, and `read_only_view`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `default_target` | Fallback target when no rule matches | `ExecutionTarget` (`Local` or `Remote`) | No | `ExecutionTarget::Local` | Always valid |
| `exact_rules` | Exact action name mappings | `BTreeMap<String, ExecutionTarget>` | No | Empty `BTreeMap` | Reject empty key or trailing dot in exact key |
| `prefix_rules` | Dot-delimited category prefix mappings | `BTreeMap<String, ExecutionTarget>` | No | Empty `BTreeMap` | Key must end with `.` and contain no leading or consecutive dots |

Precedence rules for `target_for(action_name)` and `resolve(action_name, per_call_override)`:
1. Return `per_call_override` when present.
2. Otherwise call `target_for(action_name)`:
   - Return the matching exact rule when `exact_rules` contains `action_name`.
   - Return the longest key in `prefix_rules` where `action_name.starts_with(prefix)`.
   - Return `default_target`.

Permission rules:
- Client and server operators inspect and mutate shared rules directly through `client.routing()` and `server.routing()` with serialized concurrency.
- `TaskContext` exposes no mutable `routing()` handle so workers and running durable actions cannot mutate shared rules.
- If a worker or running durable action holds a `ReadOnlyRoutingTable` view and attempts mutation, it receives `PromiseStoreError::RoutingMutationForbidden`.
- Workers and running durable actions override one call via `.with_execution(ExecutionTarget)` on `ctx.create(...)` only.

Valid example: prefix `"pay."` -> `Remote`, exact `"pay.preview"` -> `Local`, `target_for("pay.charge")` returns `Remote`, `target_for("payload")` returns `Local`.
Rejected example: worker calls `set_route("jobs.run", Remote)` on `ReadOnlyRoutingTable` -> returns `RoutingMutationForbidden` and leaves the table unchanged.

## Model definition for `ActionDescriptor` and `NamedAction`

Identity: `ActionDescriptor` is a trait implemented by typed actions (`DurableAction`, `DurableTask`) and raw named actions (`NamedAction`).
Lifetime: transient value passed to the unified `create()` verb.
Operations: `action_name`, `version`, and optional `scope`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `action_name` | Action name used for routing and dispatch | Non-empty `String` | Yes | None | Reject empty name |
| `version` | Immutable action version string | Non-empty `String` | Yes | None | Reject empty version |
| `scope` | Optional default action scope | `Option<String>` | No | `None` | Validated by `normalize_and_validate_action_scope` |

Valid example: `NamedAction::new("pay.charge", "1.0.0").with_scope("sandbox-linux-1")`.
Rejected example: `NamedAction::new("pay.charge", "1.0.0").with_scope("Bad..Scope")` -> returns `PromiseStoreError::InvalidScope`.

## Model definition for `Promise.scope` and `WorkerConfig.scope`

Identity: optional text label on a `Promise` or `WorkerConfig`.
Lifetime: immutable on a `Promise` after creation; fixed on a `DurableWorker` at construction.
Operations: validated by one shared function `normalize_and_validate_action_scope(raw, max_len)`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `scope` | Optional task or worker scope | `Option<String>`, lowercase ASCII `[a-z0-9_-]` segments separated by single `.` | No | `None` | Reject empty string, uppercase, leading `.`, trailing `.`, consecutive `..`, or `len > max_scope_bytes` (`PromiseConfig::max_scope_bytes`, default `256`) |

Matching and narrowing rules:
- `scope_matches_filter(task_scope, worker_scope)`:
  - When `worker_scope` is `None`: returns `true` only when `task_scope` is `None`.
  - When `worker_scope` is `Some(ws)`: returns `true` only when `task_scope` is `Some(ts)` and (`ts == ws` or `ts` starts with `"{ws}."`).
- `is_scope_equal_or_narrower(candidate, granted)`:
  - Returns `true` only when `candidate == granted` or `candidate` starts with `"{granted}."`.
- Direct lookup (`get_by_id`, `get_by_name`) and claim (`lock_task`, `poll_pending_task`) enforce `scope_matches_filter`.
- Out-of-scope direct lookup or claim returns `PromiseStoreError::ScopeMismatch` and leaves task state unchanged.

Valid example: worker scope `"sandbox-linux-1"` matches `"sandbox-linux-1"` and `"sandbox-linux-1.build"`, and rejects `"sandbox-linux-10"`, `"sandbox-macos-1"`, and `None`.
Rejected example: `scope = Some(".sandbox")` -> returns `PromiseStoreError::InvalidScope` and leaves the store unchanged.

## Model definition for `PrincipalKind`, `ActionKind`, `Audience`, `CapabilityRule`, `AuthRequest`, and `AuthDecision`

Identity: Wasm-safe value types in `foundation_auth::authz`.
Lifetime: created per guarded request and evaluated by an `Authorizer`.
Operations: `Audience::permits(PrincipalKind)`, `Authorizer::authorize(&AuthRequest)`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `principal_kind` | Caller principal category | `PrincipalKind` (`Human`, `Agent`, `Worker`) | Yes | None | Missing principal fails closed with `Deny` |
| `subject` | Unique caller subject identity | Non-empty `String` | Yes | None | Empty or whitespace-only subject fails closed with `Deny` |
| `action_name` | Guarded operation name | Non-empty `String` | Yes | None | Missing rule fails closed with `Deny` |
| `action_kind` | Mutation class | `ActionKind` (`Read`, `Write`, `Destructive`) | Yes | None | Governs target-existence and audit rules |
| `audience` | Eligible caller kinds | `Audience` (`Human`, `Agent`, `Worker`, `Any`) | Yes | None | Ineligible principal kind always returns `Deny` before policy evaluation |
| `resource_scope` | Optional validated scope for the request | `Option<String>` | No | `None` | Must satisfy shared scope validator when present |
| `approval_id` | Optional approval identifier for resubmission | `Option<String>` | No | `None` | Verified against `ApprovalRequest` store before execution |

`AuthDecision` variants:
- `Allow`: caller may proceed.
- `Deny { reason: String }`: caller is rejected with a non-empty opaque reason.
- `RequireApproval { target_scope: String, reason: String, expires_at_ms: u64 }`: caller must obtain human approval; `target_scope` must pass the shared scope validator, `reason` must be non-empty, and `expires_at_ms` must be strictly greater than current time.

Valid example: `AuthRequest { principal_kind: Human, subject: "alice", action_kind: Write, audience: Human, ... }` -> `Allow`.
Rejected example: `AuthRequest { principal_kind: Agent, subject: "bot-1", audience: Human, ... }` -> `Deny { reason: "audience requires Human principal" }`.

## Model definition for `CedarPolicyLimits`

Identity: configuration struct in `foundation_cedar::authz`.
Lifetime: stored inside `CedarAuthorizer` and validated on every policy load.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `max_policy_bytes` | Maximum UTF-8 byte length of loaded policy text | `usize`, `>= 1` | No | `65_536` (64 KiB, matching bounded config files) | Reject oversized policy with `CedarError::LimitExceeded` |
| `max_ast_depth` | Maximum nesting depth of parsed policy AST | `usize`, `>= 1` | No | `32` | Reject overly deep policy with `CedarError::LimitExceeded` |

Precedence rule: `forbid` (`Deny`) overrides `RequireApproval`, and `RequireApproval` overrides `permit` (`Allow`).
Annotation rule: a `@require_approval` annotation must provide valid `target_scope`, non-empty `reason`, and valid `expires_at_ms` (or `ttl_ms`); any missing or invalid field fails closed with `Deny`.

## Model definition for `ApprovalRequest`, `ApprovalStatus`, and `ApprovalDecision`

Identity: unique `approval_id: String` (deterministic or generated identifier).
Uniqueness: `approval_id` is the primary key in storage.
Lifetime: created on `RequireApproval`, decided once by a non-requester `Human`, and consumed at most once before action execution.
Operations: `create_approval`, `get_approval`, `decide_approval`, `consume_approval`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `approval_id` | Unique approval identifier | Non-empty `String` | Yes | None | Reject duplicates |
| `requester_kind` | Original requester principal kind | `PrincipalKind` | Yes | None | Must match on resubmission |
| `requester_subject` | Original requester subject identity | Non-empty `String` | Yes | None | Must match on resubmission; cannot match `decided_by_subject` |
| `action_name` | Guarded action name | Non-empty `String` | Yes | None | Must match on resubmission |
| `target_scope` | Requested scope for approval | Validated `String` (shared scope grammar) | Yes | None | Reject invalid scope |
| `reason` | Policy reason for requiring approval | Non-empty `String` | Yes | None | Reject empty reason |
| `expires_at_ms` | Requested expiry in UTC Unix milliseconds | `u64`, `> created_at_ms` | Yes | None | Reject past or equal expiry |
| `status` | Lifecycle state | `ApprovalStatus` (`Pending`, `Approved`, `Denied`, `Consumed`, `Expired`) | Yes | `Pending` | Reject invalid transitions |
| `granted_scope` | Scope granted by human approver | `Option<String>` | No | `None` | On `Approved`, must equal or be narrower than `target_scope` |
| `granted_expires_at_ms` | Expiry granted by human approver | `Option<u64>` | No | `None` | On `Approved`, must be `<= expires_at_ms` and `> now` |
| `decided_by_subject` | Human approver subject identity | `Option<String>` | No | `None` | Must be `Human` and differ from `requester_subject` |
| `decision_reason` | Reason supplied on `Denied` (optional on `Approved`) | `Option<String>` | No | `None` | Must be non-empty on `Denied` |
| `created_at_ms` | Creation timestamp in UTC Unix milliseconds | `u64` | Yes | Injected clock | Always set on creation |
| `updated_at_ms` | Last update timestamp in UTC Unix milliseconds | `u64` | Yes | Injected clock | Updated on decision, consumption, or expiry |

Valid example: `ApprovalDecision::Approved { granted_scope: "pay.charge", granted_expires_at_ms: 2_000 }` for a request with `target_scope: "pay"` and `expires_at_ms: 3_000`.
Rejected example: `ApprovalDecision::Denied { reason: "" }` -> returns `PromiseStoreError::ApprovalInvalid` and leaves status `Pending`.

## Model definition for `GuardAuditEntry` and `AuditEventType`

Identity: unique `audit_id: String` for server-boundary audit records, plus four new `AuditEventType` variants (`ApprovalRequested`, `ApprovalGranted`, `ApprovalDenied`, `AuthorizationDenied`).
Lifetime: append-only except for the single transition of a mutation audit entry from `pending` to `succeeded` or `failed`.
Operations: `record_pending`, `finalize_audit`, `record_event`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `audit_id` | Unique audit entry identifier | Non-empty `String` | Yes | Generated via injected RNG/ID | Reject duplicates |
| `event_type` | Audit event category | `AuthorizationDenied`, `MutationAudit`, `ApprovalRequested`, `ApprovalGranted`, `ApprovalDenied` | Yes | None | Reject unknown values |
| `status` | Audit entry lifecycle state | `Pending`, `Succeeded`, `Failed`, `Recorded` | Yes | `Pending` for mutations, `Recorded` for point events | Reject invalid transitions |
| `principal_kind` | Caller principal kind | `PrincipalKind` or `Anonymous` | Yes | None | Never omitted |
| `principal_subject` | Caller subject identity | `String` (empty only when unauthenticated caller fails closed) | Yes | None | Recorded verbatim |
| `action_name` | Requested action name | `String` | Yes | None | Recorded verbatim |
| `action_kind` | Guarded action kind | `ActionKind` | Yes | None | Governs whether audit runs |
| `resource_scope` | Optional validated scope | `Option<String>` | No | `None` | Never reveals target existence on `Deny` |
| `approval_id` | Related approval identifier | `Option<String>` | No | `None` | Set for approval events |
| `reason` | Denial or approval reason | `Option<String>` | No | `None` | Set on `AuthorizationDenied` and approval events |
| `occurred_at_ms` | Event timestamp in UTC Unix milliseconds | `u64` | Yes | Injected clock | Always set |
| `updated_at_ms` | Last transition timestamp in UTC Unix milliseconds | `u64` | Yes | Injected clock | Updated on `Succeeded` or `Failed` |
| `details_json` | Structured JSON metadata | Valid JSON object | No | `{}` | Must contain zero target existence details on `AuthorizationDenied` |

## Relationships and model diagram

```mermaid
erDiagram
    ActionRoutingTable ||--o{ Promise : "resolves execution target for"
    Promise }o--o| ApprovalRequest : "optionally gated by approval_id"
    ApprovalRequest ||--o{ GuardAuditEntry : "records request and decision audit"
    AuthRequest ||--|| AuthDecision : "evaluates to"
    AuthDecision ||--o| ApprovalRequest : "creates on RequireApproval"
    AuthDecision ||--o| GuardAuditEntry : "records AuthorizationDenied on Deny"
```
*Caption: Relationships between routing tables, scoped promises, authorization decisions, approval requests, and audit entries.*

- A `Promise` optionally stores a validated `scope` and may reference an `approval_id` on submission.
- An `ApprovalRequest` creates one `ApprovalRequested` audit entry and one `ApprovalGranted` or `ApprovalDenied` audit entry.
- A failed `ApprovalRequested` audit write or `"approval-requests"` stream publish rolls back the `ApprovalRequest` row so zero orphaned `Pending` records remain.

## State transitions

### Approval request lifecycle

```mermaid
stateDiagram-v2
    [*] --> Pending : RequireApproval records request + audit + stream
    Pending --> Approved : Human approver approves (narrower scope, non-later expiry, not requester)
    Pending --> Denied : Human approver denies (non-empty reason)
    Pending --> Expired : Expiry time passes before decision
    Approved --> Consumed : Original requester resubmits valid request before granted_expiry
    Approved --> Expired : granted_expiry passes before consumption
    Denied --> [*]
    Consumed --> [*]
    Expired --> [*]
```
*Caption: Approval request state transitions enforcing single-use consumption and terminal decision states.*

- Decisions on `Approved`, `Denied`, `Consumed`, or `Expired` requests fail and keep the existing state unchanged.
- Replays of `Consumed` requests fail without running the guarded action.
- Any verification mismatch (wrong requester, wrong action, wider scope) leaves an `Approved` request unchanged.

### Mutation audit lifecycle

```mermaid
stateDiagram-v2
    [*] --> Pending : Authorized Write or Destructive records pending audit
    Pending --> Succeeded : Mutation completes and audit updates
    Pending --> Failed : Mutation fails and audit updates
    Pending --> Pending : Crash during execution or failed post-mutation audit update
```
*Caption: Fail-closed pending audit lifecycle for authorized Write and Destructive mutations.*

- If writing `Pending` fails, the server aborts without mutating state.
- If updating `Pending` to `Succeeded` or `Failed` fails after mutation, the entry stays `Pending` and the server reports the audit-update error.
- Authorized `Read` actions skip this lifecycle completely.

## Compatibility requirements

- Existing promises without a scope default `scope` to `None` and remain visible to unscoped workers.
- Existing `PromiseServer`, `NativeStreamServer`, and `StreamWorkerHost` deployments without an attached `Authorizer` continue to allow general requests, while `decide_approval` always enforces `Human` and no self-approval.
- Existing `AuditEventType` variants (`1..=15`) and `PromiseErrorKind` variants (`1..=45`) keep their exact wire numbers; Story 16 adds only new higher-numbered tags.

## Owner approval

- Status: Pending owner review of the Story 16 plan set.
- Revision: Initial technical planning on branch `feat/story-16-action-routing-scope-and-auth`.
