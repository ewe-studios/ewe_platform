# Verification

## Glossary

- A receipt records the inputs and outputs of browser preparation.
- WebAssembly (Wasm) is the guest format that the browser loads.
- EWF1 is the identifier in a Foundation user interface frame.
- The Cargo profile selects the build settings.
- A simulator or emulator runs a mobile application on a development host.

## Manual structure and public interfaces

- Check all 14 package paths against their Cargo manifests. Follow each readme to the package index and three topic indexes.
- Check relative links, headings, and whitespace in the full documentation change.
  The integrated check covers 81 Markdown files and 573 relative links.
- Compare feature names and host choices to the public interfaces on master.
- Use source links in the manuals for extension owners, contract checks, and supported targets.

The [shared crate review](https://github.com/ewe-studios/ewe_platform/commit/4dfe05f96) covers the Wasm guest and browser crates, runtime, wire, traits, components, and theme.
Its existing guest and renderer suites passed 38 tests. The guest returned `42`.
The named update reached `1` from `0`. The sibling remained **Entries**.
The workspace runtime suite passed 14 template and action dispatch tests with `action-server`.
The runtime, wire, traits, and theme snippets use the selected cached library builds.
The [transport and graphics review](https://github.com/ewe-studios/ewe_platform/commit/97417f790) covers three other manuals.
Prior Linux jobs passed the linked [HTTP full-view check](https://github.com/ewe-studios/ewe_platform/actions/runs/46352419396/job/141629944278),
[ConnectRPC delivery checks](https://github.com/ewe-studios/ewe_platform/actions/runs/46352419396/job/141629944033),
and [graphics extent check](https://github.com/ewe-studios/ewe_platform/actions/runs/46352419396/job/141629944085).
Those jobs used revision `436f3321`. The reviewed crate source and tests match that revision.
The graphics job skipped hardware compute. That example needs a graphics adapter.
Review the other transport and graphics snippets against public source.

## Starter checks on macOS

| Check | Method | Result |
| --- | --- | --- |
| Web, Android, and iOS generation | Run the documented `ewe_ui new` commands with the existing workspace binary. | All three project trees were created. The mobile trees declare the correct host and directories. |
| Undeclared target | Run `ewe_ui build --target android` from the web-only project. | The command reported `Undeclared target android`. |
| Web with public dependencies | Run `ewe_ui build --target web` with and without `--offline`. | Both runs failed to resolve `foundation_resources = "=0.2.0"`. [Issue 1440](https://github.com/ewe-studios/ewe_platform/issues/1440) tracks the release. |
| Web with checkout dependencies | Run the [checkout-backed test](../../bin/ewe_ui/doc/getting-started/index.md#check-the-starter-with-checkout-dependencies) with Google Chrome. | The online and offline builds made the same files. Chromium clicked **Increment** and reached `1`. |
| Task discovery and output | Copy the [task files](../../bin/ewe_ui/doc/usage/index.md#add-a-local-task), then run task list, help, and `notes:show Notebook`. | The list and help matched the declarations. The task printed `Notebook` and exited zero. |
| Server-backed source endpoint | Run the existing Todo server with a new database. Read `/open-count` before and after the seed task. | Both replies were EWF1 frames for the named output. The reply changed after the seed. |
| Android and iOS device checks | List the available devices with `ewe_ui devices list`. | The command listed emulators and simulators. All four FieldNotes builds stopped before packaging. Cargo could not resolve the resource crate pin. |
| Missing Todo receipt and recovery | Inspect the receipt reader and the recent preparation evidence. | The procedures now direct the reader to preparation. A fresh failure and retry run remains pending. |

The task run uses the shared Cargo target. The standalone task uses stable Cargo without the checkout's development compiler setting.
The checkout web test uses local package paths and the published browser runtime package.
The build uses `wasm32-unknown-unknown` with the browser feature selected. [Browser build source](../../backends/foundation_resources/src/package/browser.rs)

## Prior platform evidence

The [Todo preparation change](https://github.com/ewe-studios/ewe_platform/pull/1425) records the producer and the locked Todo server and fixture builds.
The [Specification 69 platform records](../completed/69-foundation-ui-v2/progress.md) record server-backed refresh and on-device runs.
Those records use the revisions and devices named there.

## Open checks

- Run the unmodified web starter after the release in issue 1440.
- Repeat both FieldNotes mobile host paths on Android and iOS after the resource release.
- Run the missing Todo receipt and recovery case with the same package and build mode.
- Record any manual examples that still need a fresh compilation.
