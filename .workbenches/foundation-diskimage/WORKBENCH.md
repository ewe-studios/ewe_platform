---
workbench: foundation-diskimage
created: 2026-12-13
status: active
stack: [rust]
---

# Build a Linux disk image from layers

## Purpose

The [goal](GOAL.md) defines the crate contract. The [story](stories/01-build-image/STORY.md) defines observable results.
`diskimage` owns the completed prototype. `tower_checks` owns the production integration and native checks.

## Order

1. Repair bounded overlay copying on `fix/overlay-bounded-copy`. Submit that change to master for review.
2. Base `feature/foundation-diskimage` on the repair in the same worktree. Submit this workbench and prototype for separate review.
3. [Map the tests](tasks/01-map-the-feature-matrix/task.md). Run [the acceptance scenarios](stories/01-build-image/features/01-compose.md).
4. Compare the prototype with guest extraction. Record evidence against the [release criteria](RELEASE.md).
5. [Integrate the verified builder with sandbox imports](tasks/02-integrate-sandbox-import/task.md).

## Gates

Keep guest extraction available. Keep the [jailed import repair](https://github.com/ewe-studios/ewe_platform/issues/2135) independent.
Require independent review of the examples and test evidence. Treat missing measurements as open.
Require consistency, isolation and performance evidence before the production default reaches master.

## Skills

Use Git Workflow for separate commits and spec-by-example for acceptance checks.
Use Rust Clean Implementation and Rust Testing Excellence for the library and tests.

## Current focus

Complete the approved production importer integration in draft #2240. Use the prototype results as the comparison baseline.

[Progress](progress.md) · [Learnings](learnings.md)
