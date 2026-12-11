---
id: task-01
status: active
depends-on: []
blocks: []
checks: [01-feature-map]
---

# Map the desktop platform and feature matrix

## Outcome

The coordinator can see which desktop platforms and features direct use of Zed’s Rust user interface framework (GPUI) supports.
The evidence identifies the prerequisites for a shared rendering path and optional platform-specific rendering.

## Purpose of the task

The matrix supports the coordinator's discussion with the owner about desktop user interface (UI) stories.

## Dependencies

- Start with [the command manifest](../../../../bin/ewe_ui/Cargo.toml) and [the native UI manifest](../../../../backends/foundation_ui_native/Cargo.toml).
- The matrix informs the first desktop story.

## Steps

1. Read the `ewe_ui` and `foundation_ui_native` manifests. Map the desktop entry points in the assigned checkout.
2. Map Cargo features, target conditions, and existing desktop test commands for each relevant crate.
3. Map direct GPUI coverage for macOS, Linux, and Windows.
4. Identify which direct Zed integration paths depend on fixes from `gpui-pre`.
5. Trace rendering shared with web and mobile. Identify where the proposed wrapper can select a platform render method.
6. Run applicable checks for valid feature combinations on available platforms. Report the command and result for each run.
7. Share the evidence with the coordinator for discussion with the owner.

## Rendering proposal

An application type implements the proposed `RenderPlatform` trait with a render method for web, mobile, and desktop.
The caller passes a value of that type to a wrapper. The wrapper selects the method for the active rendering platform.
Shared rendering remains available. The rendering platform and the host or server origin of an action are separate.

## Checks

| Check | Command from the repository root | Expected |
| --- | --- | --- |
| 01-feature-map | `python3 .workbenches/ewe_desktop_ui/tasks/01-map-the-feature-matrix/checks/01-feature-map/check.py` | Exit 0. The workspace packages, declared features, and target conditions match their manifests. |
| 10-stack-rust | `.workbenches/ewe_desktop_ui/checks/10-stack-rust/run.sh ewe_ui` | Exit 0 where the host supports the mapped features. Record any required feature arguments and their sources. |

Run the Rust stack check for each relevant workspace package that the matrix identifies.
Use the assigned checkout. Build into that worktree's `target` directory and set `CARGO_HOME=/Volumes/MacMaster/cargo-home`.
Record unsupported hosts and missing prerequisites with their evidence.

## Done when

- Each platform row identifies its rendering path, Cargo features, prerequisites, and available verification evidence.
- Each supported combination has a check result or a named verification gap.
- A fresh agent reviews the matrix against the source and runs the applicable checks.
- The coordinator updates `progress.md` and records agreed findings in `learnings.md`.

## Risks and rollback

- A feature can compile on one host and fail on another. Keep each result tied to its platform and command.
- This task prepares evidence for discussion. To reverse it, remove the task record and its entries from the workbench and progress files.

## Upstream GPUI migration

Track this work in [issue 1878](https://github.com/ewe-studios/ewe_platform/issues/1878).

1. Select the published `gpui`, `gpui_platform`, and `gpui_platform_apple` packages at version 0.3.0.
2. Check the package archives against upstream revision `531fd5df2f7fb9c6f8406f885c5254dfa5755ba9`.
3. Update all declarations for the old distribution and resolve their lockfiles.
4. Enable the default features for GPUI and its platform crate. Enable `font-kit`, `x11`, and `wayland` on the platform crate.
5. Enable `runtime_shaders` through `gpui_platform_apple` on macOS when the consumer selects desktop support.
6. Check the resolved features on macOS, Windows, and Linux. Use the existing [Hello test plan](../../stories/01-render-hello/hello-test-plan.md).
7. Run the desktop cases and observer suites on macOS, Windows, Linux X11, and Linux Wayland.
8. Record window identity, accessibility values, position measurements, and screenshot results for each platform.

Use the [desktop reference image](../../stories/01-render-hello/design/hello-desktop.png) and [design preview](../../stories/01-render-hello/design/hello-desktop.html) for comparison.
Capture new images during the platform checks.
