---
workbench: ewe_desktop_ui
created: 2026-12-08
status: active
stack: [rust]
---

# Ewe desktop user interface workbench

## Purpose

Build desktop user interface (UI) experiences with `ewe_ui` and `foundation_ui_native`.
Keep shared rendering across desktop, web, and mobile. Let applications select platform-specific experiences where needed.

## Order

| Step | Unit | Kind | Depends on | Checks |
| --- | --- | --- | --- | --- |
| 01 | [Map the desktop platform and feature matrix](tasks/01-map-the-feature-matrix/task.md) | task | None | 01-feature-map |
| 02 | [Research rendering and input](tasks/02-research-rendering-and-input/task.md) | task | 01 | 02-docs |
| 03 | [Render hello](stories/01-render-hello/STORY.md) | story | 02 | 01–10 |
| 04 | [Submit a greeting](stories/02-submit-greeting/STORY.md) | story | 03 | 01–10 |
| 05 | [Browse an image gallery](stories/03-browse-image-gallery/STORY.md) | story | 03 | 01–10 |

See [the goal](GOAL.md) and [release order](RELEASE.md).

## Skills

Skill paths are relative to `.agents/ewe-skills/skills/`.

| Skill | Path | Use when |
| --- | --- | --- |
| lets-begin | `letsbegin/SKILL.md` | Start or resume the workbench. |
| lets-begin-task | `letsbegin/tasks/SKILL.md` | Map the desktop platform and feature matrix. |
| Rust Clean Code | `rust/SKILL.md` | Inspect Rust crates and select their checks. |
| lets-begin-story | `letsbegin/story/SKILL.md` | Agree on the goal and write stories. |
| spec-by-example | `letsbegin/story/spec-by-example/SKILL.md` | Write features and their acceptance scenarios. |
| Code Verification | `systemic-verification/code-verification/SKILL.md` | Verify changes before a commit. |

## Gates

- Pass the matrix checks before starting a dependent story.
- Obtain the owner's approval before recording a research note.
- Close the story questions before starting a feature.
- Obtain the owner's approval of the feature plan and its design assets before implementation.
- Run [check 01](checks/01-stack-syntax/check.md) during specification writing and before specification lock and handoff.
- Use the [combined syntax and lock command](checks/06-spec-lock/check.md) for specification lock and handoff.
- Run the applicable checks after each feature and story. Use a fresh agent for each check.

## Research

- [What the GPUI cookbook and counter taught us](research/cookbook-and-counter.md)

## Current focus

[Story 02: Submit a greeting](stories/02-submit-greeting/greeting-test-plan.md). The owner approves implementation in `foundation_ui_native`.

The acceptance approach follows Story 01.
A story gives the outcome.
A feature gives the Gherkin scenarios.
One Cargo target holds one executable Rust specification and one module for each host.
Each host module has a fixture and a protocol driver.
The drivers open the real host and return typed evidence.
The feature metadata registers the source, package, and target.
The executable specification table maps each scenario to each host test.
The scenario parity check runs the target for each available host.
Record the result and the captures for each host.
Set `EWE_ACCEPTANCE_HOSTS` to the host modules that the current machine can run.
Record each host that cannot run and its missing tool or device.

## Notes

- The desktop scope uses Zed’s Rust user interface framework (GPUI) directly, subject to the `gpui-pre` fixes.
- Tauri desktop work is deferred.
- An application type implements the proposed `RenderPlatform` trait with a render method for web, mobile, and desktop.
- The caller passes a value of that type to a wrapper. The wrapper selects the method for the active rendering platform.
- Shared rendering remains available. The rendering platform and the host or server origin of an action are separate.
