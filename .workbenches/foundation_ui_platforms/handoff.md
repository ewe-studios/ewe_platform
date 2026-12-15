# Delivery handoff

This record describes the earlier eight workflows. Use the [numbered stories](WORKBENCH.md#order) for current work.

See the [13 December resume record](../resumables/gpui-ui.progress.md#current-assignments) for owners, verification logs and open issues.
[Draft pull request #2178](https://github.com/ewe-studios/ewe_platform/pull/2178) includes the browser port and desktop image support through `7fac425b6`.
Chromium passes 48 local scenarios, 48 server scenarios and 12 technical checks. Live desktop and mobile Gallery runs remain open.
The desktop inspection move remains local. Gallery released the workspace manifest and lockfile to `ui_foundations`.

## Parallel assignments

All workers use `.worktrees/foundation-ui-platforms` on `feature/ui-gallery-foundations`. The branch starts at `00b57f359`.
Use Dark Tower for Linux and Windows. Use only Kiri for local Mac containers.

| Owner | Scope | Completion evidence |
| --- | --- | --- |
| `gallery_owner` | Finish [Gallery Story 03](../ewe_desktop_ui/stories/03-browse-image-gallery/STORY.md) in `backends/foundation_ui_native/examples/ui_gallery`. Maintain the desktop workbench. | Record all 48 scenarios, local and server results on each host, captures and the story lock record. |
| `browser_stack` | Support shared browser tests and inspection. | Verify shared capabilities in Chromium with a fresh profile. |
| `ui_foundations` | Implement the [shared component foundations](runtime-catalog.md) and consolidate crates. Maintain the platform workbench. | Verify portable rules, existing web consumers, platform boundaries, optional inspection and generated applications. |

Apply the [Foundation reuse review](../ewe_desktop_ui/checks/05-placement/check.md#foundation-reuse-review) to each platform adapter.
Use existing inspection tools and extend missing capabilities at their shared source.
Keep Gallery independent of unfinished adapters. Preserve the current public entry points during migration.
The coordinator assigns one editor at a time for shared manifests, lockfiles, host code and build checks.
Each worker submits only their own files for review. Push one verified commit at a time.

## Completion handoff

Hold the platform stories during both assignments. Test infrastructure changes against existing examples throughout the migration.
Each worker records the revision, commands, results, unresolved dependencies and evidence paths in their workbench.
The coordinator reviews both results against the feature plans and release conditions.
After both reviews pass, `ui_foundations` becomes the sole completion owner.
That worker integrates Gallery with the shared components and finishes the [story catalog](catalog.md) in workbench order.
Repeat the Gallery checks after integration. Record failures or missing host results before closing a story.

## Earlier delivery

[Pull request 2151](https://github.com/ewe-studios/ewe_platform/pull/2151) supplies the merged baseline.
The [release conditions](RELEASE.md) apply to each story. The [progress record](progress.md) records completed checks.

## Historical hosted checks

The checks below belong to commit `eeec76f64`. Read the pull request for later commits and results.
These checks run before [pull request 2123](https://github.com/ewe-studios/ewe_platform/pull/2123) merges.
Pull request 2151 merged into `master`.
The package matrix runs on pull requests into `master` or `platform/release`.

| Check | Coverage for this change | Result observed |
| --- | --- | --- |
| `platform-unit` | Runs the `foundation_macros` suite and compiles `foundation_ui_components` on Linux. | Queued. [Run](https://github.com/ewe-studios/ewe_platform/actions/runs/49018198918/job/150773246651) |
| `android-examples` | Builds the native task, synchronizes bindings, and tests the Android task-list examples. | Queued. [Run](https://github.com/ewe-studios/ewe_platform/actions/runs/49018203661/job/150773268748) |
| `macos-tests` and `windows-tests` | Smoke-test the virtual machine containers from Linux. | Queued. [Run](https://github.com/ewe-studios/ewe_platform/actions/runs/49018198918) |
| Native package preview | Builds Apple and Android preview packages on the release path. | Skipped. [Run](https://github.com/ewe-studios/ewe_platform/actions/runs/49018203661/job/150773270738) |
| `AWS KMS against moto` | Checks Amazon Web Services (AWS) Key Management Service (KMS) integration. | Queued. [Run](https://github.com/ewe-studios/ewe_platform/actions/runs/49018203660/job/150773266959) |

Collect package-matrix evidence for the resolver, catalog build, consumer, renderer, browser writer, and markup types before the platform release.
The Android example run covers starter applications. The workbench still needs the story cases on Android.

## Local checks

Run these commands from the assigned worktree on the Mac. Use the configured target link.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation-ui-platforms/cache
cargo test --locked -p foundation_i18n -p foundation_i18n_build -p foundation_i18n_consumer -p foundation_ui_template
cargo test --locked -p foundation_ui_runtime --test integration view_
cargo test --locked -p foundation_ui_http --test integration first_document_resolves_only_display_text
cargo test --locked -p foundation_ui_traits -p foundation_wasm_ui -p foundation_ui --features foundation_ui/web
cargo check --locked -p foundation_ui_traits --no-default-features --target wasm32-unknown-unknown
cargo test --locked -p foundation_ui_native --features test-infrastructure --test integration choose
```

Run the [source map check](checks/source-map/check.md) after workbench edits.
Use the [web component review](web-components.md) to find tests and reuse for each browser control.
The locked Cargo metadata gate passes on macOS for all 42 nested manifests after the master merge.
The catalog consumer builds and resolves translated templates in a full view and a named update.
The scanner checks both conditional branches and keeps private values out of the catalog.
Use qualified macro paths. The scanner reports direct imports of bare macro names.
The [tracked Rust Chrome check](checks/chrome-switch/check.md) passes on macOS with the server document and full frame.
The story cases still need observations from each remaining host and delivery mode.

## Remaining evidence

| Story | Owner after both reviews | Next evidence |
| --- | --- | --- |
| [01 Read in my language](stories/01-read-in-my-language/STORY.md) | `ui_foundations` | Refresh mounted labels while keeping focus and selection. Verify legacy receiver translation. Observe File and Fichier on each host in both delivery modes. |
| [02 Change a setting](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/02-choose/STORY.md) | `ui_foundations` | Run browser-local Rust and live native desktop and mobile interaction. Observe assistive activation and speech. |
| [03 Correct a value](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/03-enter/STORY.md) | `ui_foundations` | Check invalid and corrected values. Retain the entered text and show the applicable units. Submit the correction once. |
| [04 Return to my workspace](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/STORY.md) | `ui_foundations` | Restore the selected tab and focus. Keep one tab when reopening and retain selection in a narrow window. |
| [05 Find a row in a long list](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/05-inspect/STORY.md) | `ui_foundations` | Select row 50, keep the logical selection when items move, and show the empty result. |
| [06 Browse visual information](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/06-understand/STORY.md) | `ui_foundations` | Browse images, use the accessible description, and continue after a load failure. |
| [07 Dismiss a dialog](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/07-interrupt/STORY.md) | `ui_foundations` | Dismiss without changing the draft. Return focus and announce the cancellation once. |
| [08 Recover a message](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/08-edit/STORY.md) | `ui_foundations` | Retain the draft and prove retry, removal, and late completion behavior. |

For each story, run the same Rust cases through local and server delivery. Check full views and named updates.
Record macOS, Windows, Linux X11, Linux Wayland, browser, Apple mobile, and Android results separately.
Discuss any change to the agreed outcomes with the owner before implementation.
