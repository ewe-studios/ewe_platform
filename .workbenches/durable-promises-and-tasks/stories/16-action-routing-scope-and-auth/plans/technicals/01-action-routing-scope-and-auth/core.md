# Plan for action routing, scope filtering, and authorization

Feature: [01-action-routing-scope-and-auth.md](../../../features/01-action-routing-scope-and-auth.md).
Data model plan: [01-action-routing-scope-and-auth.md](../../data-models/01-action-routing-scope-and-auth.md).
Database plan: [01-action-routing-scope-and-auth.md](../../db/01-action-routing-scope-and-auth.md).

## Glossary

| Term | Definition |
| --- | --- |
| Abstract Syntax Tree (AST) | The tree structure that represents a parsed Cedar policy expression. |
| American Standard Code for Information Interchange (ASCII) | The standard 7-bit character set used for scope grammar validation. |
| Application Programming Interface (API) | The set of Rust traits, structs, and methods exposed by a crate. |
| Continuous Integration (CI) | The automated build, lint, and test pipeline configured in `ci/packages.toml`. |
| Coordinated Universal Time (UTC) | The reference time standard used for Unix millisecond timestamps. |
| Hypertext Transfer Protocol (HTTP) | The request-response protocol used by the JSON and ConnectRPC routers. |
| JavaScript Object Notation (JSON) | A text data format used for audit details, HTTP endpoints, and durable event streams. |
| Protocol Buffers (Protobuf) | The wire schema language used in `promise.proto`. |
| Structured Query Language (SQL) | The relational database language used separately by SQLite and PostgreSQL stores. |
| Virtual File System (VFS) | The pluggable storage layer backing durable event streams in `foundation_durables`. |
| WebAssembly (Wasm) | A portable compilation target (`wasm32-unknown-unknown`) verified in CI and run by browsers and Cloudflare Workers. |

## Scope

This plan covers Story 16 (`16-action-routing-scope-and-auth`), Feature 01 (`01-action-routing-scope-and-auth`).

Affected crates and hosts:
- `backends/foundation_core`: unified action creation, `ExecutionTarget`, `ActionDescriptor`, `NamedAction`, `ActionRoutingTable`, `Promise.scope`, `normalize_and_validate_action_scope`, `DurableWorker::with_scope`, `ApprovalRequest`, `ApprovalStatus`, `ApprovalDecision`, `GuardAuditEntry`, and new `AuditEventType` variants.
- `backends/foundation_auth`: Wasm-safe `authz` module (`PrincipalKind`, `ActionKind`, `Audience`, `CapabilityRule`, `AuthRequest`, `AuthDecision`, `Authorizer`, `AllowAllAuthorizer`, `ScopeAuthorizer`).
- `backends/foundation_cedar`: Wasm-safe compilation (`#[cfg(not(target_family = "wasm"))]` on `file_store.rs`), `CedarPolicyLimits`, `CedarAuthorizer` implementing `foundation_auth::Authorizer`, and `wasm = "enforce"` in `ci/packages.toml`.
- `backends/foundation_db`: SQLite and PostgreSQL migration `0002_action_routing_scope_and_auth.sql`, underscore-safe scope filtering, approval persistence, and guard audit persistence.
- `backends/foundation_durables`: optional `Arc<dyn Authorizer>` on `PromiseServer`, `NativeStreamServer`, and `StreamWorkerHost`; `HookSubscription::ApprovalRequestsStream`; fail-closed mutation audit door; `AuthorizationDenied` auditing; `decide_approval` and `get_approval` endpoints (`POST /v1/approvals/:id/decide`, `GET /v1/approvals/:id`); single-use `approval_id` consumption; and additive `promise.proto` fields and RPCs.
- Verification hosts: Mac (macOS), Dark Tower / Kiri Linux container, and Wasm (`wasm32-unknown-unknown`).

Out of scope:
- External notification delivery adapters (Slack, webhooks, or user interface panels), external identity providers, cross-cluster routing replication, and audit log querying or retention policies.

## Outcomes

Agreed observable outcomes mapped to feature laws:
- Unified `create()` verb creates typed actions and raw named actions with local default and configurable remote default (`L1`, `L2`).
- Independent client and server routing tables resolve per-call override, exact action name, longest dot-delimited category prefix, then default (`L2`, `L3`).
- Operators inspect, update, and delete shared routing rules with serialized concurrency; workers and running actions receive an error on mutation attempts and override one call only (`L4`).
- One shared scope validator enforces syntax and configured maximum length on promises, workers, and approval target scopes (`L5`).
- Scoped workers access only exact-scope and dotted-prefix tasks, and unscoped workers access only unscoped tasks, on polling and direct lookup (`L6`).
- Audience rules enforce `Human`, `Agent`, `Worker`, and `Any` eligibility before policy evaluation, and missing rules or identities fail closed (`L7`, `L8`).
- Authorization runs before target existence checks, returns identical opaque `Deny` responses for existing and missing targets, and records `AuthorizationDenied` with zero target existence details (`L9`).
- Existing-target `Write` and `Destructive` mutations check existence first while creation `Write` skips existence checks; authorized mutations record `pending`, run, and transition to `succeeded` or `failed`, while `Read` skips audit (`L10`).
- `RequireApproval` blocks the mutation, records a `Pending` approval request, writes `ApprovalRequested`, publishes to `"approval-requests"`, leaves no orphan on failure, and returns `ApprovalRequired` (`L11`).
- `Decide approval` always enforces `Human`, checks authorizer policy when attached, rejects self-approval, validates scope/expiry/reason/status, and writes mandatory audit (`L12`).
- Resubmitting with `approval_id` checks status, expiry, requester, action, and scope, atomically transitions `Approved` to `Consumed` before running, and rejects replays (`L13`).
- Both `PromiseServer` and the durable stream servers (`NativeStreamServer`, `StreamWorkerHost`) support an optional authorizer (`L14`).
- `CedarAuthorizer` enforces `forbid > RequireApproval > permit`, configured size and AST depth limits, and fail-closed approval annotations identically on native and Wasm hosts (`L15`).

