# Component explorer

Open a case to use a shared Foundation control through its application state and named actions.
The catalog lists the seven language cases from [Read in my language](../../../../.workbenches/foundation_ui_platforms/stories/01-read-in-my-language/STORY.md).
Each case opens directly at `/language/<case-name>`.

## Run the server

Run this command from the repository root. On macOS, use the configured Cargo storage for this worktree.

```sh
CARGO_BUILD_JOBS=2 cargo run --locked -p component_explorer -- 127.0.0.1:8191
```

Open the address printed by the server. Select a case in the catalog.
The browser can also open `/language/focused-command` directly. Choose French and observe the **Fichier** command.
The private file name remains **File**. The title, headings and photo count use French.
Open the command to see the file menu count. Select **Composants** to return to the French catalog.
Choose another language to read the same interface in English, Japanese or Arabic.
Return to the catalog and open another case. The chosen language stays active in that view.
A fresh visit to `/language/updated-list` starts in French so you can exercise the refresh immediately.

## Run the generated local browser host

Run the standard build from this example directory.
On the Mac worktree, link `web/target` to the assigned Cargo target for this build.
Remove the temporary link after the build.

```sh
CARGO_BUILD_JOBS=2 ewe_ui build --target web
```

Serve the generated `web/dist` files and open the catalog. [Web preview guide](../../../../bin/ewe_ui/docs/operations/running.md#serve-a-generated-web-build)
The acceptance check serves the same files on an isolated loopback address.

## Run the generated iOS host

Use full Xcode and an installed iPhone simulator runtime. Keep the explorer server running.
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

## Check the cases

The Rust integration suite opens every case through the registered application actions and reads the returned frames.
The Chromium checks open the cases in both server and local WebAssembly modes.
They also check all four languages across the case, menu and catalog.
The command keeps keyboard focus during a language change. The chosen language stays active after a file refresh and catalog navigation.

```sh
CARGO_BUILD_JOBS=2 cargo test --locked -p component_explorer --test integration
CARGO_BUILD_JOBS=2 cargo test --locked -p component_explorer --test acceptance -- --ignored --test-threads=1
```

Build the local browser host before you run the standard browser checks.
Chromium is headless by default. Use `PRIMAL_TEST_HEADFUL=1` in an isolated display for a visible browser run.
Set `EWE_LANGUAGE_CAPTURES` to a directory inside the assigned worktree to keep the browser screenshots.

Use the server overlap check to release a file update and a language reply in both orders.
The test starts its own stream. It uses the same server actions and browser assets as the explorer.

```sh
CARGO_BUILD_JOBS=2 cargo test --locked -p component_explorer \
  --features overlap-acceptance --test acceptance overlap::pending_ -- --ignored --test-threads=1
```

Use the local overlap check to exercise both arrival orders in French and Arabic.
Run it from the repository root with Python 3.11 or later and the standard `ewe_ui` builder on `PATH`.
The script keeps the generated test host and its browser files under `.artefacts/foundation-ui-platforms/language/`.
The check verifies the final command label, layout direction, focused control, and both file names.

```sh
CARGO_BUILD_JOBS=2 python3 backends/foundation_ui/examples/component_explorer/tests/acceptance/fixtures/prepare_local_overlap.py
```

## Check native server overlap

Start one loopback fixture per mobile arrival order. Set `EWE_NATIVE_OVERLAP_PLATFORM` to `ios` or `android`.

```sh
EWE_NATIVE_OVERLAP_PLATFORM=ios CARGO_BUILD_JOBS=2 cargo test --locked -p component_explorer \
  --features overlap-acceptance --test acceptance native_server_overlap::serve_native_overlap_fixture \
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
