# Android language acceptance

[Story 01](../../../stories/01-read-in-my-language/STORY.md) covers seven cases in Local and Server modes.
[Issue 2259](https://github.com/ewe-studios/ewe_platform/issues/2259) tracks focus, speech and direction.

## Terms

- An Android virtual device (AVD) is a named emulator configuration.
- The Local application runs actions on the device. The Server application sends actions to the host.
- TalkBack is the Android screen reader.

## Run on the dedicated emulator

Install both generated Component Explorer applications with the current Android renderer.
Use the Android emulator with a 480 by 1000 pixel display and English as the primary language.
Stop TalkBack before the keyboard and touch checks. The screen reader has its own key commands.
Use the assigned Cargo storage and the Android development tools for this host.
Run this command from the worktree root. Set the serial and device name to match the dedicated emulator.

```sh
EWE_ANDROID_SERIAL=emulator-5596 EWE_ANDROID_AVD=EweStoryMobile \
  cargo test --locked --profile uat -p component_explorer --features android-acceptance \
  --test acceptance -- --include-ignored android:: --nocapture
```

The Valtron test runtime serializes the cases within one process.
Each test checks both device identifiers before it sends input.
It opens each Local case from the catalog and each Server case from its own route.
The Server application uses the Explorer server on a temporary loopback port.
Each case stops its application after success or failure. The loopback server stops when the test ends.

## Device regression

The Android 16 emulator runs the instrumented `ewe.ui.compose.CommandLanguageTest` suite.
The earlier renderer fails the language check twice. The first run also encounters an Android system warning.
The second run confirms the same failure after the warning clears.
Both tests pass with the new renderer. All four property tests pass.
The test reads the language directly from the Android accessibility text.
See [the distinction between language and voice](learnings.md).
The worktree stores the results under `.artefacts/foundation-ui-platforms/story-mobile/android-parity/`.
See `red-clean.log`, `green.log` and `gradle-green.log`.

## Host checks on 14 December 2026

The Rust driver rejects a physical device serial and an incorrect emulator name before input.
The registration check compares the test list with all seven application cases.
Dark Tower runs this check with the Android changes on the clean accessibility branch at `b4a23ea65`.
The check passes. The runner lists 14 live cases. Strict Clippy passes for the acceptance target.
These checks verify test registration and compilation. They do not verify Android interaction.
The shared Mac checkout also contains an unrelated message test change.
Strict Clippy in that checkout reports a Boolean conversion in `tests/acceptance/message.rs` at line 87.

## Live checks on 14 December 2026

The first Rust run uses the rebuilt Local application.
It passes the focused command, missing command, updated list, ordered file refresh, Japanese counter and private name.
The focused command keeps keyboard focus after a touch selects French. Enter opens the menu once.
Arabic mirrors the layout and French restores it.
The device accessibility service returns no root during startup of the missing counter case.
The observation times out. The capture shows the expected catalog control.
The Mac reports high load. This run stops before Server mode.
See `first-live.log` and `missing-counter-timeout.png`.

The final driver gives every mode and case a separate result.
An early replay starts while Android is still starting system services.
The emulator reports 12 stalled processes or operations. The system warning covers the application.
The operator stops the run. One live check passes. The remaining 13 fail or lose the device.
See `final-live.log` and `system-load.log`.

A fresh boot reports two stalled services before Explorer starts.
The operator waits for the launcher to settle, then checks three consecutive accessibility reports.
The default parallel runner completes all 14 live cases and the registration check in 305.47 seconds.
The time limits stay unchanged. No new system warning occurs during the tests.
See `clean-live.log`, `boot-earlier.log` and `postrun-warning.log`.

| Case | Local | Server |
| --- | --- | --- |
| Keep command focus, switch direction and open once | Pass | Pass |
| Keep the original command when its translation is missing | Pass | Pass |
| Keep the translation after a file update | Pass | Pass |
| Keep the updated list after the language change | Pass | Pass |
| Show the Japanese counter and selected picture | Pass | Pass |
| Keep the private name with braces | Pass | Pass |
| Keep the original counter when its translation is missing | Pass | Pass |

The ordered refresh case checks the ordinary application.
Separate earlier checks verify [Local overlap](../android-local-mounted.md) and [Server overlap](../android-server-mounted.md).

## Speech evidence

Both rebuilt applications expose Fichier with the French language tag `fr`.
The separate device probe reads the installed applications. See `live-span-local.log` and `live-span-server.log`.
The English-primary emulator still selects the English voice for the seven-character command in the default profile.
The TalkBack speech display shows Fichier. The language of the speech engine remains a separate result.
See `speech-local-tab2.log`, `speech-local-tab2.png`, `speech-server-tab2.log` and `french/speech-server-tab2.png`.
The [earlier French-primary test](../progress.md#android-speech) uses the French voice in both modes.
The operator restores the original English language and speech settings after the checks.
