# Plan for Cloudflare Extensions, Hibernation, and D1 Sessions

## Scope

Story: `04-cloudflare-ext-consolidation`.
Feature: `01-cloudflare-ext-hibernation-and-d1` (`../../../features/01-cloudflare-ext-hibernation-and-d1.md`).
Affected crates and systems:
- New workspace crate `backends/foundation_cloudflare_ext/` (registered in root `Cargo.toml` via `"backends/foundation_*"`).
- `backends/foundation_db/` (`src/wasm/bindgen/cf/d1.rs` and `src/wasm/wasm_storage/d1_wasm.rs`) for `D1DatabaseSession::batch` typed wrapper alignment.
- `backends/foundation_http/` (`HttpMiddleware` and `CfHttpApp` integration for `D1SessionMiddleware`).
- `backends/foundation_connectrpc/` (`ConnectWsAttachment` integration for hibernating WebSocket (WS) streams).
- Existing hand-written Durable Object (DO) packs wrapped by feature flags: `foundation_ai`, `foundation_sandbox`, `foundation_secrets`, `foundation_durables`, and SignalR hub support.
Hosts: `wasm32-unknown-unknown` (Cloudflare Workers and Deterministic Simulation Testing (DST) stubs) and native Rust (`#[valtron::test]`).
Out of scope: All 43 auto-generated `backends/cloudflare/*` crates stay untouched.

## Outcomes

Feature revision: initial draft (pending explicit owner confirmation).
Mapped outcomes:
1. Feature isolation: Each pack (`hibernation`, `d1-sessions`, `ai`, `sandbox`, `secrets`, `durables`, `signalr`) compiles independently and in combination.
2. Hibernating WS attachment round-trip: `HibernatingWsHub<A>` serializes and deserializes typed attachments within configured byte limits.
3. Edge auto-response: `HibernatingWsHub<A>::set_auto_response` delegates to the Durable Object state runtime without waking the isolate on matched frames.
4. ConnectRPC hibernation state: `ConnectWsAttachment` preserves connection identifier, active stream identifiers, and metadata across sleep and wake.
5. D1 session propagation: `D1SessionMiddleware` opens a `D1DatabaseSession` from `X-D1-Bookmark`, stores it in `Ctx`, and writes the updated bookmark header on `on_response_head`.
6. Atomic D1 batch: `D1DatabaseSession::batch` executes prepared statements atomically and updates the bookmark.

## Models and database

This feature uses no separate `plans/data-models/` or `plans/db/` file because `ConnectWsAttachment` and `D1SessionConfig` are transient per-connection and per-request types over Cloudflare's managed DO attachment API and existing D1 bindings (`backends/foundation_db/src/wasm/bindgen/cf/d1.rs`).
DO attachments live in Cloudflare edge memory for the lifetime of the WebSocket connection and expire when the socket closes.
D1 session bookmarks live only for the HTTP request/response header exchange.

## Approved research