## Models and database

- Data model plan: [01-action-routing-scope-and-auth.md](../../data-models/01-action-routing-scope-and-auth.md).
- Database plan: [01-action-routing-scope-and-auth.md](../../db/01-action-routing-scope-and-auth.md).

## Agreed technical direction and governing rules

```mermaid
flowchart TD
    Auth["foundation_auth (Wasm-safe Authorizer, ScopeAuthorizer)"]
    Cedar["foundation_cedar (Native + Wasm CedarAuthorizer)"]
    Core["foundation_core (Routing, Scope, Approvals, Audit types)"]
    Db["foundation_db (SQLite + Postgres migrations & stores)"]
    Durables["foundation_durables (PromiseServer + StreamServer + Hooks + Proto)"]

    Auth --> Cedar
    Auth --> Durables
    Core --> Db
    Core --> Durables
    Db -.->|"optional feature"| Durables
```
*Caption: Acyclic crate dependency graph connecting `foundation_auth`, `foundation_cedar`, `foundation_core`, `foundation_db`, and `foundation_durables`.*

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason |
| --- | --- | --- | --- |
| Unified creation and routing | Unify typed and raw action creation under `create()` with `ActionDescriptor`, `NamedAction`, `ExecutionTarget`, and independent client/server `ActionRoutingTable`. | `foundation_core`, `foundation_durables` | Allowing workers or running actions to mutate shared tables violates `L4` and `I1`. |
| Shared scope validation | Implement one `normalize_and_validate_action_scope` helper and enforce it on promise creation, worker config, and approval target scopes. | `foundation_core`, `foundation_db`, `foundation_auth` | Using SQL `LIKE` without literal `_` matching breaks scopes containing underscores. |
| Wasm-safe authorization | Place `Authorizer` traits and `ScopeAuthorizer` in `foundation_auth::authz` with zero native-only dependencies; gate `file_store.rs` in `foundation_cedar` with `#[cfg(not(target_family = "wasm"))]` and set `wasm = "enforce"`. | `foundation_auth`, `foundation_cedar`, `ci/packages.toml` | Pulling `std::fs` into Wasm breaks Cloudflare Worker and browser builds. |
| Fail-closed audit door | Check authorization before target existence; record `AuthorizationDenied` on `Deny`; record `pending` audit before `Write`/`Destructive` mutations and update to `succeeded`/`failed`. | `foundation_durables`, `foundation_db`, `foundation_core` | Checking target existence before authorization leaks resource existence (`I4`). |
| Orphan-free approvals | Persist `Pending` approval, write `ApprovalRequested` audit, and append to `"approval-requests"` stream; delete the `Pending` row if audit or stream append fails. | `foundation_durables`, `foundation_db` | Leaving a `Pending` row after stream failure violates `L11` and `I6`. |
| Zero Protobuf collisions | Add all new `promise.proto` tags strictly above Story 1–15 maxima (`AuditEventType` 16–19, `PromiseErrorKind` 46–57, `Promise` 26, `CreatePromiseRequest` 17–18, `CreateTaskRequest` 18–19). | `foundation_durables` | Reusing any existing Protobuf tag corrupts wire compatibility. |

## Design

### Authorization, audit, and approval request flow

```mermaid
sequenceDiagram
    participant Caller as Caller (Human / Agent / Worker)
    participant Server as PromiseServer or StreamServer
    participant Authz as Authorizer (Scope / Cedar)
    participant Audit as GuardAuditStore
    participant Approvals as ApprovalStore
    participant Stream as approval-requests Stream

    Caller->>Server: Guarded request (optional approval_id)
    Server->>Authz: authorize(AuthRequest)
    alt Audience mismatch or Deny
        Authz-->>Server: Deny { reason }
        Server->>Audit: record AuthorizationDenied (zero target existence details)
        Server-->>Caller: Opaque Deny
    else RequireApproval (and no valid approval_id)
        Authz-->>Server: RequireApproval { target_scope, reason, expires_at_ms }
        Server->>Approvals: insert Pending ApprovalRequest
        Server->>Audit: record ApprovalRequested
        Server->>Stream: append ApprovalRequest JSON event
        Note over Server,Stream: On audit or stream error, delete Pending row and fail closed
        Server-->>Caller: ApprovalRequired { approval_id, target_scope, reason, expires_at_ms }
    else Allow (or valid Approved approval_id)
        opt approval_id present
            Server->>Approvals: atomic Approved -> Consumed check
        end
        opt Write or Destructive
            Server->>Audit: record pending audit (abort unchanged on error)
            Server->>Server: run mutation
            Server->>Audit: update pending -> succeeded or failed
        end
        Server-->>Caller: Action result
    end
```
*Caption: Fail-closed authorization, pre-existence checking, pending mutation audit lifecycle, and orphan-free approval creation.*

### 1. Action routing and scope filtering (`foundation_core`)

- **`ExecutionTarget`**: `Local` (default on `ClientConfig::default_execution_target`) or `Remote`.
- **`ActionDescriptor` and `NamedAction`**:
  - `DurableAction` and `DurableTask` implement `ActionDescriptor`.
  - `NamedAction::new(action_name, version)` wraps a raw named action without a local handler and optionally sets `.with_scope(scope)`.
- **Unified creation (`DurableTaskClient::create` and `TaskContext::create`)**:
  - Accepts any `A: ActionDescriptor` (typed or raw) and exposes `.with_execution(ExecutionTarget)` and `.with_scope(scope)`.
  - Resolves target via `ActionRoutingTable::target_for(action.action_name())`, overridden when `.with_execution(target)` is set.
  - `DurableTaskClient` and `PromiseServer` each expose one `pub fn routing(&self) -> &ActionRoutingTable` getter with no forwarding methods (`routing_rules()`, `set_route()`, or `remove_route()`).
  - Server routing rules apply only when the server dispatches actions itself.
  - `TaskContext` exposes no mutable `routing()` handle; workers and running durable actions only override one call with `ctx.create(...).with_execution(ExecutionTarget)`, and any mutation attempt through a read-only view returns `PromiseStoreError::RoutingMutationForbidden`.
