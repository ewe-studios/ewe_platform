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
| 01 | `01-js-provider-runtime` | story | None | Pending definition |
| 02 | `02-official-js-sdk-providers` | story | 01 | Pending definition |
| 03 | `03-acp-harness-provider` | story | None | Pending definition |
| 04 | `04-a2a-remote-agent-provider` | story | None | Pending definition |
| 05 | `05-auth-compliance-and-router-presets` | story | 01, 02, 03, 04 | Pending definition |

## Skills

Resolve paths from `.agents/ewe-skills/skills/`.

| Skill | Path | Use when |
| --- | --- | --- |
| Lets Begin | `letsbegin/SKILL.md` | Start or resume the workbench. |
| Lets Begin Story | `letsbegin/story/SKILL.md` | Discuss and write a story. |
| Spec by Example | `letsbegin/story/spec-by-example/SKILL.md` | Write features, laws, and scenarios. |
| Rust Clean Code | `rust/SKILL.md` | Start Rust implementation and verification. |
| Rust Valtron | `rust/valtron/SKILL.md` | Build or connect Valtron streams and tasks. |

## Rust runtime

Use **Valtron** (`#[valtron::test]` or `#[valtron_test]`) for asynchronous execution and streaming.

## Gates

- The owner agrees to the release order, stories, features, and scenarios before technical design.
- Research notes record settled owner decisions with clear evidence.
- The owner approves each feature plan before implementation starts.
- A fresh agent runs every verification check before a unit closes.

## Current focus

Review the [goal](GOAL.md), [releases](RELEASE.md), and [research summary](research/01-runtime-and-protocols.md) with the owner to start Story 01.
