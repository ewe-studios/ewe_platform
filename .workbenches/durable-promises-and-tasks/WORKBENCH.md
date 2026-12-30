---
workbench: durable-promises-and-tasks
created: 2026-12-21
status: active
stack: [rust]
---

# Durable promises and tasks

## Purpose

See the [owner goal](GOAL.md).

## Order

| Step | Unit | Kind | Depends on | Status |
| --- | --- | --- | --- | --- |
| 01 | [Map the feature matrix](tasks/01-map-the-feature-matrix/task.md) | task | None | complete |
| 02 | Story 1: Core durable promises and tasks | story | 01 | complete (PR #3042) |
| 03 | Story 2: Intent-scoped naming and documents | story | 02 | complete (PR #3044) |
| 04 | Story 3: Durable task client and execution modes | story | 03 | complete (PR #3046) |
| 05 | Story 4: Task authoring and workers | story | 04 | complete |
| 06 | Story 5: Child steps and handles | story | 05 | complete |
| 07 | Story 6: Audit log and history | story | 06 | complete |
| 08 | Story 7: Authoritative durable promise server | story | 07 | complete (live Cloudflare Edge verified) |
| 09 | Story 8: Delayed promises and schedules | story | 08 | complete (PR #3057) |
| 10 | Story 9: Retries and quarantine | story | 09 | complete (PR #3057) |
| 11 | Story 10: Ancestry group identifier | story | 10 | complete (PR #3057) |
| 12 | Story 11: Module and crate alignment (`foundation_core::durable::streams`, `foundation_durables`) | story | 11 | active |

## Skills

Resolve paths from the installed ewe-skills package.

| Skill | Path | Use when |
| --- | --- | --- |
| Lets Begin | `letsbegin/SKILL.md` | Start or resume the workbench. |
| Lets Agent | `letsagent/SKILL.md` | Manage agent sessions. |
| Lets Begin Task | `letsbegin/tasks/SKILL.md` | Run a task. |
| Lets Begin Story | `letsbegin/story/SKILL.md` | Discuss a story. |
| Spec by Example | `letsbegin/story/spec-by-example/SKILL.md` | Write features and scenarios. |
| Researching | `researching/SKILL.md` | Investigate technical questions. |
| Rust Clean Code | `rust/SKILL.md` | Start Rust work. |
| Rust Testing Excellence | `rust/testing/SKILL.md` | Write Rust tests. |
| Rust Clean Implementation | `rust/implementation/SKILL.md` | Write Rust code. |
| Rust Valtron Usage | `rust/valtron/usage/SKILL.md` | Use Valtron in code. |
| Systemic Verification | `systemic-verification/SKILL.md` | Choose verification checks. |
| Git Workflow | `git-workflow/SKILL.md` | Commit and push. |

## Gates

- A task check passes before a dependent story starts.
- The owner agrees to the release order, story, features, examples, and scenarios.
- The owner confirms technical decisions before research notes record them.
- Each research note has approval metadata and a matching user quote.
- The owner approves feature plans and required design assets before implementation.
- The coordinator locks agreed feature documents and executable specifications.
- A fresh agent runs each applicable check in numeric order.
- Feature and story checks pass before the coordinator closes their units.

## Current focus

Stories 1 through 10 are complete, with Stories 8 through 10 tracked in Pull Request (PR) #3057.
Story 11 moves Durable Streams into `foundation_core::durable::streams` and renames `foundation_promise` to `foundation_durables` with `foundation_durables::promises`.
See [progress](progress.md).
