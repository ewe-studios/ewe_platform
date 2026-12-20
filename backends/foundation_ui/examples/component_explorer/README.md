# Component explorer

Open a case to use a shared Foundation control through its application state and named actions.
The catalog lists the seven language cases from [Read in my language](../../../../.workbenches/foundation_ui_platforms/stories/01-read-in-my-language/STORY.md).
Each language case opens directly at `/language/<case-name>`.
The Settings group has enabled, locked-off, and locked-on cases from [Change a setting](../../../../.workbenches/foundation_ui_platforms/stories/02-choose/STORY.md).

## Run the server

Run this command from the repository root. On macOS, use the configured Cargo storage for this worktree.

```sh
CARGO_BUILD_JOBS=2 cargo run --locked -p component_explorer -- 127.0.0.1:0
```

Open the address printed by the server. Select **Stories** to open a workflow case.
The browser can also open `/language/focused-command` directly. Choose French and observe the **Fichier** command.
The private file name remains **File**. The title, headings and photo count use French.
Open the command to see the file menu count. Select **Composants** to return to the French catalog.
Choose another language to read the same interface in English, Japanese or Arabic.
Return to the catalog and open another case. The chosen language stays active in that view.
A fresh visit to `/language/updated-list` starts in French so you can exercise the refresh immediately.

## Try a component

