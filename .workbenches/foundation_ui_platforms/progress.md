# Progress

## 13 December 2026

The owner approves a new worktree, workbench and implementation.
The coordinator assigns the Foundation libraries and platform integration to platform_owner.
The independent reviewer checks the eight groups without tools.
The first design includes the review corrections for focus, private values, accessible names and updates outside a changed subtree.
The worktree is `.worktrees/foundation-ui-platforms`. The branch is `feature/foundation-ui-platforms`.
The consolidated destination is [pull request 2151](https://github.com/ewe-studios/ewe_platform/pull/2151).
The [offline check](checks/source-map/check.md) passes on macOS for eight stories and 25 Gherkin scenarios.
It checks 83 Kit panels, 45 Base examples and the relative links in 31 documents.
Nine temporary test copies confirm that the check rejects invalid records and a different Kit revision.
Implementation and host checks remain open.

`foundation_i18n` resolves complete messages through a render language and catalog snapshot.
Nine tests pass on macOS. Formatting, linting, and the WebAssembly compile check pass.
The next change carries authored messages through full frames, named updates, and the first browser document.

The resolver now shares its pattern parser with the catalog build. All ten resolver tests and linting pass on macOS.
Consuming packages can supply a catalog namespace through their build script.

The explicit message catalog builds and resolves translations in the consumer package.
Six build tests and two consumer tests pass on macOS. Formatting and linting pass.
A Cargo build observes source additions, edits and deletions, and catalog changes.
The compiled output keeps sorted keys. Restoring the inputs restores the original output bytes.
The source map check passes for eight stories, 28 scenarios, 83 Kit panels and 45 Base examples.
Automatic template extraction needs the shared classifier and a matching consumer proof.

[Change a setting](stories/02-choose/STORY.md) has [Rust cases](../../backends/foundation_ui_native/tests/acceptance/choose/mod.rs) for an enabled switch and a locked switch.
The cases check the Foundation frame, the change action and the named update on macOS.
The Android core and Swift renderer tests check disabled and duplicate change requests.
Headless Chrome checks Tab, Space, touch, focus, accessible state and the locked switch.
The browser uses a local JavaScript fixture in light mode and a loopback Hypertext Transfer Protocol (HTTP) fixture in dark mode.
The browser test keeps screenshots in `.artefacts/foundation-ui-platforms/switch`.
Pending checks include screen reader speech, Android and iOS device interaction, and live desktop behavior.
The same Rust application still needs a run on each host in both delivery modes.

The shared renderer resolves authored text and labels for full views and named swaps.
The first browser document uses the same language context and emits its language tag.
The runtime, browser response, markup, browser runtime, and component tests pass on macOS.
The isolated markup library also compiles for Wasm without the context crate.
The next checks cover reactive browser updates, preserving focus during a language change, and live host behavior.
