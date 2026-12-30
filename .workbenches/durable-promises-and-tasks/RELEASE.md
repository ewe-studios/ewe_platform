# Releases

Stories 1 through 10 are complete. Story 11 aligns module and crate names for durable primitives.

## Completed and active stories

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
11. **Module and crate alignment**: Move Durable Streams to `foundation_core::durable::streams` and rename `foundation_promise` to `foundation_durables` with `foundation_durables::promises`.
