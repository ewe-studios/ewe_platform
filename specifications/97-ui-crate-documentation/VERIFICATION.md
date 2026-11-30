# Verification

## Glossary

- A receipt records the inputs and outputs of browser preparation.
- WebAssembly (Wasm) is the guest format that the browser loads.
- EWF1 is the identifier in a Foundation user interface frame.
- The Cargo profile selects the build settings.
- A simulator or emulator runs a mobile application on a development host.

## Manual structure and public interfaces

- Check all 14 package paths against their Cargo manifests. Follow each readme to the manual index, the starter, and the direct-use guide.
- Check relative links, headings, and whitespace in the full documentation change.
  The integrated check covers 71 Markdown files and 679 relative links.
  It follows 135 `Doc` links and checks 62 published pages for test links and test commands.
- Compare feature names and host choices to the public interfaces on master.
- Verify one second-level `Why` heading and one Rust application excerpt in each readme.
- Follow each `Doc` link to its page or section. Keep test commands and links in the verification record.
- Check that each example links to its application caller or public source.
- Confirm that the deferred internals pages and links are absent.

The [shared crate review](https://github.com/ewe-studios/ewe_platform/commit/4dfe05f96) covers the Wasm guest and browser crates, runtime, wire, traits, components, and theme.
Its existing guest and renderer suites passed 38 tests. The guest returned `42`.
The named update reached `1` from `0`. The sibling remained **Entries**.
Workspace tests passed with the locked `uat` profile.
They cover 14 runtime cases, one component case, 22 trait cases, and five theme cases.
The runtime uses `action-server`. The theme tests include `native-manifest`.
The runtime, wire, traits, and theme snippets use the selected cached library builds.
A browser run receives the HTML summary, the quantity frame, a later server update, and the local widget.
It shows **Tea is in stock**, **Quantity: 2**, **Ready for pickup**, and **Island ready** without browser errors.
The local browser starter also shows its greeting. Both counters change from `0` to `1`.
See the [browser application scenarios](../../backends/foundation_wasm_ui/docs/scenarios/apps-and-frame-operations.md).

The components app loads in Chrome and its label moves focus to the title field.
Submitting `Hi` shows **Enter at least three characters.** and leaves the saved result empty.
Submitting `Trip notes` shows **Saved: Trip notes**.
The arrow keys move focus between tabs. Enter opens the focused panel.
Space needs a behavior fix. [Issue 1450](https://github.com/ewe-studios/ewe_platform/issues/1450)
The [note form walkthrough](../../backends/foundation_ui_components/doc/getting-started/index.md) puts the verified form code in a browser application that already owns its mount and loader.
The [transport and graphics review](https://github.com/ewe-studios/ewe_platform/commit/97417f790) covers three other manuals.
Prior Linux jobs passed the linked [HTTP full-view check](https://github.com/ewe-studios/ewe_platform/actions/runs/46352419396/job/141629944278),
[ConnectRPC delivery checks](https://github.com/ewe-studios/ewe_platform/actions/runs/46352419396/job/141629944033),
and [graphics extent check](https://github.com/ewe-studios/ewe_platform/actions/runs/46352419396/job/141629944085).
Those jobs used revision `436f3321`. The reviewed crate source and tests match that revision.
The Linux graphics job skipped hardware compute.
A separate macOS run passes `compute_without_a_view` on an Apple M5 graphics adapter with Metal.

```sh
cargo test --locked --profile uat -p foundation_ui_gpu --test integration compute_without_a_view -- --ignored --nocapture
```

The run reports one pass and zero ignored tests.
Run the copied first-use programs on macOS from independent Rust packages.
The view server returns status 200 and the heading **Hello from Ewe**.
The Connect client receives native capabilities from the server. The graphics program prints `[1, 5, 15]`.
Read the worked programs in the [view route manual](../../backends/foundation_ui_http/doc/getting-started/index.md),
[Connect manual](../../backends/foundation_ui_connectrpc/doc/getting-started/index.md),
and [graphics manual](../../backends/foundation_ui_gpu/doc/getting-started/index.md).

## Starter checks on macOS

| Check | Method | Result |
| --- | --- | --- |
| Web, Android, and iOS generation | Run the documented `ewe_ui new` commands with the existing workspace binary. | All three project trees were created. The mobile trees declare the correct host and directories. |
| Undeclared target | Run `ewe_ui build --target android` from the web-only project. | The command reported `Undeclared target android`. |
| Web with public dependencies | Run `ewe_ui build --target web` with and without `--offline`. | Both runs failed to resolve `foundation_resources = "=0.2.0"`. [Issue 1440](https://github.com/ewe-studios/ewe_platform/issues/1440) tracks the release. |
| Web with checkout dependencies | Run the [checkout-backed test](../../bin/ewe_ui/doc/getting-started/index.md#check-the-starter-with-checkout-dependencies) with Google Chrome. | The online and offline builds made the same files. Chromium clicked **Increment** and reached `1`. |
| Change the generated application | Edit the shared Rust counter. Add the single checkout path to `web/Cargo.toml`. Build and open FieldNotes. | Chrome reaches `4` after two clicks. The browser loads the script and WebAssembly binary. |
| Generate from a Rust program | Copy the project tool files and run `cargo run -- ./generated`. | The program prints the project name and manifest path. The manifest declares `web` and the `application` directory. |
| Stage and read a resource | Copy the resource app. Run it with two different titles in `assets/title.txt`. | The program prints `FieldNotes`, then `Garden Notes` after the input changes. |
| Task discovery and output | Copy the [task files](../../bin/ewe_ui/doc/usage/index.md#add-a-local-task), then run task list, help, and `notes:show Notebook`. | The list and help matched the declarations. The task printed `Notebook` and exited zero. |
| Server-backed source endpoint | Run the existing Todo server with a new database. Read `/open-count` before and after the seed task. | Both replies were EWF1 frames for the named output. The reply changed after the seed. |
| Android and iOS device checks | List devices. Run `ewe_ui build --target android` and `ewe_ui build --target ios` for both generated projects. | Device listing passed. All four builds stopped before packaging with status 101. Cargo could not resolve the resource crate pin. |
| Missing FieldNotes receipt | Run the compiled browser host build script with `EWE_BROWSER_RECEIPT` set to a new path. | The script exits with status 1. It reports the missing receipt and prints the preparation command. |
| Missing Todo receipt and recovery | Run `cargo check --locked --profile uat -p ui_todo --bin ui_todo` from an isolated copy. | The first run exits with status 101 and prints the preparation command. Preparation writes `.ewe-browser/debug.json`. The same host check then passes. |

The task run uses the shared Cargo target. The standalone task uses stable Cargo without the checkout's development compiler setting.
The checkout web test uses local package paths and the published browser runtime package.
The iOS check uses Xcode 27.2. The Android check uses emulator 37.3.10.
The native readme's Rust remote helper type-checks against a cached native library.
The written on-device Todo change still needs a fresh run on each mobile platform.
The build uses `wasm32-unknown-unknown` with the browser feature selected. [Browser build source](../../backends/foundation_resources/src/package/browser.rs)

For the Todo receipt check, use a source copy of revision `c1db98c17` with the shared local Cargo target.
Start without a preparation receipt and use the workspace's `ewe_ui` binary.

```sh
cargo check --locked --profile uat -p ui_todo --bin ui_todo
ewe_ui browser-prepare --manifest-path examples/ui_todo/Cargo.toml --offline
cargo check --locked --profile uat -p ui_todo --bin ui_todo
```

The first check fails. The command prints the new receipt path, and the last check passes.

## Prior platform evidence

The [Todo preparation change](https://github.com/ewe-studios/ewe_platform/pull/1425) records the producer and the locked Todo server and fixture builds.
The [Specification 69 platform records](../completed/69-foundation-ui-v2/progress.md) record server-backed refresh and on-device runs.
Those records use the revisions and devices named there.

## Open checks

- Run the unmodified web starter after the release in issue 1440.
- Repeat both FieldNotes mobile host paths on Android and iOS after the resource release.
- Record any manual examples that still need a fresh compilation.
