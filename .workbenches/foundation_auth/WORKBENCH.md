---
workbench: foundation_auth
created: 2026-12-30
status: active
stack: [rust]
---

# Workbench: foundation_auth

## Purpose

See [GOAL.md](GOAL.md).
This workbench owns both `foundation_auth` and `foundation_secrets`, plus authentication email delivery in `foundation_email`.
Both crates share secret vault pointers, `SecretBag` loading, Cloudflare Workers boundaries, and `ewe_sandbox` deployment workflows.
It holds the moved `98-foundation-auth-platform` specification and guides both crates through Release 01 closure.

## Order

| Step | Unit | Kind | Depends on | Checks |
| --- | --- | --- | --- | --- |
| 01 | [External authentication and secrets research](tasks/02-external-auth-and-secrets-research/task.md) | task | None | `research-approval` (completed) |
| 02 | [Map the feature matrix](tasks/01-map-the-feature-matrix/task.md) | task | None | `01-feature-map` (completed) |
| 03 | [Become the sole platform owner](stories/00-platform-ownership/STORY.md) | story | 01, 02 | `10-stack-rust`, `02-docs`, `03-scenario-parity` |
| 04 | [Give people access to their tenant](stories/02-company-access/STORY.md) | story | 03 | `10-stack-rust`, `02-docs`, `03-scenario-parity` |
| 05 | [Sign in to a tenant app](stories/03-company-application-sign-in/STORY.md) | story | 04 | `10-stack-rust`, `02-docs`, `03-scenario-parity` |

Update this table when the order changes. The coordinator runs the first unit whose prerequisites are complete.

## Skills

Resolve paths from the `.agents/ewe-skills/skills/` directory.

| Skill | Path | Use when |
| --- | --- | --- |
| lets-begin | `letsbegin/SKILL.md` | Start or resume a workbench. |
| letsagent | `letsagent/SKILL.md` | Manage agent sessions and resume unfinished assignments. |
| lets-begin-story | `letsbegin/story/SKILL.md` | Discuss and write a story. |
| spec-by-example | `letsbegin/story/spec-by-example/SKILL.md` | Write a story and its features. |
| lets-begin-task | `letsbegin/tasks/SKILL.md` | Run a task outside a story. |
| Systemic Implementation | `systemic-implementation/SKILL.md` | Choose the implementation skill. |
| Systemic Verification | `systemic-verification/SKILL.md` | Choose the verification skill. |
| Test-Driven Development (TDD) | `systemic-implementation/test-driven-development/SKILL.md` | Write a test before the code. |
| Implementation Practices | `systemic-implementation/implementation-practices/SKILL.md` | Implement one item at a time. |
| Code Verification | `systemic-verification/code-verification/SKILL.md` | Verify a change before a commit. |
| Git Workflow | `git-workflow/SKILL.md` | Commit and push. |
| Rust Clean Code | `rust/SKILL.md` | Start Rust work. It indexes the Rust skills. |
| Rust Clean Implementation | `rust/implementation/SKILL.md` | Write Rust code. |
| Rust Testing Excellence | `rust/testing/SKILL.md` | Write Rust tests. |
| Rust with Async Code | `rust/tokio/SKILL.md` | Write asynchronous Rust with Tokio. |
| Rust Directory and Configuration | `rust/directory-and-configuration/SKILL.md` | Set up a Rust crate. |
| Rust Valtron | `rust/valtron/SKILL.md` | Use or extend Valtron. It indexes the Valtron skills. |
| Rust Valtron Iterator Creation | `rust/valtron/iterators/SKILL.md` | Implement a `TaskIterator` or `StreamIterator`. |
| Rust Valtron Usage | `rust/valtron/usage/SKILL.md` | Use Valtron in synchronous or asynchronous code. |
| Deterministic Simulation Testing (DST) | `rust/tokio/dst/SKILL.md` | Test a distributed Rust system with turmoil. |
| Researching | `researching/SKILL.md` | Choose a research skill. |
| Local Research Hub | `researching/local-research-hub/SKILL.md` | Serve a research repository. |

## Rust runtime

`Valtron` (confirmed by project rules and verified across all 61 asynchronous `#[scenario]` tests in `multitenancy_specs` using `#[valtron::test]`).

## Gates

- A task check passes before a dependent story starts.
- A research note has approval metadata and a matching user quote before it is recorded.
- The owner agrees the story, features, and scenarios before technical discussion.
- The owner settles the technical decisions that the plan needs. Approved research records the decisions and their reasons.
- Keep all feature technical plans in their story’s `plans/` directory. Link them to the relevant features.
- The owner explicitly approves the feature plans and their design assets before implementation.
- A feature check passes after the feature.
- A story check passes after the story.
- A fresh agent runs every check.

## Current focus

Pull Request (PR) `#3064` merges Waves 1 through 4 into `master`.
PR `#3090` carries Waves 5 through 9 (`foundation_secrets`, isolated vaults, Worker, Command-Line Interface (CLI), Welcome SuperAdmin gate, `Binding::SendEmail`, and social adapters) into `master`.
Next waves unify `foundation_auth` and `foundation_secrets` in the three-Worker hybrid runtime, `SecretBag`, `ewe_sandbox` manifest auto-discovery, and Release 01 story closure.
See [progress.md](progress.md) for the complete handover plan, locked decisions, open questions, and ordered remaining waves.

## Notes

- Moved from `specifications/98-foundation-auth-platform/`.
- See [progress.md](progress.md) and [learnings.md](learnings.md) for current unit state and imported findings.
