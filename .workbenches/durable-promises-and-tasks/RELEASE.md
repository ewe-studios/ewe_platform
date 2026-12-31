# Releases

All 18 stories are complete and verified.
Stories 1 through 7 merge to `master` in earlier Pull Requests (PRs).
Stories 8 through 18 merge to `master` via PR #3070.
Builders, production durable examples, and durable guides merge to `master` via PR #3073.

## Completed stories

1. **Core durable promises and tasks**: Create promises with or without tasks, enforce deadlines, manage worker leases and fences, and settle state.
2. **Intent-scoped naming and attached documents**: Build `{root_name}.{child}` and `{root_name}.{child}::{sub_child}` names, prefix tasks with `task:`, and store optional inline or external documents.
3. **Durable task client and execution modes**: Create a client over a pluggable transport trait, run locally with `execute`, and dispatch with `schedule`.
4. **Task authoring and version locking**: Define tasks with `#[valtron::durable_task(version = ...)]`, wrap `foundation_context` in `TaskContext`, and reject mismatched worker versions.
5. **Child steps and handles**: Call `ctx.trigger` and `ctx.when_triggered` with localized `TaskContext`, inspect `metadata` before awaiting, and replay idempotently.
6. **Audit log and history**: Record append-only promise and task audit events atomically with cursor pagination across in-memory and Structured Query Language (SQL) stores.
7. **Authoritative durable promise server**: Provide the authoritative promise server, Connect Remote Procedure Call (ConnectRPC) and Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON) routers, native server host, and Cloudflare Worker Durable Object (DO) host.
8. **Delayed promises and schedules**: Support delayed `start_at` execution, recurring cron schedules, native Valtron scheduling, and Cloudflare DO alarm wakeups.
9. **Retries and quarantine**: Classify retryable errors, compute deterministic backoff, and manage per-`(action_name, version, root_scope)` quarantine across stores and transports.
10. **Ancestry group identifier**: Track flat `ancestry_group_id` snapshots and expose `get_ancestry_latest` across stores, `TaskContext`, ConnectRPC, and HTTP JSON routes.
11. **Module alignment and Durable Streams hosts**: Move Durable Streams to `foundation_core::durable::streams`, rename `foundation_promise` to `foundation_durables`, and provide native, Worker, and client Durable Streams hosts.
12. **Cron holiday calendars and active date windows**: Add `HolidayCalendar`, `HolidayPolicy`, and active date windows across `foundation_compact`, `foundation_core`, `foundation_db`, and `foundation_durables`.
13. **External triggers and operational metrics**: Add trigger-gated promises, signed `trigger_promise`, operational Dead-Letter Queue (DLQ) metrics, dead-letter queries, and `TriggerStreamReader`.
14. **Server hooks and durable event streams**: Add paginated promise and audit queries, `QuarantineAlertBridge`, segment-safe `PrefixRouter`, and Valtron `EventQueue`-backed stream event hooks.
15. **Content-Addressed Storage (CAS) document attachments**: Wire opt-in `PromiseDocument::Cas(CasDocumentRef)` across `foundation_core`, `foundation_db`, and `foundation_durables` with zero schema migration.
16. **Action routing, scope isolation, and live authorization**: Add `ActionRoutingTable`, worker scope isolation, `ScopeAuthorizer` and `CedarAuthorizer` enforcement, single-use approvals, and fail-closed mutation auditing.
17. **Durable `agentic_v2` runtime and `agentrpc` v2 facade**: Implement `foundation_ai::agentic_v2` and `foundation_ai_agentrpc::v2` over durable promises, durable streams, bound BLAKE3 approvals, and non-escalating sub-agents.
18. **Comprehensive runnable examples and `cf-promise` showcase**: Add runnable examples in `foundation_core`, `foundation_durables`, and `foundation_ai`, and extend the `cf-promise` native client and documentation for Stories 8 through 16.
