# component_explorer

Open `component_explorer.xcodeproj` in Xcode. Select an iPhone simulator and the `component_explorer` scheme.

Set `EWE_SERVER` in the scheme environment. The default address is `http://127.0.0.1:8080`.
The debug build declares a Hypertext Transfer Protocol (HTTP) exception for `127.0.0.1`. Use Hypertext Transfer Protocol Secure (HTTPS) for other addresses.
Run the scheme. The screen requests the native representation from `GET /` by default.
This generated project uses the checkout Swift package for the negotiated index API.
See the [mobile SDK release issue](https://github.com/ewe-studios/ewe_platform/issues/1731).
Set `EWE_INDEX_PATH` to select a different view route.
Set `EWE_INDEX_PATH=/language/focused-command` to open the command case.
Set `EWE_SERVER_ACTIONS=component_catalog,open_language,change_language,refresh_language_files,open_language_file` to enable the case actions.
See the [explorer launch guide](../README.md) for the service address and simulator commands.

Run your server for **component_explorer**, or set `EWE_SERVER` in the Xcode scheme to a compatible endpoint you already host.

Build from a shell with Xcode selected. Use the assigned worktree for the build output.
Link `../application/target` to the worktree Cargo target before the resource build.

```sh
workspace=$(git rev-parse --show-toplevel)
DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer \
  xcodebuild -project component_explorer.xcodeproj -scheme component_explorer \
  -destination 'generic/platform=iOS Simulator' -jobs 2 \
  -derivedDataPath "$workspace/.artefacts/component-explorer-ios" build
```

The checkout provides the EweUI library that renders the controls.

## Launch artwork

Replace `../public/icon.png` with an opaque square image. Replace `../public/splash.png` with a centered image.
Set the light and dark background colors in `../public/launch-theme.toml`. Rebuild to package the updated files.

## Application resources

Declare shared files in `../application/resources.toml`.
The project build runs Cargo before packaging the bundle or application assets.
Install Rust and Cargo before the first project build.
The sample includes a shared title, a generated version, and a browser-only script.
Use the same logical name when reading a file on each platform.

## Check the language examples

Use a dedicated iPhone simulator. Start the Explorer server and install the Local Explorer application on that simulator.
Use the Local application identifier for `EWE_EXPLORER_IOS_LOCAL_APP`.
Set `EWE_EXPLORER_IOS_SERVER` to the loopback server address.
The tests use the generated Server application by default.
Set `EWE_EXPLORER_IOS_SERVER_APP` only to select a different installed Server application.

### Prepare the Local test application

Generate an [on-device starter](../../../../foundation_ui_native/docs/getting-started/index.md#generate-one-starter) inside the worktree.
Use an unused output directory and an application identifier reserved for this simulator.

```sh
workspace=$(git rev-parse --show-toplevel)
ewe_ui new --name component_explorer --target ios --app-id io.ewe.examples.componentexplorer.local \
  --host on-device --output "$workspace/.artefacts/explorer-local"
```

1. Add the Explorer checkout as the `component_explorer` dependency in the generated `native-core/Cargo.toml`. Disable its default features.
2. Use the same checkout for the native runtime and context dependencies. These libraries supply the Rust types for both projects.
3. Replace `native-core/src/lib.rs` with the [Explorer entry points](../tests/acceptance/ios/fixtures/local_core.rs).
4. Replace `ios/App/App.swift` with the [Local test launcher](../tests/acceptance/ios/fixtures/LocalLanguageApp.swift).
5. Append the [debug speech observer](../tests/acceptance/ios/fixtures/VoiceOverObservation.swift) to the same file.
6. Point the generated Xcode project at the checkout Swift package. Use the same package as the Server project.
7. From the generated application directory, use the following command to build and install the starter.

```sh
ewe_ui run --target ios --device "${EWE_IOS_UDID:?}"
```

Return to the checked-in Explorer `ios` directory for the next command.

### Run the checks

Run the [language tests](../tests/acceptance/ios/LanguageUITests.swift) from this directory.
Set `EWE_IOS_UDID` to the unique device identifier of the dedicated simulator.
Set `EWE_EXPLORER_IOS_LOCAL_APP` to the identifier of the Local application that opens the component catalog.

```sh
workspace=$(git rev-parse --show-toplevel)
DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer \
  xcodebuild test -project component_explorer.xcodeproj -scheme component_explorer \
  -destination "platform=iOS Simulator,id=${EWE_IOS_UDID:?}" -jobs 1 \
  -derivedDataPath "$workspace/.artefacts/component-explorer-ios" \
  -parallel-testing-enabled NO \
  EWE_EXPLORER_IOS_LOCAL_APP="${EWE_EXPLORER_IOS_LOCAL_APP:?}" \
  EWE_EXPLORER_IOS_SERVER="${EWE_EXPLORER_IOS_SERVER:?}" \
  EWE_EXPLORER_IOS_VOICEOVER="${EWE_EXPLORER_IOS_VOICEOVER:-NO}" \
  EWE_EXPLORER_IOS_KEYBOARD="${EWE_EXPLORER_IOS_KEYBOARD:-NO}"
```

Each application checks seven language examples. The list check applies one update at a time.
Use the [overlap check](../README.md#check-native-server-overlap) to test simultaneous updates.
Each example adds a screenshot to the Xcode test result.

- Set `EWE_EXPLORER_IOS_VOICEOVER=YES` on Xcode 27 and iOS 27 with VoiceOver off.
  The test selects French and checks for the exact spoken command “Fichier Bouton”.
  It checks the spoken name after the update. [Issue 2316](https://github.com/ewe-studios/ewe_platform/issues/2316) tracks speech during an update.
- Set `EWE_EXPLORER_IOS_KEYBOARD=YES` with a dedicated keyboard and Full Keyboard Access.
  Tab must focus File. After the language change, Space must open the menu once.
  [Issue 2280](https://github.com/ewe-studios/ewe_platform/issues/2280) tracks the simulator keyboard limitation.

Xcode skips checks that lack their required settings. Count only the checks that run.

### Verify speech across a pending reply

Use Xcode 27, the iOS 27 simulator and the same VoiceOver setting as above.
A single tap with VoiceOver active moves the screen reader to the language control.
These tests hold the reply so the reader can focus File before the application changes the command.

1. Use the Local test application above. Only the held tests set `EWE_EXPLORER_HOLD_LANGUAGE=YES` at launch.
2. Start two [native Server fixtures](../README.md#check-native-server-overlap). Each fixture accepts one client.
3. Add the three build settings below to the previous `xcodebuild` command. Run these tests serially.

| Build setting | Value |
| --- | --- |
| `EWE_EXPLORER_IOS_HELD_LOCAL_APP` | The Local test application's identifier |
| `EWE_EXPLORER_IOS_HELD_SERVER` | The first fixture address for the focused command |
| `EWE_EXPLORER_IOS_UNFOCUSED_SERVER` | The second fixture address for the private file |

`testLocalHeldReply` and `testServerHeldReply` focus File while the reply waits.
The test releases the reply without a touch.
The debug observer counts focus changes and completed VoiceOver announcements.
The focus count must stay unchanged. The system must confirm exactly one successful announcement of “Fichier”.
VoiceOver adds the button role when the reader navigates to the command.
The next item must read “File”. Moving back must read “Fichier Bouton”.
`testLocalUnfocusedReply` and `testServerUnfocusedReply` keep the private file in focus while the command changes.
The file must still read “File” without any announcement. Each test finishes with one menu opening.
After the Server checks, stop both fixtures as the native Server instructions describe.
