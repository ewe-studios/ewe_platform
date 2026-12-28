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

| Step | Unit | Kind | Depends on | Checks |
| --- | --- | --- | --- | --- |
| 01 | [Map the feature matrix](tasks/01-map-the-feature-matrix/task.md) | task | None | 01-feature-map |
| 02 | [Core durable promises and tasks](stories/01-core-durable-promises-and-tasks/STORY.md) | story | 01 | 01-promise-and-task-lifecycle, 02-story-verification |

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
- The owner agrees to the release order, story, features, examples and scenarios.
- The owner confirms technical decisions before research notes record them.
- Each research note has approval metadata and a matching user quote.
- The owner approves feature plans and required design assets before implementation.
- The coordinator locks agreed feature documents and executable specifications.
- A fresh agent runs each applicable check in numeric order.
- Feature and story checks pass before the coordinator closes their units.

## Current focus

Story 1 Feature 01 (`01-promise-and-task-lifecycle`) is verified across Mac, Kiri Linux, and WebAssembly in PR #3042. Ideate Story 1 Feature 02 (`02-intent-scoped-naming`) with the owner. See [progress](progress.md).
