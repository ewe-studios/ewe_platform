---
id: task-01
status: pending
depends-on: []
blocks: []
checks: [01-feature-map]
---

# Map the feature matrix

## Outcome

Record the Cargo feature matrix and build-storage commands for every crate touched by `foundation-api-surface` so verification workers run exact feature sets.

## Why this is not a story

This task prepares build and test metadata for workers. It delivers no end-user feature on its own.

## Dependencies

- None.
- Blocks story verification setup.

## Steps

1. Inspect `Cargo.toml` and `ci/packages.toml` for `foundation_http`, `foundation_netio`, `foundation_connectrpc`, `foundation_jsonschema`, `foundation_jsonrpc`, `foundation_macros`, `foundation_codegen`, `foundation_codegentools`, `foundation_logging`, and `foundation_db`.
2. Record the target feature combinations and test commands in `WORKBENCH.md` and `learnings.md`.

## Checks

| Check | Command | Expected |
| --- | --- | --- |
| 01-feature-map | Verify every listed feature exists in its crate `Cargo.toml`. | exit 0; all features verified. |

## Done when

- Feature matrix is verified against `Cargo.toml` and `ci/packages.toml`.
- `progress.md` and `learnings.md` are current.

## Risks and rollback

- Risk: stale feature names break verification commands. Mitigation: check `ci/packages.toml` directly.
- Rollback: revert the task metadata commit.
