# Releases

Release grouping, estimates, and deadlines remain open for owner agreement.

## Candidate stories in order

1. **Core durable promises and tasks**: Create promises with or without tasks, enforce deadlines, manage worker leases and fences, and settle state.
2. **Intent-scoped naming and lineage**: Build `{root_name}.{child}` and `{root_name}.{child}::{sub_child}` names, reject dots in roots, prefix tasks with `task:`, and derive stable keys.
3. **Attached documents on promises and tasks**: Support optional `document_blob` and `document_metadata` for inline blobs or external document references.
4. **Durable task client and execution modes**: Create a client over a pluggable transport trait, run locally with `execute`, and dispatch with `schedule`.
5. **Task authoring and version locking**: Define tasks with `#[valtron::durable_task(version = ...)]`, wrap `foundation_context` in `TaskContext`, and reject mismatched worker versions.
6. **Child steps and handles**: Call `ctx.trigger` and `ctx.when_triggered` with localized `TaskContext`, inspect `metadata` before awaiting, and replay idempotently.