Open the printed address in Chromium. **Components** opens with Checkbox, Switch, Button, Input, Tabs, and Dialog.
Search for a component by name or select a category. Select **Notes** in Checkbox to see the mixed **All files** state.
Select the Checkbox card title or arrow to open the full example. Choose **Back to components** to return to the card.
The browser keeps the selected files, search, category, scroll position, and focus. Select **Stories** to browse the workflow cases separately.
See the [verified browser captures](../../../../.workbenches/foundation_ui_platforms/design/component-explorer.md#verified-browser-gallery).

## Open a settings case

Select **Change product updates** to open the enabled switch. Turn it on and check **Accepted changes: 1**.
Select **Reset example** to restore the off value and zero accepted changes.
Open either locked case and try the switch. Its value and the change count stay fixed.

| Case | Direct browser path |
| --- | --- |
| Enabled | `/settings/product-updates` |
| Locked off | `/settings/locked-updates-off` |
| Locked on | `/settings/locked-updates-on` |

For native Server delivery, append `/frame` to the case path.
Include `component_catalog,open_settings,product_updates,reset_settings` in the registered server actions.
Local delivery opens the cases from the same catalog.

## Open a form case

Select a case in **Forms**. Enter your name and an invalid quantity, then select **Submit order**.
Check the quantity error. Correct the quantity and submit again. The accepted order count is one.

| Case | Direct browser path |
| --- | --- |
| Range | `/forms/quantity-range` |
| Correction | `/forms/quantity-correction` |
| Trailing text | `/forms/quantity-trailing-text` |

For native Server delivery, append `/frame` and register `component_catalog,open_order,submit_order`.
The [form evidence](../../../../.workbenches/foundation_ui_platforms/stories/03-enter/evidence.md) records the host checks.

## Open a workspace case

Select a case in **Workspaces**. Type a note, select Photos, and return to Notes. The note stays in the field.
In the overflow case, open **More tabs** and select Notes.
In the narrow browser case, reduce the viewport until Notes moves into the menu. The Notes panel stays selected.

| Case | Direct browser path |
| --- | --- |
| Return | `/workspace/workspace-return` |
| Overflow | `/workspace/workspace-overflow` |
| Narrow view | `/workspace/workspace-narrow` |

For native Server delivery, append `/frame` and register `component_catalog,open_workspace,select_workspace_tab,workspace_more_tabs`.
The [workspace evidence](../../../../.workbenches/foundation_ui_platforms/stories/04-navigate/evidence.md) records the live checks.

## Open a collection case

Select a case in **Collections**. Select Row 50, open the first page, and select **Show selected row**.
Select **Select next row** to move to Row 51. The insertion case also lets you add a row at the start of the collection.

| Case | Direct browser path |
| --- | --- |
| Long list | `/collections/collection-long` |
| Empty list | `/collections/collection-empty` |
| Insertion | `/collections/collection-insert` |

For native Server delivery, append `/frame` and register `component_catalog,open_collection,navigate_collection,select_collection_row`.
The [collection evidence](../../../../.workbenches/foundation_ui_platforms/stories/05-inspect/evidence.md) records the host checks.

## Open a visual case

Select a case in **Visual information** and use **Previous image** or **Next image**.
The unavailable image case keeps its description and lets you move ahead.
The chart case also lets you change Tuesday's value and read the revised description.

| Case | Direct browser path |
| --- | --- |
| Image sequence | `/visuals/visual-next-image` |
| Missing image | `/visuals/visual-description` |
| Continue after failure | `/visuals/visual-recovery` |

## Open a dialog case

Select a case in **Dialogs** and enter a draft. Open the task options and use **Keep editing** to dismiss them.
The task case lets you cancel once. The update case lets you deliver a completion while the dialog stays open.

| Case | Direct browser path |
| --- | --- |
| Dismiss | `/dialogs/interrupt-draft` |
| Cancel task | `/dialogs/interrupt-cancel-task` |
| Deliver a task update | `/dialogs/interrupt-announcement` |

## Open a message case

Select a case in **Messages** and enter a draft. Retry or remove the example attachment.
In the held retry case, select **Retry attachment**, remove the file, then select **Deliver the held retry result**.
The late result leaves the file absent and the draft available for editing.

| Case | Direct browser path |
| --- | --- |
| Retry | `/messages/message-retry` |
| Remove | `/messages/message-remove` |
| Held retry | `/messages/message-held-retry` |

For native Server delivery, append `/frame` to these direct paths. Register `component_catalog` and the named actions for the cases you plan to open.

| Group | Server actions |
| --- | --- |
| Visual information | `open_visuals,move_visual` |
| Dialogs | `open_interrupt_case,change_interrupt_task` |
| Messages | `open_message,change_attachment` |

## Run the generated local browser host

Run the standard build from this example directory.
On the Mac worktree, link `web/target` to the assigned Cargo target for this build.
Remove the temporary link after the build.

```sh
CARGO_BUILD_JOBS=2 ewe_ui build --target web
```

Serve the generated `web/dist` files and open the catalog. [Web preview guide](../../../../bin/ewe_ui/docs/operations/running.md#serve-a-generated-web-build)
The acceptance check serves the same files on an isolated loopback address.

## Open the native Server gallery

Use the printed server address and `/catalog/frame` as the initial path.
Set `EWE_INDEX_PATH` on iOS or pass the `index_path` extra on Android.
Use a host built with vocabulary version 15 or later for an interactive Checkbox.
The source-built Android host opens this route on the emulator. [Published Android package issue](https://github.com/ewe-studios/ewe_platform/issues/2335)

When the host requires a server action allowlist, add these names for Components:

```text
component_catalog,select_explorer_section,select_explorer_category,select_explorer_panel,search_explorer_catalog,change_explorer_checkbox,change_explorer_switch,activate_explorer_button,submit_explorer_input,select_explorer_tab,change_explorer_dialog
```

Add the workflow actions listed above before opening a related story.

## Run the generated iOS host

Use full Xcode and an installed iPhone simulator runtime. Keep the explorer server running.
Use the printed server address in place of the example address below.
Xcode 27 shows the simulator in Apple Device Hub. Select the explorer device by name. [Apple Device Hub guide](https://developer.apple.com/documentation/xcode/interacting-with-your-app-in-device-hub)
Select the generated `component_explorer` scheme and the test simulator.
Set these values in the scheme environment.

| Variable | Value |
| --- | --- |
| `EWE_SERVER` | `http://127.0.0.1:8191` |
| `EWE_INDEX_PATH` | `/language/focused-command` |
| `EWE_SERVER_ACTIONS` | `component_catalog,open_language,change_language,refresh_language_files,open_language_file` |

For a shell launch, pass the same values with the `SIMCTL_CHILD_` prefix to `xcrun simctl launch`.
See the [generated iOS project guide](ios/README.md) and [Android project guide](android/README.md).

## Run the local desktop host

Run this command from the repository root on a desktop with the GPUI prerequisites.

```sh
CARGO_BUILD_JOBS=2 cargo run --locked -p component_explorer \
  --no-default-features --features desktop --bin component_explorer_desktop
```

The launcher uses the catalog action and application state on the device.

## Refresh the desktop after a service restart

Use two terminals at the repository root. Start the service on a loopback address in the first terminal.

```sh
cargo run --locked -p component_explorer --bin component_explorer -- 127.0.0.1:8191
```

Wait for `READY http://127.0.0.1:8191`. Open the complete catalog in the second terminal.

```sh
cargo run --locked -p component_explorer --no-default-features --features desktop \
  --bin component_explorer_desktop -- --server http://127.0.0.1:8191
```

1. Open a component or a story.
2. Stop the service with Control+C in the first terminal. Keep the desktop window open.
3. Change the service code. Repeat the first command at the same address.
4. Check that the same window shows the updated page. Select another component to check the new session.
5. Select **Reload catalog** at the top right to return to a fresh Components catalog.

The desktop keeps the last page visible during an outage. The service sends its identity on `/live` every second.
The desktop reconnects with a new signed session and requests the current public page.
If the new service removes the page, the desktop opens Components. It discards pending edits and old replies.
Changes to the native renderer, bundled assets or theme require a desktop rebuild.

To reset one window from application code, keep its handle before you start the desktop host.

```rust
let config = LiveDesktopConfig::new("/action", "/live", "reload-catalog");
let reload = config.reload_handle();
```

Pass `config` to `run_live_remote_action`. Call `reload.reload_catalog()?` from the control that requests a fresh catalog.

An embedded service can reset every connected window. Store a shared signal before you create the application.

```rust
let live = component_explorer::server::LiveCatalog::default();
ctx.store(live.clone());
let app = component_explorer::server::app(ctx)?;
```

Call `live.reload_catalog()` to request a new Components catalog at the next service announcement.
Each window receives its own session. The local desktop command above starts without a subscription.

## Check the cases

Install Chrome or Chromium. The browser driver starts a separate headless browser for each check.
Set `PRIMAL_TEST_CHROMIUM_BIN` to select a specific executable.
Run `ewe_ui build --target web` in the Explorer example directory before the tests.
Run the test commands from the repository root.

The Rust integration suite opens every case through the registered application actions and reads the returned frames.
The Chromium checks open the cases in both server and local WebAssembly modes.
They also check all four languages across the case, menu and catalog.
The command keeps keyboard focus during a language change. The chosen language stays active after a file refresh and catalog navigation.

```sh
CARGO_BUILD_JOBS=2 cargo test --locked -p component_explorer --test integration
CARGO_BUILD_JOBS=2 cargo test --locked -p component_explorer --test acceptance -- --test-threads=1
```

Build the local browser host before you run the standard browser checks.
Chromium is headless by default. Use `PRIMAL_TEST_HEADFUL=1` in an isolated display for a visible browser run.
Set `EWE_LANGUAGE_CAPTURES` to a directory inside the assigned worktree to keep the language screenshots.
Set `EWE_EXPLORER_CAPTURES` to an existing directory in that worktree to keep the collection, image, dialog and attachment screenshots.
Each file name gives the delivery mode and case.

To run the settings browser checks, use the same local build and Chromium profile setup.

```sh
CARGO_BUILD_JOBS=2 cargo test --locked -p component_explorer --test acceptance settings:: -- --test-threads=1
```

The [settings evidence](../../../../.workbenches/foundation_ui_platforms/stories/02-choose/evidence.md) records the host results.

Use the server overlap check to release a file update and a language reply in both orders.
The test starts its own stream. It uses the same server actions and browser assets as the explorer.

```sh
CARGO_BUILD_JOBS=2 cargo test --locked -p component_explorer \
  --features overlap-acceptance --test acceptance overlap::pending_ -- --test-threads=1
```

Use the local overlap check to exercise both arrival orders in French and Arabic.
Run it from the repository root with Python 3.11 or later and the standard `ewe_ui` builder on `PATH`.
The script keeps the generated test host and its browser files under `.artefacts/foundation-ui-platforms/language/`.
Use `--prepare-all` to build both Explorer and the fixture without starting the tests.
Use `--prepare-only` to save the fixture path for a separate test run with `--features overlap-acceptance`.
The check verifies the final command label, layout direction, focused control, and both file names.

```sh
CARGO_BUILD_JOBS=2 python3 backends/foundation_ui/examples/component_explorer/tests/acceptance/fixtures/prepare_local_overlap.py
```

## Check native server overlap

Start one loopback fixture per mobile arrival order. Set `EWE_NATIVE_OVERLAP_PLATFORM` to `ios` or `android`.

```sh
EWE_NATIVE_OVERLAP_PLATFORM=ios CARGO_BUILD_JOBS=2 cargo test --locked -p component_explorer \
  --features overlap-acceptance --test native_overlap native_server_overlap::serve_native_overlap_fixture \
  -- --exact --ignored --nocapture
```

Open the mobile server app at `/language/concurrent-list` on the printed address.
On Android Emulator, replace the host in the app address with `10.0.2.2`.
Select French and wait for Fichier. Send `POST /probe/publish-files` and verify that Archive appears.
For the other order, start a fresh fixture. Send `POST /probe/hold-language`, then select French.
Wait for `GET /probe/language-held`. Send `POST /probe/publish-files` and verify File and Archive.
Send `POST /probe/release-language`. Check Fichier, Archive and the file named File.
Close the test app and send `POST /probe/stop` when the check finishes.

The desktop acceptance runner starts this fixture and uses its registered initial action.
See the [desktop evidence](../../../../.workbenches/foundation_ui_platforms/stories/01-read-in-my-language/desktop-evidence.md) for the runner command.

The [story evidence](../../../../.workbenches/foundation_ui_platforms/stories/01-read-in-my-language/evidence.md) records each result and the missing host checks.
