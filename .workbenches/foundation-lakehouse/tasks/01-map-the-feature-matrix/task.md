---
id: task-01
status: pending
depends-on: []
blocks: [story-01]
checks: [01-feature-map]
---

# Map the feature matrix

## Outcome

The workbench has a complete inventory of relevant workspace crates, Cargo features, existing durable primitives, and test commands for `foundation-lakehouse`.

## Why this is not a story

This task maps existing crates, feature flags, and verification commands for the coordinator and workers. It delivers no end-user behaviour with narratives, laws, and scenarios.

## Dependencies

- None.
- Blocks Story 01 (`01-tenant-registry-and-lakehouse-layout`).

## Steps

1. Inspect root `Cargo.toml`, `ci/packages.toml`, and existing `backends/foundation_*` crates related to storage, databases, promises, and streams.
2. Document workspace dependency versions (Arrow, Parquet, DataFusion, SQLite, libSQL, object store, BLAKE3, Roaring) so new crates follow Rule 17.
3. Record exact build, lint, test, and telemetry check commands for Linux, macOS, and Windows.
4. Save the feature matrix under `.workbenches/foundation-lakehouse/tasks/01-map-the-feature-matrix/feature-matrix.md`.

## Checks

| Check | Command | Expected |
| --- | --- | --- |
| 01-feature-map | `test -s .workbenches/foundation-lakehouse/tasks/01-map-the-feature-matrix/feature-matrix.md` | exit 0; non-empty feature matrix exists |

## Done when

- The feature matrix documents all relevant crates, workspace dependencies, and host test commands.
- Every check passes in a fresh agent.
- `progress.md` and `learnings.md` are current.

## Risks and rollback

- Risk: Missing a workspace dependency version causes duplicate crate versions in `Cargo.lock`. Mitigation: Check root `Cargo.toml` `[workspace.dependencies]` directly.
- Rollback: Remove `feature-matrix.md` and revert the task entry.
