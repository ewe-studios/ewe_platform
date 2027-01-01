---
workbench: jev-and-jev-like-providers
created: 2026-12-31
status: completed
stack: [rust]
---

# Workbench: jev-and-jev-like-providers

## Purpose

Deliver the shared System One decision contract and providers for TypeSafe Artificial Intelligence (AI) Jev, Cloudflare Clef, and Qwen-backed Jev-compatible models in `foundation_ai`.
See [GOAL.md](GOAL.md).

## Order

| Step | Unit | Kind | Depends on | Checks |
| --- | --- | --- | --- | --- |
| 01 | Map the feature matrix | task | - | 01-feature-map |
| 02 | Story 01: TypeSafe Jev decision provider | story | 01 | 10-stack-rust, story checks 01-03 |
| 03 | Story 02: Cloudflare Clef and Qwen HTTP decision providers | story | 02 | 10-stack-rust, story checks 01-03 |
| 04 | Story 03: Local Qwen `llama.cpp` decision provider | story | 03 | 10-stack-rust, story checks 01-03 |
| 05 | Story 04: `agentic_v2` and `foundation_ai_agentrpc` decision support | story | 04 | 10-stack-rust, story checks 01-03 |
| 06 | Story 05: `ewe_sandbox` deployment manifests, Cloudflare `Binding::Ai`, and guide | story | 05 | 10-stack-rust, story checks 01-03 |

Update this table when the order changes. The coordinator runs the first unit whose prerequisites are complete.

## Skills

The coordinator copies the rows from `letsbegin/skills.md` that this workbench needs.
It gives an agent only the skills its task needs.

| Skill | Path | Use when |
| --- | --- | --- |
| lets-begin | `.agents/ewe-skills/skills/letsbegin/SKILL.md` | Start or resume a workbench. |
| letsagent | `.agents/ewe-skills/skills/letsagent/SKILL.md` | Manage agent sessions and resume unfinished assignments. |
| lets-begin-story | `.agents/ewe-skills/skills/letsbegin/story/SKILL.md` | Discuss and write a story. |
| spec-by-example | `.agents/ewe-skills/skills/letsbegin/story/spec-by-example/SKILL.md` | Write a story and its features. |
| lets-begin-task | `.agents/ewe-skills/skills/letsbegin/tasks/SKILL.md` | Run a task outside a story. |
| Systemic Implementation | `.agents/ewe-skills/skills/systemic-implementation/SKILL.md` | Choose the implementation skill. |
| Systemic Verification | `.agents/ewe-skills/skills/systemic-verification/SKILL.md` | Choose the verification skill. |
| Test-Driven Development (TDD) | `.agents/ewe-skills/skills/systemic-implementation/test-driven-development/SKILL.md` | Write a test before the code. |
| Implementation Practices | `.agents/ewe-skills/skills/systemic-implementation/implementation-practices/SKILL.md` | Implement one item at a time. |
| Code Verification | `.agents/ewe-skills/skills/systemic-verification/code-verification/SKILL.md` | Verify a change before a commit. |
| Git Workflow | `.agents/ewe-skills/skills/git-workflow/SKILL.md` | Commit and push. |
| Rust Clean Code | `.agents/ewe-skills/skills/rust/SKILL.md` | Start Rust work. It indexes the Rust skills. |
| Rust Clean Implementation | `.agents/ewe-skills/skills/rust/implementation/SKILL.md` | Write Rust code. |
| Rust Testing Excellence | `.agents/ewe-skills/skills/rust/testing/SKILL.md` | Write Rust tests. |
| Rust Directory and Configuration | `.agents/ewe-skills/skills/rust/directory-and-configuration/SKILL.md` | Set up a Rust crate. |
| Rust Valtron | `.agents/ewe-skills/skills/rust/valtron/SKILL.md` | Use or extend Valtron. It indexes the Valtron skills. |
| Rust Valtron Iterator Creation | `.agents/ewe-skills/skills/rust/valtron/iterators/SKILL.md` | Implement a `TaskIterator` or `StreamIterator`. |
| Rust Valtron Usage | `.agents/ewe-skills/skills/rust/valtron/usage/SKILL.md` | Use Valtron in sync or async code. |

## Rust runtime

Valtron (confirmed by the owner on 2027-01-01; matches `backends/foundation_ai`).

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

Stories 01 through 05 are implemented, verified, and awaiting owner close confirmation.

## Notes

- Assigned worktree: `.worktrees/jev-and-jev-like-providers` on branch `jev-and-jev-like-providers`.
- Session directory: `.agentbench/jev-and-jev-like-providers`.
- Story 01 requires no user interface (UI) design (`design/` omitted).
- Confirmed trait surface direction: dedicated `DecisionProvider` and `DecisionModel` sibling traits with an object-safe router adapter, reusing shared `foundation_ai` primitives.
