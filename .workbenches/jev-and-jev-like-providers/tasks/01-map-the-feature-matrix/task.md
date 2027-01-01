---
id: task-01
status: pending
depends-on: []
blocks: []
checks: [01-feature-map]
---

# Map the feature matrix

## Outcome

The workbench records the affected Rust crates, feature flags, and test commands for `jev-and-jev-like-providers`.

## Why this is not a story

This task maps build and test boundaries for the repository. It delivers no user outcome.

## Dependencies

- None.
- Blocks future stories in this workbench until the crate and feature matrix is known.

## Steps

1. Identify the Rust crates and feature flags that relate to the chosen first story.
2. Record the feature matrix and verification commands in this workbench.

## Checks

| Check | Command | Expected |
| --- | --- | --- |
| 01-feature-map | `python3 -B .workbenches/scenario_gate.py` | exit 0; workbench checks pass |

## Done when

- The crate and feature matrix is recorded.
- Every check passes in a fresh agent.
- `progress.md` and `learnings.md` are current.

## Risks and rollback

- Risk: Missing a feature flag hides compilation failures. Mitigation: Verify all crate features from `Cargo.toml`.
- Rollback: Remove the recorded matrix entries if the scope changes.
