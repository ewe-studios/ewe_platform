---
workbench: ai-sdk-and-protocol-providers
created: 2026-12-30
status: active
stack: [rust, typescript]
---

# Artificial Intelligence (AI) Software Development Kit (SDK) and protocol providers

## Purpose

Add compliant model providers, coding harnesses, and remote agents to `foundation_ai`.
See the [owner goal](GOAL.md), [candidate releases](RELEASE.md), and [runtime and protocol research](research/01-runtime-and-protocols.md).

## Order

| Step | Unit | Kind | Depends on | Checks |
| --- | --- | --- | --- | --- |
| 00 | [Map the feature matrix](tasks/01-map-the-feature-matrix/task.md) | task | None | 01-feature-map |
| 01 | `01-js-provider-runtime` | story | 00 | 10-stack-rust, 10-stack-typescript |
| 02 | `02-official-js-sdk-providers` | story | 01 | 10-stack-rust, 10-stack-typescript |
| 03 | `03-acp-harness-provider` | story | 00 | 10-stack-rust |
| 04 | `04-a2a-remote-agent-provider` | story | 00 | 10-stack-rust |
| 05 | `05-auth-compliance-and-router-presets` | story | 01, 02, 03, 04 | 10-stack-rust, 10-stack-typescript |

## Skills

Resolve paths from `.agents/ewe-skills/skills/`.

| Skill | Path | Use when |
| --- | --- | --- |
| Lets Begin | `letsbegin/SKILL.md` | Start or resume the workbench. |
| Lets Agent | `letsagent/SKILL.md` | Manage agent sessions and handovers. |
| Lets Begin Task | `letsbegin/tasks/SKILL.md` | Run a task outside a story. |
| Lets Begin Story | `letsbegin/story/SKILL.md` | Discuss and write a story. |
| Spec by Example | `letsbegin/story/spec-by-example/SKILL.md` | Write features, laws, and scenarios. |
| Rust Clean Code | `rust/SKILL.md` | Start Rust implementation and verification. |
| Rust Clean Implementation | `rust/implementation/SKILL.md` | Write Rust code. |
| Rust Testing Excellence | `rust/testing/SKILL.md` | Write Rust tests. |
| Rust Valtron | `rust/valtron/SKILL.md` | Build or connect Valtron streams and tasks. |
| Rust Valtron Usage | `rust/valtron/usage/SKILL.md` | Use Valtron in synchronous or asynchronous code. |
| Systemic Implementation | `systemic-implementation/SKILL.md` | Choose the implementation workflow. |
| Systemic Verification | `systemic-verification/SKILL.md` | Verify changes before commits. |
| Git Workflow | `git-workflow/SKILL.md` | Commit and push verified units. |

## Rust runtime

Use **Valtron** (`#[valtron::test]` or `#[valtron_test]`) for asynchronous execution and streaming.

## Gates

- A task check passes before a dependent story starts.
- The owner agrees to the release order, stories, features, and scenarios before technical design.
- Research notes record settled owner decisions with clear evidence.
- The owner approves each feature plan before implementation starts.
- A fresh agent runs every verification check before a unit closes.

## Current focus

Run workbench setup and Task 01 (`01-map-the-feature-matrix`), then review the [goal](GOAL.md), [releases](RELEASE.md), and [research summary](research/01-runtime-and-protocols.md) with the owner to start Story 01. See [progress](progress.md).
