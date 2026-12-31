---
id: story-04
status: draft
release: 02-medallion-pipeline-querying-and-compliance
depends-on: [story-03]
---

# 04 - Durable Promise pipeline and Medallion zones

## Context

- **Durable Promise (`foundation_promise`):** An existing `ewe_platform` primitive with deterministic Version 8 universally unique identifier (UUID) (`UuidV8`) keys, worker leases, monotonic `fence` tokens, `PromiseDocument` checkpoints, cron `Schedule`, and `QuarantinePolicy`.
- **Watermark (`transform_watermarks`):** A SQLite bookmark recording the highest upstream commit sequence that each downstream Silver or Gold job finishes.
- **Silver Zone (`silver/`):** Cleaned, joined, sessionized, and personally identifiable information (PII)-free domain tables built from Bronze.
- **Gold Zone (`gold/`):** Pre-aggregated `rollups/{hourly,daily,monthly}/` and `marts/{mart_name}/` Parquet files kept hot for dashboards and Business Intelligence (BI) tools.

## Rust runtime

Unconfirmed

## Outcome

Linked want in [GOAL.md](../../GOAL.md): execute every asynchronous lakehouse stage as one generic, exact-once Durable Promise offset-range job engine across Landing, Bronze, Silver, Gold, Apache Iceberg export, and retention cleanup.

- **Person:** Pipeline operator and data platform engineer.
- **Situation:** Multiple background jobs flush streams, compact Bronze files, build Silver and Gold tables, rewrite deletes, export Apache Iceberg metadata, and expire old data.
- **Desired outcome:** One reusable Durable Promise job loop runs all seven stages with deterministic idempotency, zero orphan files, crash-safe retries, and targeted dirty-partition rebuilds.

## Settled decisions

- Reuse `foundation_promise`, `foundation_core::durable::shared` (Durable Streams `StreamOffset`), and `foundation_db::stores::durable_promises` instead of building a custom orchestrator or lease manager.
- Use one generic offset-range job loop for all seven pipeline stages: `bronze_flush`, `bronze_compact`, `silver_transform`, `gold_rollup`, `delete_rewrite`, `iceberg_export`, and `retention_vacuum`.
- Enforce exact-once crash safety across Durable Promises and tenant SQLite in three steps:
  1. Name output files deterministically after the promise (`part-{promise_id}.parquet`) so retries overwrite the same key with zero orphans.
  2. Record `promise_id` with a unique constraint inside the Structured Query Language (SQL) commit transaction alongside `transform_watermarks`.
  3. On retry, check SQLite first; if `promise_id` already exists, skip recomputation and immediately settle the promise.
- Store staged Parquet Uniform Resource Identifier (URI) and BLAKE3 hashes in `PromiseDocument::External`, and store mid-job sub-offset checkpoints in `PromiseDocument::Inline` with `expected_document_version` checks.
- Enforce Medallion rules: Bronze stays immutable and replayable; Silver removes PII by default; Gold keeps compact monthly or yearly files hot longer than Bronze.
- Complete Story 9 Remote Procedure Call (RPC) quarantine placeholders in `foundation_promise` (`RemotePromiseTransport` and `promise.proto`) as a prerequisite for remote worker quarantine queries.

## Candidate features for refinement

1. `01-generic-offset-range-promise-runner`: Build the reusable `DurableTask` offset-range runner with deterministic `part-{promise_id}.parquet` naming, `PromiseDocument` checkpoints, and SQLite idempotency guard.
2. `02-bronze-flush-and-compaction-tasks`: Connect Durable Stream `StreamOffset` ranges to Bronze Parquet flushes and core compaction jobs.
3. `03-silver-and-gold-medallion-transforms`: Run Apache DataFusion Silver domain transforms (ads attribution, net sales, sessionized analytics) and Gold `rollups/` plus `marts/` with `transform_watermarks` dirty-partition rebuilds.
4. `04-retention-and-orphan-vacuum-task`: Expire old filters, landing staging, and raw Bronze partitions per tenant registry rules and sweep any unreferenced objects.

## Research

- [01 - `foundation_promise` integration and watermark lineage](research/01-foundation-promise-and-watermarks.md)

## Checks

| Check | Trigger | Status |
| --- | --- | --- |
| 02-docs | after-feature | pending |
| 03-scenario-parity | after-feature | pending |
| 06-spec-lock | after-feature | pending |
| 10-stack-rust | after-story | pending |