- **Shared scope validation**:
  - `normalize_and_validate_action_scope(raw: &str, max_bytes: usize) -> Result<String, PromiseStoreError>` enforces non-empty length `<= max_bytes`, lowercase ASCII `[a-z0-9_-]` segments separated by single `.`, and zero leading, trailing, or consecutive dots.
  - `scope_matches_filter(task_scope: Option<&str>, worker_scope: Option<&str>) -> bool` enforces exact and dotted-prefix match for scoped workers and `None`-only match for unscoped workers.
  - `is_scope_equal_or_narrower(candidate: &str, granted: &str) -> bool` checks `candidate == granted || candidate.starts_with(&format!("{granted}."))`.
- **Worker scope isolation**:
  - `DurableWorker::with_scope(scope)` validates the scope via the shared validator.
  - `poll_pending_task`, `get_by_id`, `get_by_name`, and `lock_task` enforce `scope_matches_filter` and reject out-of-scope direct lookups or claims with `PromiseStoreError::ScopeMismatch`.

### 2. Wasm-safe authorization (`foundation_auth`)

- New module `backends/foundation_auth/src/authz/mod.rs` re-exported from `foundation_auth`.
- Contains zero native-only dependencies so `foundation_auth` stays clean on `wasm32-unknown-unknown`.
- `Audience::permits(kind)` runs before any rule or policy check:
  - `Audience::Human` permits `PrincipalKind::Human` only.
  - `Audience::Agent` permits `PrincipalKind::Agent` only.
  - `Audience::Worker` permits `PrincipalKind::Worker` only.
  - `Audience::Any` permits all three kinds.
- `ScopeAuthorizer` evaluates ordered `CapabilityRule` entries matching `(action_name / prefix, action_kind, scope)` and fails closed with `AuthDecision::Deny` when no rule matches or subject identity is empty.
- `AllowAllAuthorizer` permits eligible callers for development or explicit open configurations while still rejecting empty subjects and mismatched audiences.

### 3. Native and Wasm Cedar authorization (`foundation_cedar`)

- Gate `pub mod file_store;` and `pub use file_store::FilePolicyStore;` in `backends/foundation_cedar/src/storage/mod.rs` and `src/lib.rs` with `#[cfg(not(target_family = "wasm"))]`.
- Add `foundation_auth = { workspace = true, default-features = false }` to `backends/foundation_cedar/Cargo.toml`.
- Add `wasm = "enforce"` to `[packages.foundation_cedar]` in `ci/packages.toml`.
- **`CedarPolicyLimits`**: configurable `max_policy_bytes` (default `65_536`) and `max_ast_depth` (default `32`).
- **`CedarAuthorizer`**:
  - Validates byte length `<= limits.max_policy_bytes`, parses Cedar syntax, and walks the parsed policy AST to enforce depth `<= limits.max_ast_depth`.
  - Rejects any oversized, overly deep, or syntactically invalid policy with `CedarError`.
  - Evaluates `Audience::permits` and non-empty subject first.
  - Resolves precedence strictly as `forbid` (`Deny`) > `RequireApproval` > `permit` (`Allow`).
  - Parses `@require_approval` annotations (`target_scope`, `reason`, `expires_at_ms` or `ttl_ms`); any missing, empty, or invalid field fails closed with `AuthDecision::Deny`.

### 4. Server boundary, hooks, HTTP/JSON, and Protobuf (`foundation_durables`)

- **Optional authorizer on both servers**:
  - `PromiseServer::with_authorizer(Arc<dyn Authorizer>)`, `PromiseServer::with_routing_table(ActionRoutingTable)`, and `PromiseServer::routing(&self) -> &ActionRoutingTable`.
  - `NativeStreamServerBuilder::with_authorizer(Arc<dyn Authorizer>)` and `StreamWorkerHost::with_authorizer(Arc<dyn Authorizer>)`.
  - When no authorizer is attached, general requests proceed, while `decide_approval` still enforces `PrincipalKind::Human` and rejects self-approval.
- **Standard `"approval-requests"` durable stream**:
  - Add `HookSubscription::ApprovalRequestsStream`, `ServerEvent::ApprovalRequested(ApprovalRequest)`, and `PromiseServer::with_approval_stream_vfs(Arc<dyn DurableStreamVfs>)`.
  - Uses stream name `"approval-requests"`.
- **Fail-closed audit door**:
  - Every `Deny` records `AuthorizationDenied` with caller principal, action name, reason, and timestamp, and zero target existence details.
  - Existing-target `Write`/`Destructive` checks target existence after `Allow`; creation `Write` skips existence check.
  - Records `pending` audit before running `Write`/`Destructive` (aborting unchanged on failure), then transitions to `succeeded` or `failed`; if that post-mutation update fails, keeps `pending` and returns `PromiseServerError::AuditFailure`.
  - Authorized `Read` skips audit recording.
