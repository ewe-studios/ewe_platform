---
id: task-01
status: completed
depends-on: []
blocks: [story-00, story-02, story-03]
checks: [01-feature-map]
---

# Map the feature matrix

## Outcome

A feature map records valid `backends/foundation_auth` feature combinations and platform test commands.
The map isolates mutually exclusive and live-service features tracked under GitHub Issue #1549.

## Why this is not a story

Workers need accurate build and test feature sets before they implement stories.
This inventory defines no user-facing narrative or business law.

## Dependencies

- None.
- Blocks `00-platform-ownership`, `02-company-access`, and `03-company-application-sign-in`.

## Steps

1. Read `backends/foundation_auth/Cargo.toml` and the `foundation_auth` entry in `ci/packages.toml`.
2. Record all feature flags, valid combinations, and platform commands in `feature-map.md`.
3. Isolate mutually exclusive features and live-service test features for GitHub Issue #1549.
4. Add `check.py` to verify the map against `Cargo.toml` and `ci/packages.toml`.

## Checks

| Check | Command | Expected |
| --- | --- | --- |
| 01-feature-map | `python3 .workbenches/foundation_auth/tasks/01-map-the-feature-matrix/check.py` | Exit 0; feature map matches manifest and Continuous Integration (CI) policy. |

## Done when

- `feature-map.md` lists all declared features, valid combinations, exclusions, and platform commands.
- The `01-feature-map` check passes in a fresh agent.
- `progress.md` and `learnings.md` are current.

## Risks and rollback

- Risk: `Cargo.toml` or `ci/packages.toml` changes after mapping. Mitigation: run `01-feature-map` before feature work starts.
- Rollback: delete `feature-map.md` and `check.py` from this task directory.
