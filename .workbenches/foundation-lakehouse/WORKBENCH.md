---
workbench: foundation-lakehouse
created: 2026-12-29
status: active
stack: [rust]
---

# Workbench: foundation-lakehouse

## Purpose

Build a multi-tenant, trait-driven data lakehouse over durable object storage, SQLite metadata, Parquet Medallion zones, and Durable Promises. See the [owner goal](GOAL.md).

## Order

| Step | Unit | Kind | Depends on | Checks |
| --- | --- | --- | --- | --- |
| 01 | [Map the feature matrix](tasks/01-map-the-feature-matrix/task.md) | task | None | 01-feature-map |
| 02 | [Tenant registry and lakehouse layout](stories/01-tenant-registry-and-lakehouse-layout/STORY.md) | story | 01 | 10-stack-rust |
| 03 | [Durable ingestion and deduplication](stories/02-durable-ingestion-and-deduplication/STORY.md) | story | 02 | 10-stack-rust |
| 04 | [Tenant metadata and Bronze Parquet](stories/03-tenant-metadata-and-bronze-parquet/STORY.md) | story | 03 | 10-stack-rust |
| 05 | [Durable Promise pipeline and Medallion zones](stories/04-durable-promise-pipeline-and-medallion-zones/STORY.md) | story | 04 | 10-stack-rust |
| 06 | [Query serving and Apache Iceberg export](stories/05-query-serving-and-iceberg-export/STORY.md) | story | 05 | 10-stack-rust |
| 07 | [Deletions and opt-in crypto-shredding](stories/06-deletions-and-opt-in-crypto-shredding/STORY.md) | story | 06 | 10-stack-rust |

Update this table when the order changes. The coordinator runs the first unit whose prerequisites are complete.

## Skills

Resolve paths from `.agents/ewe-skills/skills/`.

| Skill | Path | Use when |
| --- | --- | --- |
| Lets Begin | `letsbegin/SKILL.md` | Start or resume the workbench. |
| Lets Agent | `letsagent/SKILL.md` | Manage agent sessions and handovers. |
| Lets Begin Task | `letsbegin/tasks/SKILL.md` | Run a task outside a story. |
| Lets Begin Story | `letsbegin/story/SKILL.md` | Discuss and write a story. |
| Spec by Example | `letsbegin/story/spec-by-example/SKILL.md` | Write features and scenarios. |
| Researching | `researching/SKILL.md` | Investigate technical questions. |
| Rust Clean Code | `rust/SKILL.md` | Start Rust work. |
| Rust Clean Implementation | `rust/implementation/SKILL.md` | Write Rust code. |
| Rust Testing Excellence | `rust/testing/SKILL.md` | Write Rust tests. |
| Rust Valtron | `rust/valtron/SKILL.md` | Use or extend Valtron. |
| Rust Valtron Usage | `rust/valtron/usage/SKILL.md` | Use Valtron in sync or async code. |
| Systemic Implementation | `systemic-implementation/SKILL.md` | Choose implementation workflow. |
| Systemic Verification | `systemic-verification/SKILL.md` | Verify changes before commits. |
| Lets Improve | `letsimprove/SKILL.md` | Measure and verify performance budgets. |
| Git Workflow | `git-workflow/SKILL.md` | Commit and push verified units. |

## Rust runtime

Unconfirmed

## Gates

- A task check passes before a dependent story starts.
- A research note has approval metadata and a matching user quote before it is recorded.
- The owner agrees to the story, features, and scenarios before technical discussion.
- The owner settles technical decisions before plans use them.
- Keep all feature technical plans in their story `plans/` directory and link them to features.
- The owner explicitly approves feature plans before implementation.
- A feature check passes after each feature.
- A story check passes after each story.
- A fresh agent runs every check.

## Current focus

Initial workbench setup is in progress. Draft and refine `GOAL.md`, `RELEASE.md`, initial research notes, and candidate stories with the owner. See [progress](progress.md).

## Notes

- Reuse `foundation_promise`, `foundation_core::durable`, and `foundation_db` SQLite promise stores (`Turso`, `Libsql`, `Rusqlite`, `D1`, `CfDo`) as the orchestration and storage foundation.
- Keep every core boundary behind a trait: `IngestWal`, `DedupeFilter`, `MetadataStore`, `ObjectStore`, and `Compactor`.
- Keep all limits configurable with documented defaults, never hard-coded constants.
- Follow ASD-STE100 Simplified Technical English (STE) in all workbench documents.