- **Approval decision and single-use consumption**:
  - `PromiseServer::decide_approval(caller, approval_id, decision)` and `PromiseServer::get_approval(caller, approval_id)`.
  - HTTP/JSON routes: `POST /v1/approvals/:id/decide` and `GET /v1/approvals/:id`.
  - Protobuf RPCs: `DecideApproval` and `GetApproval` on `service PromiseService`.
  - Verified zero-collision Protobuf tags in `backends/foundation_durables/proto/ewe/promise/v1/promise.proto`:
    - `AuditEventType`: `16..=19` (`APPROVAL_REQUESTED`, `APPROVAL_GRANTED`, `APPROVAL_DENIED`, `AUTHORIZATION_DENIED`).
    - `PromiseErrorKind`: `46..=57` (`INVALID_SCOPE`, `SCOPE_MISMATCH`, `AUTHORIZATION_DENIED`, `APPROVAL_REQUIRED`, `APPROVAL_NOT_FOUND`, `APPROVAL_INVALID`, `APPROVAL_EXPIRED`, `APPROVAL_ALREADY_DECIDED`, `APPROVAL_CONSUMED`, `SELF_APPROVAL_FORBIDDEN`, `ROUTING_MUTATION_FORBIDDEN`, `AUDIT_FAILURE`).
    - `Promise`: `optional string scope = 26;`.
    - `PromiseHandle`: `optional string scope = 16;`.
    - `PromiseErrorDetail`: `approval_id = 13`, `target_scope = 14`, `approval_reason = 15`, `approval_expires_at_ms = 16`.
    - `CreatePromiseRequest`: `optional string scope = 17;`, `optional string approval_id = 18;`.
    - `CreateTaskRequest`: `optional string scope = 18;`, `optional string approval_id = 19;`.
    - `LockTaskRequest`: `optional string worker_scope = 4;`.
    - `PollPendingTaskRequest`: `optional string worker_scope = 2;`.
    - `WorkerRegistration`: `optional string scope = 7;`.
    - `RegisterWorkerRequest`: `optional string scope = 6;`.
    - `GetByIdRequest` / `GetByNameRequest`: `optional string worker_scope = 2;`.

## Trait shapes and public signatures

This section defines compact interface shapes for all four crates.

### 1. `foundation_core` (routing, scope, approvals, audit)

```rust
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionTarget {
    #[default]
    Local,
    Remote,
}

pub trait ActionDescriptor: Send + Sync {
    fn action_name(&self) -> &str;
    fn version(&self) -> &str;
    fn scope(&self) -> Option<&str> { None }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedAction {
    pub action_name: String,
    pub version: String,
    pub scope: Option<String>,
}

impl NamedAction {
    pub fn new(action_name: impl Into<String>, version: impl Into<String>) -> Self;
    pub fn with_scope(self, scope: impl Into<String>) -> Self;
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutingRulesSnapshot {
    pub default_target: ExecutionTarget,
    pub exact_rules: BTreeMap<String, ExecutionTarget>,
    pub prefix_rules: BTreeMap<String, ExecutionTarget>,
}

#[derive(Clone, Debug)]
pub struct ActionRoutingTable { /* Arc<RwLock<RoutingTableState>> */ }

impl ActionRoutingTable {
    pub fn new(default_target: ExecutionTarget) -> Self;
    pub fn snapshot(&self) -> RoutingRulesSnapshot;
    pub fn default_target(&self) -> ExecutionTarget;
    pub fn set_default_target(&self, target: ExecutionTarget);
    pub fn set_route(&self, pattern: impl Into<String>, target: ExecutionTarget) -> Result<(), PromiseStoreError>;
    pub fn remove_route(&self, pattern: &str) -> Result<bool, PromiseStoreError>;
    pub fn target_for(&self, action_name: &str) -> ExecutionTarget;
    pub fn resolve(&self, action_name: &str, override_target: Option<ExecutionTarget>) -> ExecutionTarget;
    pub fn read_only_view(&self) -> ReadOnlyRoutingTable;
}

#[derive(Clone, Debug)]
pub struct ReadOnlyRoutingTable { /* Arc<RwLock<RoutingTableState>> */ }

impl ReadOnlyRoutingTable {
    pub fn snapshot(&self) -> RoutingRulesSnapshot;
    pub fn default_target(&self) -> ExecutionTarget;
    pub fn target_for(&self, action_name: &str) -> ExecutionTarget;
    pub fn resolve(&self, action_name: &str, override_target: Option<ExecutionTarget>) -> ExecutionTarget;
    pub fn set_default_target(&self, target: ExecutionTarget) -> Result<(), PromiseStoreError>;
    pub fn set_route(&self, pattern: impl Into<String>, target: ExecutionTarget) -> Result<(), PromiseStoreError>;
    pub fn remove_route(&self, pattern: &str) -> Result<bool, PromiseStoreError>;
}

// Exposed on `DurableTaskClient<T>`:
// pub fn routing(&self) -> &ActionRoutingTable;
//
// `TaskContext` exposes no mutable `routing()` handle:
// callers override one call via `ctx.create(...).with_execution(target)`.
// `ReadOnlyRoutingTable` mutation methods always return `PromiseStoreError::RoutingMutationForbidden`.

pub fn normalize_and_validate_action_scope(
    raw: &str,
    max_bytes: usize,
) -> Result<String, PromiseStoreError>;

pub fn scope_matches_filter(task_scope: Option<&str>, worker_scope: Option<&str>) -> bool;
pub fn is_scope_equal_or_narrower(candidate: &str, granted: &str) -> bool;

// Added field on `Promise`:
// pub scope: Option<String>;
// Added method on `DurableWorker` / `WorkerConfig`:
// pub fn with_scope(self, scope: impl Into<String>) -> Result<Self, ErrorTrace<WorkerError>>;
// Added per-call override on `create()` builder:
// pub const fn with_execution(self, target: ExecutionTarget) -> Self;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Denied,
    Consumed,
    Expired,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalRequest {
    pub approval_id: String,
    pub requester_kind: String,
    pub requester_subject: String,
    pub action_name: String,
    pub target_scope: String,
    pub reason: String,
    pub expires_at_ms: u64,
    pub status: ApprovalStatus,
    pub granted_scope: Option<String>,
    pub granted_expires_at_ms: Option<u64>,
    pub decided_by_subject: Option<String>,
    pub decision_reason: Option<String>,
    pub created_at_ms: u64,
    pub updated_at_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "decision", rename_all = "snake_case")]
pub enum ApprovalDecision {
    Approved {
        granted_scope: String,
        granted_expires_at_ms: u64,
        reason: Option<String>,
    },
    Denied {
        reason: String,
    },
}

// Added variants on `AuditEventType`:
// ApprovalRequested,
// ApprovalGranted,
// ApprovalDenied,
// AuthorizationDenied,
```

