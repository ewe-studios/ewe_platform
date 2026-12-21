---
id: task-01
status: complete
depends-on: []
blocks: []
checks: [01-feature-map]
---

# Map the feature matrix

## Outcome

A feature map records supported foundation_core feature combinations and platform test commands before feature planning.

## Why this is a task

This map gives workers the build and test configuration for the crate.

## Dependencies

- None.

## Steps

1. Read `backends/foundation_core/Cargo.toml` and the package entry in `ci/packages.toml`.
2. Record features, valid combinations, platform commands and known exclusions in `feature-map.md`.
3. Record the commands for Linux and Windows on Dark Tower, and macOS on the Mac.
4. Run the inventory check from the repository root and compare its output with the map.

## Checks

| Check | Command | Expected |
| --- | --- | --- |
| 01-feature-map | `python3 .workbenches/durable-promises-and-tasks/tasks/01-map-the-feature-matrix/check.py` | Exit 0 and print `PASS: foundation_core feature map matches the manifest and package policy.` |

## Done when

- The map covers all declared features, supported platform runs and exclusions.
- The fresh agent compares the map with the inventory and reports the result.
- Progress and learnings are current.

## Risks and rollback

- The package configuration can change. Read it again before running a test.
- Remove this task's map to repeat the inventory.

## Verification

An independent reviewer checks the map on the Mac on 2026-12-21.
The inventory command exits with code 0.
The platform commands and feature groups match the runner source.
This check covers configuration only.
