---
workbench: ewe_desktop_ui
created: 2026-12-08
status: active
stack: [rust, swift, kotlin, javascript]
---

# Ewe desktop user interface workbench

## Purpose

Build desktop user interface (UI) experiences with `ewe_ui` and `foundation_ui_native`.
Keep shared rendering across desktop, web, and mobile. Let applications select platform-specific experiences where needed.

## Stack

| Language | Role |
| --- | --- |
| Rust | The executable specification, shared application code, and native desktop host. [Greeting acceptance entry point](../../backends/foundation_ui_native/tests/acceptance/greeting/mod.rs) |
| Swift | The iOS host and its device observations. [iOS screen](../../mobile/ios/Sources/EweUI/Screen.swift) · [Greeting observations](../../backends/foundation_ui_native/tests/acceptance/greeting/ios/RenderTests.swift) |
| Kotlin | The Android host and its device observations. [Android screen](../../mobile/android/ui/src/main/kotlin/ewe/ui/compose/EweScreen.kt) |
| JavaScript | The shared browser runtime, its inspection tools and a small application bootstrap. [Browser frame runtime](../../backends/foundation_wasm_jsruntime/runtimes/foundation-ui-frames.js) |

Write the feature scenarios in Gherkin. Implement the executable acceptance scenarios only in Rust.
Use host languages to operate or observe the host for the shared Rust specification.

## Required Foundation architecture

Before changing a host or driver, trace [Hello](../../backends/foundation_ui_native/tests/acceptance/hello/mod.rs) and [Greeting](../../backends/foundation_ui_native/tests/acceptance/greeting/mod.rs).
Record the existing capability, the missing behavior, the responsible library and the test in the feature plan.
Extend that library when a capability is missing. Prove the change through its public interface and the real host.

| Responsibility | Required path |
| --- | --- |
| Application | Use Rust views, named actions and named updates. Follow the [Greeting view](../../backends/foundation_ui_native/tests/acceptance/greeting/app/application.rs). |
| Delivery | Use the [Rust server fixture](../../backends/foundation_ui_native/tests/acceptance/greeting/app/server.rs) and [document renderer](../../backends/foundation_ui_native/tests/acceptance/hello/app/web/document.rs). Keep the same application view across hosts. |
| Browser runtime | Use Rust and WebAssembly (Wasm) with `foundation_wasm_ui` and `foundation_wasm_jsruntime`. Reuse the [bootstrap](../../backends/foundation_ui_native/tests/acceptance/greeting/app/web/bootstrap.js). |
| Browser control | Use [`foundation_browser`](../../backends/foundation_browser/src/web.rs) for launch, input, waits and captures. Keep Chrome DevTools Protocol (CDP) operations inside that library. |
| Inspection | Extend [`foundation_inspect`](../foundation_inspect/WORKBENCH.md) for reusable observations and rules. Host adapters supply measured facts. The Rust specification defines expected outcomes. |
| Test lifecycle | Reuse [`foundation_testbed`](../../backends/foundation_testbed/src/wasm/browser.rs) for existing Wasm test tasks. Keep the application fixture in the story. |

Use a fresh Chrome profile and a new tab for each case. Only a deliberate reopen step can reuse that case's profile.
Never attach a test to a user's browser session.
Do not create application servers, renderers, browser drivers or inspection suites in Node.js, Python or another parallel stack.
Keep browser-specific operations in the shared JavaScript runtime. Keep application decisions in Rust.
Use normal Rust module declarations. Keep shared story fixtures under the story's `infra/shared/` directory.
Do not use `#[path]` or `include!` to assemble Rust modules.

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

- Apply the [Foundation reuse review](checks/05-placement/check.md#foundation-reuse-review) before implementation, handoff and release.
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

[Story 03: Browse an image gallery](stories/03-browse-image-gallery/STORY.md) is active.
Read the [Gallery outcomes](stories/03-browse-image-gallery/features/01-show-and-browse-the-gallery.md) and the [feature plan](stories/03-browse-image-gallery/plans/01-show-and-browse-the-gallery.md).

The acceptance approach follows the shared Hello and Greeting tests.
One Cargo target holds a shared executable specification and one module for each host.
Each module provides its fixture and driver. The driver opens the real host and returns observable evidence.
Register the source, package, and target in the feature when the tests exist.
Map each scenario to its exact host test. Record results and captures for each host.

## Notes

- The desktop scope uses Zed’s Rust user interface framework (GPUI) directly, subject to the `gpui-pre` fixes.
- Tauri desktop work is deferred.
- An application type implements the proposed `RenderPlatform` trait with a render method for web, mobile, and desktop.
- The caller passes a value of that type to a wrapper. The wrapper selects the method for the active rendering platform.
- Shared rendering remains available. The rendering platform and the host or server origin of an action are separate.
