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
7. Find where the native platform mapping will return `Platform::Desktop` for desktop.
8. Share the evidence with the coordinator for discussion with the owner.

## Desktop native core

The GPUI desktop host uses the existing native core in `foundation_ui_native`.
Add `NativePlatform::Desktop` and map it to the existing wire value `Platform::Desktop`.

## Rendering proposal

An application type implements the proposed `RenderPlatform` trait with the methods `web()`, `mobile()`, and `desktop()`.
The caller passes a value of that type to a wrapper. The wrapper selects the method for the active rendering platform.
Shared rendering remains available. The rendering platform and the host or server origin of an action are separate.

## Checks

| Check | Command from the repository root | Expected |
| --- | --- | --- |
| 01-feature-map | `python3 .workbenches/ewe_desktop_ui/tasks/01-map-the-feature-matrix/checks/01-feature-map/check.py` | Exit 0. The workspace packages, declared features, and target conditions match their manifests. |
| 10-stack-rust | `.workbenches/ewe_desktop_ui/checks/10-stack-rust/run.sh ewe_ui` | Exit 0 where the host supports the mapped features. Record any required feature arguments and their sources. |

Run the Rust stack check for each relevant workspace package that the matrix identifies.
Use the assigned checkout and the shared Cargo target.
Record unsupported hosts and missing prerequisites with their evidence.

## Done when

- Each platform row identifies its rendering path, Cargo features, prerequisites, and available verification evidence.
- Each supported combination has a check result or a named verification gap.
- A fresh agent reviews the matrix against the source and runs the applicable checks.
- The coordinator updates `progress.md` and records agreed findings in `learnings.md`.

## Risks and rollback

- A feature can compile on one host and fail on another. Keep each result tied to its platform and command.
- This task prepares evidence for discussion. To reverse it, remove the task record and its entries from the workbench and progress files.
