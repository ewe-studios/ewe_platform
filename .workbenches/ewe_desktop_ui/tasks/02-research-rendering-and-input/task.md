---
id: task-02
status: active
depends-on: [task-01]
blocks: [01-render-hello, 02-submit-greeting, 03-browse-image-gallery]
checks: [02-docs]
---

# Research rendering and input

## Outcome

The coordinator can show which existing interfaces observe each story outcome on web, iOS, Android, and desktop.
The owner can use that evidence to choose the acceptance test boundary.

## Purpose and scope

This task gathers evidence for the three approved stories. It covers shared view rendering, input delivery, and visible results.
Record commands and observations in [raw observations](observations.md). Discuss the evidence with the owner before recording findings.
The [proposed executable specification plan](executable-specification.md) is pending owner review.

## Dependencies

Use the manifests and target entry points from [the feature matrix](../01-map-the-feature-matrix/task.md).
Finish its checks before the three dependent stories start.

## Research questions

| Story | Questions |
| --- | --- |
| [Render hello](../../stories/01-render-hello/STORY.md) | Where does each target consume the same view? What evidence proves that the desktop window displays the text? |
| [Submit a greeting](../../stories/02-submit-greeting/STORY.md) | Which interfaces deliver a pointer click and keyboard text? Which can observe the input border and modal? |
| [Browse an image gallery](../../stories/03-browse-image-gallery/STORY.md) | Which interfaces observe image identity, arrow and thumbnail positions, opacity, and the slide during navigation? |

## Source index

| Boundary | Sources |
| --- | --- |
| Shared view and native actions | [Full view](../../../../backends/foundation_ui_runtime/src/view/render.rs#L214), [view lowering](../../../../backends/foundation_ui_runtime/src/view/lower.rs#L237), [native trigger and frame listener](../../../../backends/foundation_ui_native/src/core.rs#L367) |
| Browser | [Frame rendering](../../../../backends/foundation_wasm_jsruntime/runtimes/foundation-ui-frames.js#L496), [action delivery](../../../../backends/foundation_wasm_jsruntime/runtimes/foundation-ui-actions.js#L230), [Page](../../../../backends/foundation_browser/src/browser.rs#L172), [Locator](../../../../backends/foundation_browser/src/locator.rs#L27), [Todo browser test](../../../../backends/foundation_ui_native/examples/ui_todo/tests/todo_browser_tests.rs) |
| iOS | [Screen](../../../../mobile/ios/Sources/EweUI/Screen.swift#L104), [host action bridge](../../../../mobile/ios/Sources/EweUI/Host.swift#L74), [server Todo tests](../../../../backends/foundation_ui_native/examples/ui_todo/ios/todo_server/UITests/TodoTests.swift), [on-device Todo tests](../../../../backends/foundation_ui_native/examples/ui_todo/ios/todo_on_device/UITests/TodoTests.swift) |
| Android | [Screen](../../../../mobile/android/ui/src/main/kotlin/ewe/ui/compose/EweScreen.kt#L225), [event bridge](../../../../mobile/android/core/src/main/kotlin/ewe/ui/runtime/EventBridge.kt#L55), [Rust device Screen](../../../../backends/foundation_ui_native/src/tasks/device/android.rs#L23), [Todo screen task](../../../../backends/foundation_ui_native/examples/ui_todo/tools/tasks/src/android_screen.rs) |
| Desktop and launch | [Counter source](../../../../backends/foundation_ui/examples/gpui/src/main.rs), [counter platform dependency](../../../../backends/foundation_ui/examples/gpui/Cargo.toml), [counter accessibility result](../../../../specifications/92-desktop-renderer-decision/features/01-backend-evaluation/feature.md#macos-counter-result), [command build](../../../../bin/ewe_ui/src/operations.rs#L120), [command launch](../../../../bin/ewe_ui/src/operations.rs#L188) |

## Steps

1. Trace one full view and one input action for each target. Record the source locations and the first missing link.
2. Inspect the existing Todo tests. Record which observations each test makes on a real target.
3. Compare desktop synthetic test events, visual output, and operating system accessibility observations.
4. Reproduce available host checks. Record the command, its result, and the target that it covers.
5. Discuss the evidence and gaps with the owner before the coordinator records a driver decision.

## Checks

| Check | Command from the repository root | Expected |
| --- | --- | --- |
| 02-docs | `python3 .workbenches/ewe_desktop_ui/checks/02-docs/check.py .workbenches/ewe_desktop_ui` | Zero broken file links and zero unbalanced code fences. |

## Done when

- Each story has a source trace and a list of observed or unverified outcomes for each target.
- The coordinator reviews the raw observations and the owner discusses the decision they support.
- The workbench documentation check passes.

## Risks and rollback

A successful test for existing Todo controls gives evidence for that example. Verify the required greeting and gallery observations separately.
Remove this task and its workbench links to reverse the documentation change.
