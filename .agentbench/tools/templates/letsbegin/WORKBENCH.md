---
workbench: <name>
created: <YYYY-MM-DD>
status: active
stack: [rust]
---

# Workbench: <name>

## Purpose

<The owner's outcome in one or two sentences. Link GOAL.md when it exists.>

## Order

| Step | Unit | Kind | Depends on | Checks |
| --- | --- | --- | --- | --- |
| 01 | Map the feature matrix | task | - | 01-feature-map |
| 02 | <Story name> | story | 01 | 10-stack-rust, story checks 01-03 |

Update this table when the order changes. The coordinator runs the first unit whose prerequisites are complete.

## Skills

The coordinator copies the rows from `letsbegin/skills.md` that this workbench needs.
It gives an agent only the skills its task needs.
Resolve paths from the installed plugin's `skills/` directory or the source checkout's `ewe-skills/skills/` directory.
Projects with this repository at `.agents/` use `.agents/ewe-skills/skills/`.

| Skill | Path | Use when |
| --- | --- | --- |
| <name> | <path> | <reason> |

## Rust runtime

<For Rust only, record the confirmed runtime or no asynchronous runtime. Use Unconfirmed until the owner selects an option.>
<Copy the confirmed choice to each applicable STORY.md. Follow the coordinator runtime selection rules.>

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

<One line with the active unit and current step. Match progress.md.>

## Notes

<Constraints, decisions, or links that apply to the whole workbench.>
