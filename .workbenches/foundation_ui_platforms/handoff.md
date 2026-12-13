# Delivery handoff

The consolidated change is [pull request 2151](https://github.com/ewe-studios/ewe_platform/pull/2151).
The [release conditions](RELEASE.md) apply to each story. The [progress record](progress.md) records completed checks.

## Hosted checks

The checks below belong to commit `eeec76f64`. Read the pull request for later commits and results.
These checks run before [pull request 2123](https://github.com/ewe-studios/ewe_platform/pull/2123) merges.
Pull request 2151 now targets `master`.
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
cargo test --locked -p foundation_ui_traits -p foundation_wasm_ui -p foundation_ui_components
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

| Story | Current owner | Next evidence |
| --- | --- | --- |
| [01 Read in my language](stories/01-read-in-my-language/STORY.md) | Renderer worker and catalog worker | Refresh mounted labels while keeping focus and selection. Verify legacy receiver translation. Observe File and Fichier on each host in both delivery modes. |
| [02 Change a setting](stories/02-choose/STORY.md) | Switch worker | Run browser-local Rust and live native desktop and mobile interaction. Observe assistive activation and speech. |
| [03 Correct a value](stories/03-enter/STORY.md) | Unassigned | Check invalid and corrected values. Retain the entered text and show the applicable units. Submit the correction once. |
| [04 Return to my workspace](stories/04-navigate/STORY.md) | Unassigned | Restore the selected tab and focus. Keep one tab when reopening and retain selection in a narrow window. |
| [05 Find a row in a long list](stories/05-inspect/STORY.md) | Unassigned | Select row 50, keep the logical selection when items move, and show the empty result. |
| [06 Browse visual information](stories/06-understand/STORY.md) | Unassigned | Browse images, use the accessible description, and continue after a load failure. |
| [07 Dismiss a dialog](stories/07-interrupt/STORY.md) | Unassigned | Dismiss without changing the draft. Return focus and announce the cancellation once. |
| [08 Recover a message](stories/08-edit/STORY.md) | Unassigned | Retain the draft and prove retry, removal, and late completion behavior. |

For each story, run the same Rust cases through local and server delivery. Check full views and named updates.
Record macOS, Windows, Linux X11, Linux Wayland, browser, Apple mobile, and Android results separately.
The coordinator reviews each remaining outcome with the owner before assigning work.