### 2. `foundation_auth` (Wasm-safe authorization boundary)

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrincipalKind {
    Human,
    Agent,
    Worker,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    Read,
    Write,
    Destructive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Audience {
    Human,
    Agent,
    Worker,
    Any,
}

impl Audience {
    pub const fn permits(self, kind: PrincipalKind) -> bool;
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityRule {
    pub action_pattern: String,
    pub action_kinds: Vec<ActionKind>,
    pub scope_prefix: Option<String>,
    pub decision: AuthDecision,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthRequest {
    pub principal_kind: Option<PrincipalKind>,
    pub subject: String,
    pub action_name: String,
    pub action_kind: ActionKind,
    pub audience: Audience,
    pub resource_scope: Option<String>,
    pub now_ms: u64,
    pub approval_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AuthDecision {
    Allow,
    Deny {
        reason: String,
    },
    RequireApproval {
        target_scope: String,
        reason: String,
        expires_at_ms: u64,
    },
}

pub type AuthzFuture<'a> = Pin<Box<dyn Future<Output = AuthDecision> + Send + 'a>>;

pub trait Authorizer: Send + Sync {
    fn authorize<'a>(&'a self, request: &'a AuthRequest) -> AuthzFuture<'a>;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct AllowAllAuthorizer;

impl Authorizer for AllowAllAuthorizer { /* permits valid subject + audience */ }

#[derive(Clone, Debug, Default)]
pub struct ScopeAuthorizer { /* ordered Vec<CapabilityRule> */ }

impl ScopeAuthorizer {
    pub fn new(rules: Vec<CapabilityRule>) -> Self;
    pub fn with_rule(self, rule: CapabilityRule) -> Self;
}

impl Authorizer for ScopeAuthorizer { /* audience -> fail-closed rules */ }
```

### 3. `foundation_cedar` (native + Wasm bounded Cedar authorizer)

```rust
// In `backends/foundation_cedar/src/storage/mod.rs` and `src/lib.rs`:
// #[cfg(not(target_family = "wasm"))]
// pub mod file_store;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CedarPolicyLimits {
    pub max_policy_bytes: usize,
    pub max_ast_depth: usize,
}

impl Default for CedarPolicyLimits {
    fn default() -> Self; // max_policy_bytes: 65_536, max_ast_depth: 32
}

impl CedarPolicyLimits {
    pub const fn with_max_policy_bytes(self, max_policy_bytes: usize) -> Self;
    pub const fn with_max_ast_depth(self, max_ast_depth: usize) -> Self;
}

pub struct CedarAuthorizer { /* CedarEngine + CedarPolicyLimits + parsed approval annotations */ }

impl CedarAuthorizer {
    pub fn from_policy_str(
        policy_text: &str,
        limits: CedarPolicyLimits,
    ) -> Result<Self, CedarError>;
    pub fn from_schema_and_policy(
        schema_text: &str,
        policy_text: &str,
        limits: CedarPolicyLimits,
    ) -> Result<Self, CedarError>;
    pub const fn limits(&self) -> CedarPolicyLimits;
}

impl foundation_auth::Authorizer for CedarAuthorizer {
    // Enforces subject + audience first, then forbid > RequireApproval > permit.
    // Invalid @require_approval annotations fail closed with AuthDecision::Deny.
}
```

### 4. `foundation_durables` (server boundary, streams, approvals, audit door)

```rust
// Added variant on `HookSubscription`:
// ApprovalRequestsStream,

// Added variant on `ServerEvent`:
// ApprovalRequested(ApprovalRequest),

// Added builders and endpoints on `PromiseServer<S>`:
impl<S: PromiseStore> PromiseServer<S> {
    pub fn with_authorizer(self, authorizer: Arc<dyn Authorizer>) -> Self;
    pub fn with_routing_table(self, routing: ActionRoutingTable) -> Self;
    pub fn with_approval_stream_vfs(self, vfs: Arc<dyn DurableStreamVfs>) -> Self;
    pub fn routing(&self) -> &ActionRoutingTable;
    pub async fn get_approval(
        &self,
        caller: &AuthPrincipal,
        approval_id: &str,
    ) -> Result<ApprovalRequest, PromiseServerError>;
    pub async fn decide_approval(
        &self,
        caller: &AuthPrincipal,
        approval_id: &str,
        decision: ApprovalDecision,
    ) -> Result<ApprovalRequest, PromiseServerError>;
}

// Added HTTP/JSON routes in `HTTP_JSON_ROUTES`:
// "/v1/approvals/:id"        (GET)
// "/v1/approvals/:id/decide" (POST)

// Added builder methods on durable stream servers:
impl NativeStreamServerBuilder {
    pub fn with_authorizer(self, authorizer: Arc<dyn Authorizer>) -> Self;
}

impl StreamWorkerHost {
    pub fn with_authorizer(self, authorizer: Arc<dyn Authorizer>) -> Self;
}
```

## Code layout

- `backends/foundation_core/src/durable/promises/shared/`:
  - `routing.rs`: `ExecutionTarget`, `ActionRoutingTable`, `ReadOnlyRoutingTable`, `RoutingRulesSnapshot`, `NamedAction`.
  - `scope.rs`: `normalize_and_validate_action_scope`, `scope_matches_filter`, `is_scope_equal_or_narrower`.
  - `types.rs`, `error.rs`, `store.rs`, `client.rs`, `worker.rs`, `memory.rs`: `ActionDescriptor`, unified `create()`, `Promise.scope`, `DurableWorker::with_scope`, `ApprovalRequest`, `ApprovalStatus`, `ApprovalDecision`, `GuardAuditEntry`, and new `AuditEventType` variants.
  - `tests/`: unit and integration tests for routing, scope filtering, and memory approval/audit state machines.
- `backends/foundation_auth/`:
  - `src/authz/mod.rs`, `src/lib.rs`: Wasm-safe `Authorizer`, `AllowAllAuthorizer`, `ScopeAuthorizer`, `PrincipalKind`, `ActionKind`, `Audience`, `CapabilityRule`, `AuthRequest`, `AuthDecision`.
  - `tests/authz_tests.rs`: audience symmetry, fail-closed defaults, and scope rule tests.
- `backends/foundation_cedar/`:
  - `Cargo.toml`, `src/lib.rs`, `src/storage/mod.rs`, `src/authz/mod.rs`: Wasm gate on `file_store.rs`, `CedarPolicyLimits`, `CedarAuthorizer`.
  - `tests/cedar_authorizer_tests.rs`: native and Wasm parity, precedence, size/depth bounds, and annotation validation tests.
- `backends/foundation_db/`:
  - `src/stores/durable_promises/sqlite/migrations/durable_promises_sqlite/0002_action_routing_scope_and_auth.sql` and `sqlite/store.rs`.
  - `src/stores/durable_promises/postgres/migrations/durable_promises_postgres/0002_action_routing_scope_and_auth.sql` and `postgres/store.rs`.
  - `tests/`: SQLite and PostgreSQL contract tests for scope filtering, approvals, and guard audits.
- `backends/foundation_durables/`:
  - `Cargo.toml`: add `foundation_auth = { workspace = true, default-features = false }`.
  - `proto/ewe/promise/v1/promise.proto` and `src/promises/core/{codec,config,server}.rs`.
  - `src/promises/hooks/{types,streams,router}.rs`: `HookSubscription::ApprovalRequestsStream`, `"approval-requests"` stream.
  - `src/promises/http/mod.rs`: `GET /v1/approvals/:id` and `POST /v1/approvals/:id/decide`.
  - `src/streams/native/mod.rs` and `src/streams/worker/mod.rs`: optional `Arc<dyn Authorizer>` and fail-closed audit door.
  - `tests/acceptance/action_routing_scope_and_auth.rs`: full executable specification suite.
- `ci/packages.toml`: add `wasm = "enforce"` under `[packages.foundation_cedar]`.

All tests live under `tests/` with zero inline `#[cfg(test)]` modules.

## Implementation steps

1. **T1 (`foundation_core`)**: Add `ExecutionTarget`, `ActionDescriptor`, `NamedAction`, `ActionRoutingTable`, `ReadOnlyRoutingTable`, shared scope validator, `Promise.scope`, `DurableWorker::with_scope`, approval types, guard audit types, and new `AuditEventType` variants; update `MemoryPromiseStore` and `client.rs`/`worker.rs`.
2. **T2 (`foundation_auth`)**: Implement Wasm-safe `authz` module (`PrincipalKind`, `ActionKind`, `Audience`, `CapabilityRule`, `AuthRequest`, `AuthDecision`, `Authorizer`, `AllowAllAuthorizer`, `ScopeAuthorizer`) and unit tests.
3. **T3 (`foundation_cedar` + `ci/packages.toml`)**: Gate `file_store.rs` for non-Wasm, implement `CedarPolicyLimits` and `CedarAuthorizer` (`forbid > RequireApproval > permit`, size/AST depth bounds, fail-closed approval annotations), and enforce `wasm = "enforce"` in `ci/packages.toml`.
4. **T4 (`foundation_db`)**: Add SQLite and PostgreSQL `0002_action_routing_scope_and_auth.sql` migrations and implement underscore-safe scope filtering, atomic approval transitions, and guard audit persistence.
5. **T5 (`foundation_durables`)**: Wire optional `Arc<dyn Authorizer>` onto `PromiseServer`, `NativeStreamServer`, and `StreamWorkerHost`; add `HookSubscription::ApprovalRequestsStream` and `.with_approval_stream_vfs(...)`; implement fail-closed audit door, `AuthorizationDenied` auditing, `decide_approval` / `get_approval`, HTTP/JSON routes, and additive `promise.proto` tags.
6. **T6 (Acceptance and cross-host verification)**: Implement and run the full acceptance suite across macOS, Dark Tower / Kiri Linux, and Wasm (`wasm32-unknown-unknown`) with `clippy --all-targets -- -D warnings`.

## Executable specification

```text
acceptance-source: backends/foundation_durables/tests/acceptance/action_routing_scope_and_auth.rs
acceptance-package: foundation_durables
acceptance-target: action_routing_scope_and_auth
```

| Scenario | Rust test |
| --- | --- |
| Unified creation runs a typed action locally by default | `routing::unified_creation_runs_typed_action_locally_by_default` |
| Unified creation runs a raw named action remotely when the client defaults to remote | `routing::unified_creation_runs_raw_named_action_remotely_when_client_defaults_to_remote` |
| Per-call target override beats an exact action name routing rule | `routing::per_call_target_override_beats_exact_action_name_rule` |
| Exact action name routing rule overrides a matching category prefix rule | `routing::exact_action_name_rule_overrides_category_prefix_rule` |
| Longest dot-delimited category prefix beats a shorter prefix | `routing::longest_dot_delimited_category_prefix_beats_shorter_prefix` |
| Category prefix boundary matches dotted children and rejects non-dotted prefix collisions | `routing::category_prefix_boundary_matches_dotted_children_and_rejects_collisions` |
| Server routing rules do not override client-dispatched actions | `routing::server_routing_rules_do_not_override_client_dispatched_actions` |
| Server routing rules apply when the server dispatches actions itself | `routing::server_routing_rules_apply_when_server_dispatches_itself` |
| Updating a routing rule at runtime changes routing for later creations | `routing::updating_routing_rule_at_runtime_changes_later_creations` |
| Deleting a routing rule at runtime restores the fallback target | `routing::deleting_routing_rule_at_runtime_restores_fallback_target` |
| Concurrent routing rule inspections and updates observe consistent rule sets | `routing::concurrent_routing_rule_inspections_and_updates_observe_consistent_sets` |
| A running durable action overrides execution for one child creation without changing shared rules | `routing::running_action_overrides_child_without_changing_shared_rules` |
| A worker attempt to mutate shared routing rules fails with an error | `routing::worker_attempt_to_mutate_shared_routing_rules_fails` |
| A running durable action attempt to mutate shared routing rules fails with an error | `routing::running_action_attempt_to_mutate_shared_routing_rules_fails` |
| Creating a promise without a scope defaults its scope to none | `scope::creating_promise_without_scope_defaults_to_none` |
| Creating a promise with a valid dotted scope preserves that scope | `scope::creating_promise_with_valid_dotted_scope_preserves_scope` |
| Promise creation rejects a scope with invalid characters or dot placement | `scope::promise_creation_rejects_invalid_characters_or_dot_placement` |
| Promise creation rejects a scope exceeding the configured maximum length | `scope::promise_creation_rejects_scope_exceeding_max_length` |
| Worker configuration rejects an invalid scope using the same validator | `scope::worker_configuration_rejects_invalid_scope` |
| A scoped worker polls and claims exact-scope and dotted-prefix tasks while other scopes stay invisible | `scope::scoped_worker_polls_exact_and_prefix_tasks_only` |
| A scoped worker direct lookup by identifier rejects an out-of-scope task | `scope::scoped_worker_direct_lookup_rejects_out_of_scope_task` |
| A scoped worker direct lookup by identifier rejects an unscoped task | `scope::scoped_worker_direct_lookup_rejects_unscoped_task` |
| A scoped worker direct lookup by identifier rejects a parent-scoped task | `scope::scoped_worker_direct_lookup_rejects_parent_scoped_task` |
| An unscoped worker polls and claims only unscoped tasks while scoped tasks stay invisible | `scope::unscoped_worker_polls_only_unscoped_tasks` |
| An unscoped worker direct lookup by identifier rejects a scoped task | `scope::unscoped_worker_direct_lookup_rejects_scoped_task` |
| Human audience allows a Human principal when policy permits | `authz::human_audience_allows_human_principal` |
| Human audience denies an Agent principal even when a policy would permit | `authz::human_audience_denies_agent_principal` |
| Human audience denies a Worker principal even when a policy would permit | `authz::human_audience_denies_worker_principal` |
| Agent audience allows an Agent principal when policy permits | `authz::agent_audience_allows_agent_principal` |
| Agent audience denies a Human principal even when a policy would permit | `authz::agent_audience_denies_human_principal` |
| Agent audience denies a Worker principal even when a policy would permit | `authz::agent_audience_denies_worker_principal` |
| Worker audience allows a Worker principal when policy permits | `authz::worker_audience_allows_worker_principal` |
| Worker audience denies a Human principal even when a policy would permit | `authz::worker_audience_denies_human_principal` |
| Worker audience denies an Agent principal even when a policy would permit | `authz::worker_audience_denies_agent_principal` |
| Any audience allows Human, Agent, and Worker principals when policy permits | `authz::any_audience_allows_all_principals` |
| Missing authorization rules fail closed with Deny | `authz::missing_authorization_rules_fail_closed` |
| Missing principal identity fails closed with Deny | `authz::missing_principal_identity_fails_closed` |
| Empty subject identity fails closed with Deny | `authz::empty_subject_identity_fails_closed` |
| A denied caller receives Deny with a non-empty reason | `authz::denied_caller_receives_deny_with_reason` |
| An unauthorized caller receives the exact same opaque Deny response for existing and missing promise targets | `audit::unauthorized_caller_receives_identical_opaque_deny_for_existing_and_missing` |
| Denied requests record an AuthorizationDenied audit entry without checking target existence | `audit::denied_requests_record_authorization_denied_without_existence_check` |
| An authorized caller requesting a missing target receives a missing-target rejection | `audit::authorized_caller_missing_target_receives_not_found` |
| A Read action completes without recording an audit entry | `audit::read_action_skips_audit_recording` |
| A creation Write mutation skips target existence checks and records pending then succeeded audit | `audit::creation_write_skips_existence_and_records_pending_then_succeeded` |
| A Write mutation on an existing target records a pending audit entry and transitions it to succeeded | `audit::existing_write_records_pending_then_succeeded` |
| A Write mutation aborts without mutating state when audit recording fails | `audit::write_aborts_when_pending_audit_fails` |
| A Destructive mutation records a pending audit entry and transitions it to succeeded | `audit::destructive_records_pending_then_succeeded` |
| A Destructive mutation aborts without mutating state when audit recording fails | `audit::destructive_aborts_when_pending_audit_fails` |
| A failed mutation transitions its pending audit entry to failed | `audit::failed_mutation_transitions_pending_to_failed` |
| A failed post-mutation audit update keeps the pending audit entry and reports the audit-update error | `audit::failed_post_mutation_audit_update_keeps_pending_and_reports_error` |
| A server crash during mutation execution leaves the audit entry pending | `audit::server_crash_leaves_audit_entry_pending` |
| RequireApproval blocks the mutation, records an audited pending request, publishes to approval-requests, and returns ApprovalRequired | `approvals::require_approval_blocks_audits_publishes_and_returns_approval_required` |
| RequireApproval hides target existence for existing and missing targets | `approvals::require_approval_hides_target_existence` |
| RequireApproval fails closed and leaves no orphaned Pending request when recording ApprovalRequested fails | `approvals::require_approval_rolls_back_when_audit_fails` |
| RequireApproval fails closed and leaves no orphaned Pending request when publishing to approval-requests fails | `approvals::require_approval_rolls_back_when_stream_publish_fails` |
| A Human principal approves a pending request with equal or narrower dotted scope and records ApprovalGranted | `approvals::human_approves_with_narrower_scope_and_audits` |
| A Human principal denies a pending request with a non-empty reason and records ApprovalDenied | `approvals::human_denies_with_reason_and_audits` |
| Denying a pending approval request with an empty reason fails | `approvals::denying_with_empty_reason_fails` |
| An Agent principal attempting to decide an approval request receives Deny even when no authorizer attaches | `approvals::agent_decide_approval_denied_even_without_authorizer` |
| A Worker principal attempting to decide an approval request receives Deny even when no authorizer attaches | `approvals::worker_decide_approval_denied_even_without_authorizer` |
| Decide approval checks the attached authorizer policy and rejects an unauthorized Human principal | `approvals::decide_approval_checks_attached_authorizer_for_human` |
| A Human requester attempting to approve their own request is rejected | `approvals::human_self_approval_is_rejected` |
| Approving a request with a wider or non-dotted target scope fails | `approvals::approving_wider_or_non_dotted_scope_fails` |
| Approving a request with a later expiry time fails | `approvals::approving_later_expiry_fails` |
| Deciding an already-decided approval request fails | `approvals::deciding_already_decided_request_fails` |
| Deciding an expired approval request fails | `approvals::deciding_expired_request_fails` |
| An approval decision fails closed when audit recording fails | `approvals::approval_decision_fails_closed_when_audit_fails` |
| Original requester executes an approved action once and transitions the approval to Consumed | `approvals::original_requester_executes_once_and_consumes_approval` |
| Replaying a consumed approval identifier is rejected | `approvals::replaying_consumed_approval_is_rejected` |
| Resubmitting an approved request after granted expiry is rejected as Expired | `approvals::resubmitting_after_granted_expiry_is_rejected_as_expired` |
| A different requester using another caller approval identifier is rejected | `approvals::different_requester_using_approval_id_is_rejected` |
| Resubmitting an approved request for a different action is rejected | `approvals::resubmitting_for_different_action_is_rejected` |
| Resubmitting an approved request with a scope wider than granted scope is rejected | `approvals::resubmitting_with_wider_scope_is_rejected` |
| A durable promise server with no authorizer attached allows incoming requests | `servers::promise_server_without_authorizer_allows_requests` |
| A durable stream server with no authorizer attached allows incoming requests | `servers::stream_server_without_authorizer_allows_requests` |
| A durable stream server with an authorizer allows a permitted stream request | `servers::stream_server_with_authorizer_allows_permitted_request` |
| A durable stream server with an authorizer denies an unauthorized stream request | `servers::stream_server_with_authorizer_denies_unauthorized_request` |
| A durable stream server hides target existence from unauthorized callers | `servers::stream_server_hides_target_existence` |
| A durable stream server aborts a write mutation when pending audit recording fails | `servers::stream_server_aborts_write_when_pending_audit_fails` |
| A valid Cedar policy evaluates identically on native and WebAssembly hosts | `cedar::valid_cedar_policy_evaluates_identically_native_and_wasm` |
| Cedar forbid overrides both RequireApproval and permit | `cedar::cedar_forbid_overrides_require_approval_and_permit` |
| Cedar RequireApproval overrides permit when no forbid matches | `cedar::cedar_require_approval_overrides_permit` |
| A Cedar policy with a valid approval-required annotation returns RequireApproval | `cedar::cedar_valid_approval_annotation_returns_require_approval` |
| A Cedar approval annotation missing a valid target scope, reason, or expiry fails closed with Deny | `cedar::cedar_incomplete_approval_annotation_fails_closed` |
| A Cedar policy at the exact configured size and depth boundary loads and evaluates | `cedar::cedar_policy_at_exact_bounds_loads_and_evaluates` |
| The Cedar authorizer rejects a policy exceeding the configured size bound | `cedar::cedar_rejects_policy_exceeding_size_bound` |
| The Cedar authorizer rejects a policy exceeding the configured depth bound | `cedar::cedar_rejects_policy_exceeding_depth_bound` |
| The Cedar authorizer rejects a syntactically malformed policy within size and depth bounds | `cedar::cedar_rejects_malformed_policy_within_bounds` |

## Tests and evidence

| Check or risk | Host and command | Expected result | Evidence |
| --- | --- | --- | --- |
| Auth and Cedar native + Wasm | Mac & Linux: `cargo run --locked --profile uat -p foundation_ci -- run foundation_auth` and `foundation_cedar` | Exit 0 on native and `wasm32-unknown-unknown` | Recorded in `progress.md` |
| Core routing and scope | Mac & Linux: `cargo run --locked --profile uat -p foundation_ci -- run foundation_core` | Exit 0 on native and minimal Wasm runs | Recorded in `progress.md` |
| DB migrations and stores | Mac & Linux: `cargo run --locked --profile uat -p foundation_ci -- run foundation_db` | Exit 0 for SQLite and PostgreSQL contract tests | Recorded in `progress.md` |
| Durables server and acceptance | Mac & Linux: `cargo run --locked --profile uat -p foundation_ci -- run foundation_durables` | Exit 0 with all 88 scenarios passing | Recorded in `progress.md` |
| Strict lint | Mac & Linux: `cargo clippy --workspace --all-targets -- -D warnings` | Exit 0 with zero warnings | Recorded in `progress.md` |

## Risks and rollback

- **Risk: `cedar-policy` pulls native-only dependencies on `wasm32-unknown-unknown`**: mitigate by verifying `cargo check -p foundation_cedar --target wasm32-unknown-unknown` in T3 and enabling `wasm = "enforce"` in `ci/packages.toml`.
- **Risk: SQL `LIKE` treats `_` in scope names as a wildcard**: mitigate by using exact `substr` (SQLite) and `left` (PostgreSQL) prefix checks and testing underscored scopes explicitly.
- **Risk: Orphaned `Pending` approval rows after stream append failure**: mitigate by deleting the `Pending` row on any audit or stream error and asserting zero remaining rows in acceptance tests.
- **Rollback**: all work stays on branch `feat/story-16-action-routing-scope-and-auth`; reverting commits restores prior crates while additive schema changes remain safe for prior readers.

## Owner approval

- Status: Pending owner review of the Story 16 plan set.
- Revision: Initial technical planning on branch `feat/story-16-action-routing-scope-and-auth`.
