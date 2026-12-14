# Story 01 on the Apple simulator

[Story](../../../stories/01-read-in-my-language/STORY.md) · [Original mobile checks](../progress.md) · [Explorer test instructions](../../../../../backends/foundation_ui/examples/component_explorer/ios/README.md#check-the-language-examples)

## Results on 14 December 2026

The dedicated iPhone simulator runs iOS 27.0. Xcode 27.2 supplies the test tools.
Local runs the Rust application on the simulator. Server sends the action to a Rust service on this Mac.
VoiceOver is the Apple screen reader. XCTest reads its spoken text through the simulator service.

| Check | Local | Server |
| --- | --- | --- |
| Focus the command with VoiceOver after selecting French | Fichier Bouton | Fichier Bouton |
| Focus the English command while the language reply waits | File Button | File Button |
| Read the updated accessibility label after the reply | Fichier | Fichier |
| Read the first VoiceOver utterance after the reply | File Button | File Button |
| Read the private file name after the reply | File | File |
| Use a touch after VoiceOver stops | One menu opening | One menu opening |
| Focus the command with Tab and activate it with the keyboard | Open | Open |

[Issue 2316](https://github.com/ewe-studios/ewe_platform/issues/2316) tracks the old VoiceOver utterance.
[Issue 2280](https://github.com/ewe-studios/ewe_platform/issues/2280) tracks keyboard input on the simulator.
The speech checks do not verify audio playback on a physical device.

## Method

1. Select French and hold the language reply.
2. Start VoiceOver and move to the File command.
3. Check the current utterance before the reply.
4. Release the reply without touching another control.
5. Wait for the same command to show Fichier.
6. Read the current utterance before any further navigation.
7. Check the file name and disable VoiceOver.
8. Tap Fichier and check the menu count.

The Local test uses a notification to release the generated application's pending action.
The Server test uses the [Rust service](../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/fixtures/native_server_overlap.rs) to release the pending reply.
The test guard records concurrent Mac input and no change of foreground application during this run.
The simulator returns to the English preview with VoiceOver off.
The test service reports a successful shutdown.

## Saved results

The assigned worktree keeps the test results in `.gallery-acceptance.local/story-mobile/`.

- `voiceover-final/voiceoverExact-xcodebuild.log` contains both French utterances after navigation.
- `ios-parity/held1-xcodebuild.log` contains both initial checks after the reply.
- `ios-parity/held1.xcresult` contains the Xcode result bundle.
- `ios-parity/held1-host-guard.log` records the foreground application and test exit.
- `ios-parity/held1-server.log` records service startup and shutdown.

## Starter application checks

The [language test target](../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/ios/LanguageUITests.swift) builds with the Explorer scheme.
The checks use test application identifiers on the dedicated simulator.
The Local launcher delays the language reply only when the test requests it.

- `ios-parity/held2-xcodebuild.log` records five more speech checks and the next and previous utterances in each mode.
- `ios-parity/heldStarter1-xcodebuild.log` records a passing Local check with the private file in focus.
  The Local command check still reports “File Button”.
  The Server service fails to move to the next item. This run gives no Server speech result.
- `ios-parity/heldStarter1-server.log` records a successful stop after the service error.
- `ios-parity/touch1.xcresult` contains fourteen screenshots. All seven examples pass in both modes.
  Local takes 74.6 seconds. Server takes 90.7 seconds.
  The list case here applies the changes in sequence. The separate overlap check delays one reply.
  These results measure touch and text. Keyboard and speech use separate checks.
- `ios-parity/touch1-host-guard.log` records a zero exit status and no foreground change.

The Local launcher builds again with the optional hold setting and the unchanged renderer.
The test source passes the Swift type check and formatting check.
These checks reuse the prepared resource inputs and generated Rust bindings in the worktree.
The fourteen touch checks use the existing Local application and the starter Server application.
The new hold setting still needs a simulator replay.

## Focused name update

The exact starter build reproduces [issue 2316](https://github.com/ewe-studios/ewe_platform/issues/2316) in both modes.
The Local launch flag holds and releases the reply.
The file stays unchanged. Both commands still open the menu once.
The English preview returns after the checks. VoiceOver stops and the Rust service shuts down.

| Check before the fix | Local | Server |
| --- | --- | --- |
| Navigate to the French command | Fichier Bouton | Fichier Bouton |
| Hold the reply while the reader stays on File | File Button | File Button |
| Release the reply while the reader stays on the command | File Button | File Button |
| Navigate back to the command after the reply | Fichier Bouton | Fichier Bouton |

The [Apple test service](https://developer.apple.com/documentation/xcuiautomation/xcuivoiceoverservice) returns spoken text.
The [system completion event](https://developer.apple.com/documentation/uikit/uiaccessibility/announcementdidfinishnotification) reports the announcement and success status.
The test compares both observations. It counts focus changes during the update and checks the next and previous items.

- `ios-parity/heldStarter2-xcodebuild.log` records both stale utterances and the unchanged private file.
- `ios-parity/speech1-xcodebuild.log` records both successful navigation checks.
- `ios-parity/voiceControl2-xcodebuild.log` compares five standard SwiftUI buttons.
- `ios-parity/localProbe1-observations` contains one successful announcement and the focus changes on the dedicated Local simulator.
- `ios-parity/keys1-xcodebuild.log` records the separate keyboard control.

The keyboard control now detects a connected keyboard. Tab focuses the text field and stays there.
Setting SwiftUI focus on the button leaves the control without focus. Space and Return keep the activation count at zero.
[Issue 2280](https://github.com/ewe-studios/ewe_platform/issues/2280) remains open.

## Results after the focused name fix

All four checks pass on the dedicated iOS simulator.
The renderer checks the original button and label before the update.
It checks the element identity, new label and VoiceOver focus after SwiftUI updates the accessibility tree.

| Check | Local | Server |
| --- | --- | --- |
| Command in focus during the update | One successful Fichier announcement | One successful Fichier announcement |
| Private file in focus during the update | File, no announcement | File, no announcement |
| Focus changes during either update | Zero | Zero |
| Navigate back to the command | Fichier Bouton | Fichier Bouton |
| Tap the command after VoiceOver stops | One opening | One opening |

The Xcode result bundle is `ios-parity/heldFix2.xcresult` under the saved results directory.
The `heldFix2-xcodebuild.log` file records all four results.
The `heldFix2-host-guard.log` file records no foreground change.
The `heldFix2-focused-server.log` and `heldFix2-unfocused-server.log` files record two successful service stops.
VoiceOver returns to off. The simulator shows the English preview.
These results verify [issue 2316](https://github.com/ewe-studios/ewe_platform/issues/2316) on the simulator.
They do not establish physical speaker output or keyboard activation.
