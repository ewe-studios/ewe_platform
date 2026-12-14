# Mobile language checks

Use the [language story](../../stories/01-read-in-my-language/STORY.md) and the [command plan](../../stories/01-read-in-my-language/plans/01-command.md).
The checks cover an app with a local action handler and an app with a server action handler.
[Issue 2259](https://github.com/ewe-studios/ewe_platform/issues/2259) tracks direction, focus and speech.

## Initial Android check

A dedicated Android 16 emulator runs the on-device application with English selected.
The first Tab key selects Components. The second Tab key selects the File command.
A tap on Français updates both the visible text and the accessible name to Fichier.
The private file keeps the name File. The command loses keyboard focus.

In Arabic, the command shows ملف and its left edge stays at 36 pixels.
The private file stays at the same left edge. The display is 480 pixels wide.

TalkBack is the Android screen reader. Its developer settings can show the words it sends to the speech engine.
The test enables this display only on the dedicated emulator.
After two Tab keys in French, the command has the green TalkBack focus indicator.
The speech display shows Fichier. The engine reports successful speech for seven characters and the English voice.
The check proves the spoken text. It cannot verify French pronunciation.

The worktree keeps the device evidence under `.artefacts/foundation-ui-platforms/story-mobile/`.
Compare `before-tab2.xml`, `before-fr.xml`, `before-ar.png`, `speak-before-fr.png` and `before-speech-FR.log`.

## Renderer checks

All nine Swift renderer tests pass on macOS.
All four Android property tests pass on the Java Virtual Machine (JVM).
Both suites check that a replacement with the same command name keeps its identity.
Both check left-to-right and right-to-left direction and an unspecified direction.

## Apple simulator checks

The server and local apps use the current Rust core and Swift renderer.
Both modes send language and direction with vocabulary 14.
The simulator accessibility tree gives the same command positions in both modes.

| Language | Command | Left edge in points |
| --- | --- | ---: |
| English | File | 75 |
| French | Fichier | 51.67 |
| Arabic | ملف | 246.67 |
| French again | Fichier | 51.67 |

The private name stays File. One tap opens the translated menu once.
See `ios-server-steps2.log`, `ios-local-steps.log` and both activation captures.
The local check uses the on-device Rust library and a separate simulator app identifier.
After the test, the preview again shows the French menu and the refreshed file list.

The simulator accepts key events with Full Keyboard Access enabled.
The check cannot confirm that Tab selects the command or Space opens its menu.
The check restores the previous keyboard settings and French preview.
A physical Apple device must confirm physical VoiceOver playback.

### Apple keyboard test with XCTest

The generated XCTest runner opens the two installed Explorer apps on the assigned iOS 27 simulator.
Each test locates the File button and sends up to eight Tab keys to that app.
With Full Keyboard Access off and on, both tests fail at the first focus check. They stop before the French change and Return.
The macOS guard reports the same foreground process through both tests. The dedicated simulator preview returns to the French menu.
See `baseline.xcresult` and `fka205.xcresult` under `.artefacts/foundation-ui-platforms/language/ios-keyboard-probe/`.

A second XCTest check captures the full simulator screen and sends Space after a tap selects French.
Both modes show Fichier and the file named File. The focus property stays false and the command has no visible focus ring.
The menu stays closed after Space. See `space.xcresult`, `space-local-sequence.png` and `space-server-sequence.png`.

The direct simulator input check sends ten Tab keys per mode. Each File button crop stays identical to its initial capture.
The accessibility focus field stays false. One Space after the French change leaves the menu closed in both modes.
See `raw-device/` and `raw-xcodebuild.log` in the same probe directory.
The guard reports the same Mac foreground process. The check restores Full Keyboard Access to Off and returns the preview to French.
Keyboard focus, Return activation and VoiceOver speech need separate passing checks.

### Compare standard SwiftUI controls

The same generated runner opens a separate control fixture on the same simulator.
It contains a standard SwiftUI button, an explicitly focusable button and a text field.
A tap activates the standard button. Its XCTest keyboard focus stays false during the Tab sequence.
With Full Keyboard Access off, the first Tab focuses the text field. The next two Tabs and the letter k enter that field.
With Full Keyboard Access on, Tab reaches the text field. The letter k leaves its value unchanged.
The fixture assigns SwiftUI focus state to the explicitly focusable button. XCTest still reports its focus as false.
Space and Return leave its activation count at zero in both settings.
See `control.xcresult` and `controlOff.xcresult` in the probe directory.

The direct simulator key input also places Tab and k in the text field with Full Keyboard Access on.
Its Space and Return checks leave both button counts at zero. See `control-raw/` and `controlraw-xcodebuild.log`.
The GameController framework reports no connected hardware keyboard in the fixture. See `keyboardConnection.xcresult`.
The simulator returns to Full Keyboard Access off and the Explorer preview returns to French.
Qualify the keyboard path with the standard button before using it to test Explorer focus. See [issue 2280](https://github.com/ewe-studios/ewe_platform/issues/2280).

A disposable iPad simulator boots the same iOS 27.0 runtime while the Mac stays locked.
The test runner starts but no case reports a result. The test stops under high host load.
The guard observes no foreground or physical input change. The test shuts down and removes the disposable iPad.
See `probe.log` and `host-guard.log` in `.gallery-acceptance.local/story-mobile/ipad-keyboard/`.

## Android verification after the change

The Android 16 emulator runs both applications with the new renderer and native library.
The server and local action handlers return the same result.

1. Press Tab twice. The accessibility tree reports keyboard focus on `file-command`.
2. Tap Français. The same command retains keyboard focus and shows Fichier.
3. Press Enter once. The translated menu opens once.
4. Tap العربية. The command moves to the right. The private name stays File.
5. Tap Français again. Both elements return to their original left edge.

| Language | Command bounds in pixels | Private name bounds in pixels |
| --- | --- | --- |
| English | 36 to 110 | 36 to 59 |
| French | 36 to 130 | 36 to 59 |
| Arabic | 375 to 444 | 421 to 444 |
| French again | 36 to 130 | 36 to 59 |

The screen width is 480 pixels. Both outer margins measure 36 pixels.
See `android-server-steps5.log`, `android-local-steps4.log` and the matching accessibility trees and screen captures.

## Android speech

Both applications run again with TalkBack and the Google speech engine.
A separate run avoids an accessibility tree request that can disconnect TalkBack.
The engine first stops responding under high Mac load. It restarts before the checks below.

| Mode | Focus indicator and TalkBack speech display | Successful engine event |
| --- | --- | --- |
| Local | `local-delay-up.png` shows Fichier | `android-local-speech.log` at 07:35:13 |
| Server | `server-up3.png` shows Fichier | `android-server-speech.log` at 07:35:54 |

Both screens show a green outline around the French command.
In each case, the event reports seven characters from the TalkBack process.
The first run uses an English-primary system. Both modes speak the French label with the English voice.
The second run selects French (France) as the primary language on the dedicated emulator and disables engine language detection.
Both modes show Fichier in the TalkBack speech display and report successful synthesis with the French voice.
The Local event occurs at 13:00:24.193 and the Server event occurs at 12:56:56.184. Each event has seven characters.
See the `*-fr-default-tab-2.png` captures and `*-fr-default-speech.log` under `.gallery-acceptance.local/story-mobile/final-speech/`.
The isolated emulator sends no audio to the owner Mac. This check verifies the voice the speech engine used.

## Focus safety

The local Android app starts with touch input. Selecting French by touch leaves all commands without keyboard focus.
Two Tab keys select File. A third selects the refresh command.
Switching to English keeps focus on refresh. File cannot reclaim it.
The test returns to the catalog, opens the case again and selects French by touch.
No command has keyboard focus. See `android-safety.log` and `safety-local-*.xml`.

A disabled or removed command leaves the focus registration scope.
The property test calls the same removal method before the next language change.
This check covers the owner logic. The example does not disable the command on the emulator.

## Android Local mounted updates on 14 December 2026

The [ordinary app and both update orders](android-local-mounted.md) pass on the dedicated Android emulator.
The command keeps focus and opens once. Arabic mirrors the layout. French restores it.
Both delivery orders preserve Archive, the private name File and picture 2 of 5.
The ordinary app is back on the test device. The emulator is off.

## Android Server updates on 14 December 2026

The [ordinary Android Server app](android-server-mounted.md) reproduced the stale file list when the held language reply arrived last.
Both orders now pass on the isolated emulator. The command regains focus when the language reply arrives.
The private file name and selected picture stay unchanged. Enter opens the menu once.
The final shared fixture passes all four combinations of French or Arabic and the two update orders.
The first Arabic run timed out during repeated captures. A single intermediate capture verifies the same list with unchanged time limits.
The isolated servers and emulator are off.

## Apple simulator VoiceOver

The assigned iOS 27.0 simulator runs both generated applications. Xcode 27.2 builds and runs the test.
Each test selects Français and uses the native XCTest VoiceOver service to move its accessibility focus.
VoiceOver reports Fichiers En-tête for the heading, then Fichier Bouton for the command.
Both mode tests pass. They require the full command utterance and its role.
The host guard detects no foreground process or physical input change. The test restores the earlier VoiceOver state.
See `voiceoverExact-xcodebuild.log`, `voiceoverExact-host-guard.log` and `voiceoverExact.xcresult` under the worktree directory `.gallery-acceptance.local/story-mobile/voiceover-final/`.
Physical speaker playback and hardware keyboard acceptance remain open.