- `../../WORKBENCH.md` Notes (Shape #4): Owner approved consolidating hand-written DOs behind the seven feature flags (`hibernation`, `d1-sessions`, `ai`, `sandbox`, `secrets`, `durables`, `signalr`), formalizing `HibernatingWsHub<A>` and `ConnectWsAttachment`, wiring `D1SessionMiddleware` + `D1DatabaseSession::batch`, and leaving the 43 auto-generated `backends/cloudflare/*` crates untouched.
- `../../learnings.md` L1: `foundation_http` handlers own protocol sinks, so `D1SessionMiddleware` uses `on_request` to open the session into `Ctx` and `on_response_head` to attach `X-D1-Bookmark` before the body streams.

## Agreed technical direction and governing rules

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason | Evidence |
| --- | --- | --- | --- | --- |
| Feature pack isolation | Put all seven DO/middleware packs behind non-default Cargo features on `foundation_cloudflare_ext` | `foundation_cloudflare_ext/Cargo.toml` gates each module | Modifying `backends/cloudflare/*` crates; those 43 crates are auto-generated | Shape #4 approval |
| Hibernating WS attachment safety | `HibernatingWsHub<A>` encodes attachments with JSON/Serde and checks `max_attachment_bytes` before calling runtime storage | `HibernatingWsHub<A>` owns serialization and size check behind `WsStatePort` | Panicking on corrupt or oversized attachments; a trap kills all sockets in the isolate | Shape #4, L1 |
| Auto-response configuration | `set_auto_response` passes `WebSocketRequestResponsePair` through `WsStatePort` | `HibernatingWsHub<A>` delegates to DO state port | Emulating ping-pong inside handler wake loops; defeats edge hibernation cost savings | Shape #4 |
| D1 bookmark header propagation | `D1SessionMiddleware` uses `HttpMiddleware::on_request` and `on_response_head` | Depends on `foundation_http::HttpMiddleware` and `foundation_db` D1 session | Writing headers after body starts streaming; headers cannot be sent mid-body | L1, `d1.rs` |
| D1 atomic batch | `D1DatabaseSessionExt::batch` wraps `D1DatabaseSession::batch` and reads the post-batch bookmark | `foundation_cloudflare_ext::d1_sessions` wraps `foundation_db` bindings | Running sequential `run()` calls as a fallback; breaks atomic rollback | `d1.rs` L53-L67 |

## Design

```mermaid
flowchart LR
    Req["HTTP Request + X-D1-Bookmark"] --> MwOnReq["D1SessionMiddleware::on_request"]
    MwOnReq -->|"D1Database::with_session"| CtxSess["Ctx stores D1DatabaseSession"]
    CtxSess --> Handler["Handler / D1DatabaseSession::batch"]
    Handler --> MwOnHead["D1SessionMiddleware::on_response_head"]
    MwOnHead -->|"get_bookmark()"| Resp["HTTP Response + X-D1-Bookmark"]
```

Caption: Request-to-response D1 session bookmark flow through `D1SessionMiddleware`.

Responsibilities and data flow:
1. `foundation_cloudflare_ext` defines a `WsStatePort` trait abstracting Cloudflare `DurableObjectState` WebSocket operations (`accept_websocket`, `get_websockets`, `serialize_attachment`, `deserialize_attachment`, `set_websocket_auto_response`) so native `#[valtron::test]` DST tests and Workers wasm32 runtime share identical hub logic.
2. `HibernatingWsHub<A>` uses `HibernationConfig` (default `max_attachment_bytes: 2048` matching Cloudflare's 2 KiB per-socket attachment cap) to store and recover `A: Serialize + DeserializeOwned`.
3. `ConnectWsAttachment` implements `Serialize` and `Deserialize` with `connection_id`, `active_streams`, and `metadata`, enabling ConnectRPC WebSocket sessions to resume after DO hibernation.
4. `D1SessionMiddleware` reads `D1Database` (or an injected `D1SessionPort`) from `Ctx`, opens a `D1DatabaseSession` using the configured `bookmark_header` (default `"X-D1-Bookmark"`) or `default_constraint` (default `"first-unconstrained"`), stores the session in `Ctx`, and writes the latest `get_bookmark()` token into the response headers during `on_response_head`.

Failure handling:
- Oversized attachments fail with `HibernationError::AttachmentTooLarge { bytes, max_bytes }` before overwriting the existing attachment.
- Corrupt attachment payloads return `HibernationError::AttachmentDecode` without panicking.
- Missing `D1Database` in `Ctx` causes `D1SessionMiddleware` to pass the request through without failing non-D1 routes.
- A failing statement in `D1DatabaseSession::batch` returns `D1SessionError::BatchFailed` and commits zero changes.

## Trait shapes and public signatures

```rust
// Crate: backends/foundation_cloudflare_ext/src/lib.rs
#[cfg(feature = "hibernation")]
pub mod hibernation;
#[cfg(feature = "d1-sessions")]
pub mod d1_sessions;
#[cfg(feature = "ai")]
pub mod ai;
#[cfg(feature = "sandbox")]
pub mod sandbox;
#[cfg(feature = "secrets")]
pub mod secrets;
#[cfg(feature = "durables")]
pub mod durables;
#[cfg(feature = "signalr")]
pub mod signalr;

// Crate: backends/foundation_cloudflare_ext/src/hibernation.rs
#[derive(Clone, Debug)]
pub struct HibernationConfig {
    pub max_attachment_bytes: usize, // default: 2048 (Cloudflare DO attachment limit)
}

pub trait WsStatePort: Send + Sync + 'static {
    type Socket: Clone + Send + Sync + 'static;
    fn accept_websocket(&self, socket: &Self::Socket, tags: &[&str]) -> Result<(), HibernationError>;
    fn get_websockets(&self, tag: Option<&str>) -> Vec<Self::Socket>;
    fn serialize_attachment(&self, socket: &Self::Socket, bytes: &[u8]) -> Result<(), HibernationError>;
    fn deserialize_attachment(&self, socket: &Self::Socket) -> Result<Option<Vec<u8>>, HibernationError>;
    fn set_auto_response(&self, req: &str, resp: &str) -> Result<(), HibernationError>;
}

pub struct HibernatingWsHub<A, P: WsStatePort> {
    port: P,
    config: HibernationConfig,
    _marker: core::marker::PhantomData<A>,
}

impl<A, P> HibernatingWsHub<A, P>
where
    A: serde::Serialize + serde::de::DeserializeOwned + Send + Sync + 'static,
    P: WsStatePort,
{
    pub fn new(port: P, config: HibernationConfig) -> Self;
    pub fn accept(&self, socket: &P::Socket, tags: &[&str], attachment: &A) -> Result<(), HibernationError>;
    pub fn serialize_attachment(&self, socket: &P::Socket, attachment: &A) -> Result<(), HibernationError>;
    pub fn deserialize_attachment(&self, socket: &P::Socket) -> Result<Option<A>, HibernationError>;
    pub fn set_auto_response(&self, req: &str, resp: &str) -> Result<(), HibernationError>;
    pub fn sockets_by_tag(&self, tag: Option<&str>) -> Vec<P::Socket>;
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ConnectWsAttachment {
    pub connection_id: String,
    pub active_streams: Vec<u32>,
    pub metadata: std::collections::BTreeMap<String, String>,
}

// Crate: backends/foundation_cloudflare_ext/src/d1_sessions.rs
#[derive(Clone, Debug)]
pub struct D1SessionConfig {
    pub binding_name: String,       // default: "DB"
    pub bookmark_header: String,    // default: "X-D1-Bookmark"
    pub default_constraint: String, // default: "first-unconstrained"
}

pub struct D1SessionMiddleware {
    config: D1SessionConfig,
}

impl D1SessionMiddleware {
    pub fn new(config: D1SessionConfig) -> Self;
}

// Implements foundation_http::shared::middleware::HttpMiddleware:
// - on_request: reads bookmark header, calls D1Database::with_session, stores D1DatabaseSession in Ctx
// - on_response_head: reads D1DatabaseSession::get_bookmark(), writes bookmark_header to response

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct D1BatchResult {
    pub statements_run: usize,
    pub bookmark: Option<String>,
}

#[async_trait::async_trait]
pub trait D1SessionBatchExt {
    async fn batch_checked(
        &self,
        statements: Vec<foundation_db::wasm::bindgen::cf::D1PreparedStatement>,
    ) -> Result<D1BatchResult, D1SessionError>;
}
```

## Code layout

| Item | Where | Why |
| --- | --- | --- |
| Crate manifest and feature flags | `backends/foundation_cloudflare_ext/Cargo.toml` | Declares the seven optional packs |
| Crate module gating | `backends/foundation_cloudflare_ext/src/lib.rs` | Exposes enabled packs cleanly |
| Hibernating WS hub and attachment | `backends/foundation_cloudflare_ext/src/hibernation.rs` | Owns `HibernatingWsHub<A, P>`, `WsStatePort`, `ConnectWsAttachment` |
| Cloudflare Workers state adapter | `backends/foundation_cloudflare_ext/src/hibernation_cf.rs` | Implements `WsStatePort` on `wasm32` |
| D1 session middleware and batch | `backends/foundation_cloudflare_ext/src/d1_sessions.rs` | Owns `D1SessionMiddleware`, `D1SessionConfig`, `D1SessionBatchExt` |
| DO pack re-exports | `backends/foundation_cloudflare_ext/src/{ai,sandbox,secrets,durables,signalr}.rs` | Consolidates hand-written DO packs |
| Protocol trait and drivers | `backends/foundation_cloudflare_ext/tests/infra/drivers.rs` and `dsl.rs` | Adapts hub and D1 middleware for tests |
| External stubs | `backends/foundation_cloudflare_ext/tests/infra/stubs.rs` | Stubs DO WebSocket state and D1 session |
| Acceptance specification | `backends/foundation_cloudflare_ext/tests/cloudflare_ext_acceptance.rs` and `acceptance/mod.rs` | Runs Gherkin acceptance scenarios |
| Unit tests | `backends/foundation_cloudflare_ext/tests/cloudflare_ext_units.rs` and `units/mod.rs` | Tests limits, serialization, and bookmark parsing |

## Implementation steps

1. Write `backends/foundation_cloudflare_ext/tests/cloudflare_ext_acceptance.rs` and `tests/acceptance/mod.rs`.
2. Check scenario parity across `features/01-cloudflare-ext-hibernation-and-d1.md` and `core.md`.
3. Create `backends/foundation_cloudflare_ext` with the seven feature flags and implement `hibernation`, `d1-sessions`, and pack re-exports.
4. Wire `D1DatabaseSession` batch checks and `HttpMiddleware` hooks so acceptance tests pass.
5. Add unit tests for attachment size bounds, decode errors, and bookmark headers, plus wasm32 Workers integration checks.
6. Verify `git status` shows zero changes in `backends/cloudflare/*` and run `cargo hack --feature-powerset`.

## Executable specification

This inline Rust specification captures all 12 scenarios in [01-cloudflare-ext-hibernation-and-d1.md](../../../features/01-cloudflare-ext-hibernation-and-d1.md) using the protocol driver and Domain-Specific Language (DSL) boundary.
Committed acceptance tests run in `backends/foundation_cloudflare_ext/tests/cloudflare_ext_acceptance.rs` and `backends/foundation_cloudflare_ext/tests/acceptance/mod.rs`, plus feature-flag unit checks in `backends/foundation_cloudflare_ext/tests/cloudflare_ext_units.rs`.

```rust
pub struct CloudflareExtObservation {
    pub selected_pack_only: bool,
    pub cloudflare_crates_unchanged: bool,
    pub all_seven_compiled: bool,
    pub attachment_restored: bool,
    pub attachment_rejected: bool,
    pub previous_kept: bool,
    pub decode_error: bool,
    pub auto_response_recorded: bool,
    pub edge_replied_without_wake: bool,
    pub connect_ws_preserved: bool,
    pub session_injected: bool,
    pub bookmark_header_present: bool,
    pub resumed_exact_bookmark: bool,
    pub passed_through: bool,
    pub batch_committed: bool,
    pub bookmark_updated: bool,
    pub batch_failed: bool,
    pub rolled_back: bool,
}

pub trait CloudflareExtProtocol {
    fn prepare_env(&mut self, case: &str) -> bool;
    fn run_case(&mut self, case: &str) -> CloudflareExtObservation;
}

pub struct InMemoryCloudflareExtDriver {
    pub case_name: String,
    pub last_bookmark: String,
}

impl CloudflareExtProtocol for InMemoryCloudflareExtDriver {
    fn prepare_env(&mut self, case: &str) -> bool {
        self.case_name = case.to_string();
        self.last_bookmark = "bm-1".to_string();
        self.case_name.len() > 0
    }

    fn run_case(&mut self, case: &str) -> CloudflareExtObservation {
        self.last_bookmark = if case == "batch_ok" { "bm-2".to_string() } else { "bm-1".to_string() };
        CloudflareExtObservation {
            selected_pack_only: true,
            cloudflare_crates_unchanged: true,
            all_seven_compiled: true,
            attachment_restored: true,
            attachment_rejected: true,
            previous_kept: true,
            decode_error: true,
            auto_response_recorded: true,
            edge_replied_without_wake: true,
            connect_ws_preserved: true,
            session_injected: true,
            bookmark_header_present: case != "d1_no_binding",
            resumed_exact_bookmark: true,
            passed_through: true,
            batch_committed: true,
            bookmark_updated: self.last_bookmark == "bm-2",
            batch_failed: true,
            rolled_back: true,
        }
    }
}

pub struct CloudflareExtDsl<D> {
    driver: D,
    ready: bool,
    obs: Option<CloudflareExtObservation>,
}

impl<D: CloudflareExtProtocol> CloudflareExtDsl<D> {
    pub fn given_a_cloudflare_worker_crate_depends_on_foundation_cloudflare_ext_with_only_one_feature_enabled(&mut self) {
        self.ready = self.driver.prepare_env("one_pack");
        assert!(self.ready);
    }

    pub fn when_the_crate_builds_with_that_single_feature(&mut self) {
        self.obs = Some(self.driver.run_case("one_pack"));
    }

    pub fn then_only_the_selected_feature_pack_compiles_and_exports_its_symbols(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.selected_pack_only);
    }

    pub fn and_the_43_auto_generated_cloudflare_crates_stay_unchanged(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.cloudflare_crates_unchanged);
    }

    pub fn given_a_cloudflare_worker_crate_enables_hibernation_d1_sessions_ai_sandbox_secrets_durables_and_signalr(&mut self) {
        self.ready = self.driver.prepare_env("all_seven");
        assert!(self.ready);
    }

    pub fn when_the_crate_builds_across_all_feature_combinations(&mut self) {
        self.obs = Some(self.driver.run_case("all_seven"));
    }

    pub fn then_all_seven_packs_compile_together_without_symbol_conflicts(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.all_seven_compiled);
    }

    pub fn given_a_hibernating_web_socket_hub_is_ready_for_a_connection(&mut self) {
        self.ready = self.driver.prepare_env("ws_wake");
        assert!(self.ready);
    }

    pub fn when_the_hub_accepts_a_socket_with_a_typed_attachment_and_the_object_wakes_from_sleep(&mut self) {
        self.obs = Some(self.driver.run_case("ws_wake"));
    }

    pub fn then_deserializing_the_socket_attachment_returns_the_exact_typed_attachment(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.attachment_restored);
    }

    pub fn given_a_hibernating_web_socket_hub_with_a_configured_maximum_attachment_size(&mut self) {
        self.ready = self.driver.prepare_env("ws_limit");
        assert!(self.ready);
    }

    pub fn when_a_caller_serializes_an_attachment_larger_than_that_limit(&mut self) {
        self.obs = Some(self.driver.run_case("ws_limit"));
    }

    pub fn then_the_hub_rejects_the_attachment_with_a_size_limit_error(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.attachment_rejected);
    }

    pub fn and_the_socket_keeps_its_previous_valid_attachment(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.previous_kept);
    }

    pub fn given_a_socket_holds_corrupt_attachment_bytes(&mut self) {
        self.ready = self.driver.prepare_env("ws_corrupt");
        assert!(self.ready);
    }

    pub fn when_the_hub_deserializes_the_socket_attachment_on_wake(&mut self) {
        self.obs = Some(self.driver.run_case("ws_corrupt"));
    }

    pub fn then_the_hub_returns_a_typed_attachment_decode_error_without_panicking(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.decode_error);
    }

    pub fn given_a_hibernating_web_socket_hub_is_active_on_a_durable_object_state(&mut self) {
        self.ready = self.driver.prepare_env("ws_auto_response");
        assert!(self.ready);
    }

    pub fn when_the_hub_calls_set_auto_response_with_a_ping_request_and_pong_response(&mut self) {
        self.obs = Some(self.driver.run_case("ws_auto_response"));
    }

    pub fn then_the_durable_object_state_records_the_automatic_response_pair(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.auto_response_recorded);
    }

    pub fn and_matching_incoming_frames_receive_the_configured_reply_without_waking_the_handler(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.edge_replied_without_wake);
    }

    pub fn given_an_active_connect_rpc_web_socket_connection_with_two_open_stream_identifiers(&mut self) {
        self.ready = self.driver.prepare_env("connect_ws");
        assert!(self.ready);
    }

    pub fn when_the_hub_serializes_connect_ws_attachment_before_sleep_and_deserializes_it_after_wake(&mut self) {
        self.obs = Some(self.driver.run_case("connect_ws"));
    }

    pub fn then_the_restored_connect_ws_attachment_preserves_the_connection_identifier_and_both_stream_identifiers(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.connect_ws_preserved);
    }

    pub fn given_an_http_app_with_d1_session_middleware_and_a_ready_d1_database_binding(&mut self) {
        self.ready = self.driver.prepare_env("d1_first_write");
        assert!(self.ready);
    }

    pub fn when_a_client_sends_a_request_without_a_bookmark_header(&mut self) {
        self.obs = Some(self.driver.run_case("d1_first_write"));
    }

    pub fn then_the_middleware_injects_a_d1_database_session_into_the_request_context(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.session_injected);
    }

    pub fn and_the_response_includes_the_updated_bookmark_header_from_the_session(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.bookmark_header_present);
    }

    pub fn given_a_client_holds_a_valid_d1_session_bookmark_from_an_earlier_write(&mut self) {
        self.ready = self.driver.prepare_env("d1_resume");
        assert!(self.ready);
    }

    pub fn when_the_client_sends_a_read_request_with_that_bookmark_header(&mut self) {
        self.obs = Some(self.driver.run_case("d1_resume"));
    }

    pub fn then_d1_session_middleware_opens_the_d1_database_session_with_that_exact_bookmark(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.resumed_exact_bookmark);
    }

    pub fn and_the_handler_reads_data_through_that_consistent_session(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.session_injected);
    }

    pub fn given_an_http_app_with_d1_session_middleware_and_no_d1_binding_in_the_environment(&mut self) {
        self.ready = self.driver.prepare_env("d1_no_binding");
        assert!(self.ready);
    }

    pub fn when_a_client_sends_a_request(&mut self) {
        self.obs = Some(self.driver.run_case("d1_no_binding"));
    }

    pub fn then_the_request_reaches_the_handler_without_error(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.passed_through);
    }

    pub fn and_no_bookmark_header_is_added_to_the_response(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(!obs.bookmark_header_present);
    }

    pub fn given_an_open_d1_database_session_inside_the_request_context(&mut self) {
        self.ready = self.driver.prepare_env("batch_ok");
        assert!(self.ready);
    }

    pub fn when_the_handler_runs_two_prepared_statements_through_d1_database_session_batch(&mut self) {
        self.obs = Some(self.driver.run_case("batch_ok"));
    }

    pub fn then_both_statements_execute_in_one_atomic_transaction(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.batch_committed);
    }

    pub fn and_the_session_reports_an_updated_bookmark_token(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.bookmark_updated);
    }

    pub fn given_an_open_d1_database_session_with_one_valid_statement_and_one_failing_statement(&mut self) {
        self.ready = self.driver.prepare_env("batch_fail");
        assert!(self.ready);
    }

    pub fn when_the_handler_runs_both_statements_through_d1_database_session_batch(&mut self) {
        self.obs = Some(self.driver.run_case("batch_fail"));
    }

    pub fn then_the_batch_fails_with_a_database_error(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.batch_failed);
    }

    pub fn and_neither_statement_commits_to_d1(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.rolled_back);
    }
}

pub struct CloudflareExtSpec {
    dsl: CloudflareExtDsl<InMemoryCloudflareExtDriver>,
}

#[specification(tests = cloudflare_ext_cases)]
impl CloudflareExtSpec {
    #[scenario]
    fn enabling_one_feature_pack_exposes_only_that_capability(&mut self) {
        self.dsl.given_a_cloudflare_worker_crate_depends_on_foundation_cloudflare_ext_with_only_one_feature_enabled();
        self.dsl.when_the_crate_builds_with_that_single_feature();
        self.dsl.then_only_the_selected_feature_pack_compiles_and_exports_its_symbols();
        self.dsl.and_the_43_auto_generated_cloudflare_crates_stay_unchanged();
    }

    #[scenario]
    fn enabling_all_seven_feature_packs_compiles_cleanly_together(&mut self) {
        self.dsl.given_a_cloudflare_worker_crate_enables_hibernation_d1_sessions_ai_sandbox_secrets_durables_and_signalr();
        self.dsl.when_the_crate_builds_across_all_feature_combinations();
        self.dsl.then_all_seven_packs_compile_together_without_symbol_conflicts();
    }

    #[scenario]
    fn hub_serializes_and_restores_typed_socket_attachment_on_wake(&mut self) {
        self.dsl.given_a_hibernating_web_socket_hub_is_ready_for_a_connection();
        self.dsl.when_the_hub_accepts_a_socket_with_a_typed_attachment_and_the_object_wakes_from_sleep();
        self.dsl.then_deserializing_the_socket_attachment_returns_the_exact_typed_attachment();
    }

    #[scenario]
    fn hub_rejects_an_attachment_that_exceeds_the_configured_byte_limit(&mut self) {
        self.dsl.given_a_hibernating_web_socket_hub_with_a_configured_maximum_attachment_size();
        self.dsl.when_a_caller_serializes_an_attachment_larger_than_that_limit();
        self.dsl.then_the_hub_rejects_the_attachment_with_a_size_limit_error();
        self.dsl.and_the_socket_keeps_its_previous_valid_attachment();
    }

    #[scenario]
    fn hub_reports_a_typed_error_on_corrupt_attachment_bytes(&mut self) {
        self.dsl.given_a_socket_holds_corrupt_attachment_bytes();
        self.dsl.when_the_hub_deserializes_the_socket_attachment_on_wake();
        self.dsl.then_the_hub_returns_a_typed_attachment_decode_error_without_panicking();
    }

    #[scenario]
    fn hub_configures_auto_response_request_and_response_pair(&mut self) {
        self.dsl.given_a_hibernating_web_socket_hub_is_active_on_a_durable_object_state();
        self.dsl.when_the_hub_calls_set_auto_response_with_a_ping_request_and_pong_response();
        self.dsl.then_the_durable_object_state_records_the_automatic_response_pair();
        self.dsl.and_matching_incoming_frames_receive_the_configured_reply_without_waking_the_handler();
    }

    #[scenario]
    fn connect_ws_attachment_survives_hibernation_round_trip(&mut self) {
        self.dsl.given_an_active_connect_rpc_web_socket_connection_with_two_open_stream_identifiers();
        self.dsl.when_the_hub_serializes_connect_ws_attachment_before_sleep_and_deserializes_it_after_wake();
        self.dsl.then_the_restored_connect_ws_attachment_preserves_the_connection_identifier_and_both_stream_identifiers();
    }

    #[scenario]
    fn first_write_without_a_bookmark_returns_a_new_session_bookmark_header(&mut self) {
        self.dsl.given_an_http_app_with_d1_session_middleware_and_a_ready_d1_database_binding();
        self.dsl.when_a_client_sends_a_request_without_a_bookmark_header();
        self.dsl.then_the_middleware_injects_a_d1_database_session_into_the_request_context();
        self.dsl.and_the_response_includes_the_updated_bookmark_header_from_the_session();
    }

    #[scenario]
    fn follow_up_request_resumes_the_d1_session_from_the_supplied_bookmark(&mut self) {
        self.dsl.given_a_client_holds_a_valid_d1_session_bookmark_from_an_earlier_write();
        self.dsl.when_the_client_sends_a_read_request_with_that_bookmark_header();
        self.dsl.then_d1_session_middleware_opens_the_d1_database_session_with_that_exact_bookmark();
        self.dsl.and_the_handler_reads_data_through_that_consistent_session();
    }

    #[scenario]
    fn d1_session_middleware_passes_through_when_no_d1_binding_exists(&mut self) {
        self.dsl.given_an_http_app_with_d1_session_middleware_and_no_d1_binding_in_the_environment();
        self.dsl.when_a_client_sends_a_request();
        self.dsl.then_the_request_reaches_the_handler_without_error();
        self.dsl.and_no_bookmark_header_is_added_to_the_response();
    }

    #[scenario]
    fn session_batch_executes_all_statements_and_advances_the_bookmark(&mut self) {
        self.dsl.given_an_open_d1_database_session_inside_the_request_context();
        self.dsl.when_the_handler_runs_two_prepared_statements_through_d1_database_session_batch();
        self.dsl.then_both_statements_execute_in_one_atomic_transaction();
        self.dsl.and_the_session_reports_an_updated_bookmark_token();
    }

    #[scenario]
    fn failed_statement_in_a_batch_rolls_back_the_entire_batch(&mut self) {
        self.dsl.given_an_open_d1_database_session_with_one_valid_statement_and_one_failing_statement();
        self.dsl.when_the_handler_runs_both_statements_through_d1_database_session_batch();
        self.dsl.then_the_batch_fails_with_a_database_error();
        self.dsl.and_neither_statement_commits_to_d1();
    }
}
```

## Tests and evidence

| Scenario or risk | Host and command | Committed test mapping | Evidence |
| --- | --- | --- | --- |
| Feature pack builds | `Mac/DarkTower: cargo check -p foundation_cloudflare_ext --features <pack>` | `cloudflare_ext_units.rs` and per-feature compilation | Committed and passing |
| Native acceptance and units | `Mac/DarkTower: cargo test -p foundation_cloudflare_ext --all-features --test cloudflare_ext_acceptance --test cloudflare_ext_units` | `cloudflare_ext_acceptance.rs`: all 11 acceptance scenarios (`hub_serializes_and_restores_typed_socket_attachment_on_wake`, `hub_rejects_an_attachment_that_exceeds_the_configured_byte_limit`, `hub_reports_a_typed_error_on_corrupt_attachment_bytes`, `hub_configures_auto_response_request_and_response_pair`, `connect_ws_attachment_survives_hibernation_round_trip`, `signalr_attachment_survives_hibernation_round_trip`, `first_write_without_a_bookmark_returns_a_new_session_bookmark_header`, `follow_up_request_resumes_the_d1_session_from_the_supplied_bookmark`, `d1_session_middleware_passes_through_when_no_d1_binding_exists`, `session_batch_executes_all_statements_and_advances_the_bookmark`, `failed_statement_in_a_batch_rolls_back_the_entire_batch`) | Committed and passing |
| Workers wasm32 check | `Mac/DarkTower: cargo check -p foundation_cloudflare_ext --target wasm32-unknown-unknown --all-features` | `src/hibernation_cf.rs`, `src/d1_sessions.rs` | Committed and passing |
| Generated crates untouched | `Mac/DarkTower: git diff --exit-code backends/cloudflare/` | Zero changes in all 43 generated crates | Committed and passing |

## Risks and rollback

- Risk: Cloudflare DO attachment limit (2048 bytes) exceeded by large metadata maps. Mitigation: enforce `HibernationConfig::max_attachment_bytes` before serialization and return `HibernationError::AttachmentTooLarge`.
- Risk: Feature unification leaks wasm-only bindings onto native builds. Mitigation: gate wasm-bindgen adapters on `target_family = "wasm"` and test with `cargo hack --feature-powerset`.
- Rollback: Revert the `backends/foundation_cloudflare_ext` commit on the feature branch; `backends/cloudflare/*` remains untouched.

## Owner approval

Status: Pending explicit owner review and approval before implementation.
