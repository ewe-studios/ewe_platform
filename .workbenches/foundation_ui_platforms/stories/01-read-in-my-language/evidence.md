# Language acceptance evidence

Use the [component explorer](../../../../backends/foundation_ui/examples/component_explorer/README.md) to open a case by name.
The [two features](STORY.md) define the seven scenarios. A complete result needs a live host and both delivery modes.
A build, frame test or event bridge test supplies technical evidence for part of a scenario.
See the [desktop evidence](desktop-evidence.md) and [mobile check record](../../checks/mobile-language/progress.md) for device steps and logs.

## Scenario record

Each pair gives Local and Server results, in that order.
**Pass** means the live check covers the scenario. **Partial** means one or more steps still need evidence.
**Separate** means live tests cover the steps in different runs. A single run with the screen reader active remains open.

| Case | Browser | macOS panel | Linux X11 | Linux Wayland | Windows | iOS | Android |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `focused-command` | Separate / Separate | Partial / Partial | Pass / Pass | Pass / Pass | Partial / Partial | Partial / Partial | Separate / Separate |
| `missing-command` | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass |
| `updated-list` | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass |
| `concurrent-list` | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Partial | Pass / Pass | Pass / Pass |
| `photo-order` | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass |
| `private-name` | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass |
| `missing-counter` | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass | Pass / Pass |

### Focus, speech and overlapping updates

- [Linux](desktop-evidence.md#linux-speech-while-the-command-keeps-focus) keeps File focused during the change and records Orca speaking Fichier in both modes.
- [Chromium](desktop-evidence.md#browser-speech-on-isolated-linux) checks keyboard focus during a scripted language action. A separate test focuses Fichier with Orca active.
- [Android](../../checks/mobile-language/progress.md#android-verification-after-the-change) keeps keyboard focus after a tap on Français. [TalkBack](../../checks/mobile-language/progress.md#android-speech) reads Fichier in a separate run.
- [iOS](../../checks/mobile-language/progress.md#apple-simulator-voiceover) reports Fichier Bouton after VoiceOver moves to the translated command. [Keyboard focus and Return](https://github.com/ewe-studios/ewe_platform/issues/2280) remain open.
- [The macOS panel](../../checks/macos-language/progress.md) passes both update orders. VoiceOver and a normal application window remain open.
- [Windows](desktop-evidence.md#windows-fixture-requests) passes both Local orders and the Server language-first order. Server files-first and screen reader speech remain open.

Speech checks use configured language settings. They do not prove automatic per-control voice selection.
The [desktop language metadata issue](https://github.com/ewe-studios/ewe_platform/issues/2267) remains open.

### Supporting evidence

The first request to each of the seven explorer routes returned Hypertext Transfer Protocol (HTTP) status 200 on macOS.
All seven cases pass frame integration for Desktop, iOS and Android protocol targets. The test calls `NativeCore` and reads `RefStore` frames.
Both headless Chromium checks pass on macOS. They exercise all seven cases through server and local WebAssembly delivery.
The focused command keeps keyboard focus when French replaces its label.
An unrelated update keeps current focus. A disabled or removed button does not receive restored focus.
Chromium exposes Fichier as the accessible name and French as the text language in both modes.
Orca reads Fichier in both modes on an isolated Linux display.
The test selects the French voice in Orca and verifies that Speech Dispatcher uses that voice.
The installed Orca version does not automatically select a voice from the text language.
The catalog has 18 authored messages with French, Japanese and Arabic translations.
The translation check verifies all message parameters. The local WebAssembly build and native frame integration pass with this catalog.
Both headless browser tests check all four languages in the real explorer. They check the headings, captions, command, menu and catalog.
The file name stays literal. The command keeps focus during each language change.
An explicit choice, including English, stays active when the catalog opens the list update case.

The generated Apple iOS host runs live in Device Hub on the iPhone 18 Pro simulator with iOS 27.0.
A tap on Français changes the command, sections, titles and photo count. The file name stays `File`.
A tap on Fichier opens the menu once. Refresh changes `Notes` to `Archive`.
The catalog stays French. Reopen the case and choose English to see the original labels and the same file name.
The iOS run covers those visible steps of `focused-command`.
The accessibility snapshot reports Fichier as an enabled button. It reports File as static text.
Native keyboard focus remains open.
Both iOS modes move the command to the right in Arabic. A tap in French opens the menu once.
The native XCTest runner sends Tab to both installed apps. The focus property stays false with Full Keyboard Access off and on.
Both apps show Fichier after the language change. The menu stays closed after Space in both XCTest and the direct simulator input check.
The direct simulator check detects no change in the File button image after ten Tab keys per mode.
Live keyboard focus retention and Return remain open on iOS.
When VoiceOver moves to the command after the change, the iOS 27.0 simulator reports Fichier Bouton in both modes.
When VoiceOver already has focus, its [first speech sample](https://github.com/ewe-studios/ewe_platform/issues/2316) still says File Button after the label changes.
The simulator tests verify the utterance through the platform service. Physical Apple device playback remains open.
See the [VoiceOver check](../../checks/mobile-language/progress.md#apple-simulator-voiceover).
The on-device iOS fixture builds both library slices and runs on the same simulator.
Real taps verify its catalog, French labels, private file name, menu activation and file refresh.
Both iOS hosts run all seven cases. The server app resumes its original French case after the checks.
The updated server preview checks Japanese and Arabic headings, menu counts, selection and the catalog.
Both languages stay active when the catalog opens the list update case. Refresh keeps the locale and file name.
The preview returns to English, then stays open in French with Fichier, Archive and the original File name.
The current preview uses vocabulary 14. The command moves from 101.7 points in Japanese to 246.7 points in Arabic.
The browser and iOS preview retain the original file name when the layout changes.

The initial Android case runs use the staged 0.1.6 mobile library on Android application programming interface (API) 36 emulators.
The updated direction and focus runs use the current renderer and Rust library with wire vocabulary 14.
The on-device build runs the same Rust application through its generated library.
The screen and accessibility tree show the visible results after real taps.
The check covers the French catalog and English return. It covers fallback, the Japanese count, and the file name with braces.
In both Android modes, Tab selects File, a tap on Français keeps its keyboard focus, and Enter opens the menu once.
The Arabic command moves to the right while the private name stays literal.
TalkBack reports Fichier in both modes and the speech engine reports success.
The first test uses an English-primary device and reports an English voice for the French label.
The dedicated emulator uses a French-primary locale in the second test. The French voice synthesizes Fichier in both modes.
See the [TalkBack speech check](../../checks/mobile-language/progress.md#android-speech).

The iOS server view keeps the French command in light and dark appearance. The large text check increases its accessible frame height.
The case heading wraps at the larger text size. The check restores the original display settings.
The initial Arabic mobile preview had a left-to-right layout. See [issue 2259](https://github.com/ewe-studios/ewe_platform/issues/2259).
Wire vocabulary 14 sends the language and direction on the named view. Earlier clients still receive its translated text.
Both Chromium delivery modes move the Arabic command to the right. Returning to English moves it back to the left.
The command keeps keyboard focus. Catalog navigation retains the language and the private file name stays literal.
The Android Core handshake test verifies both wire vocabulary versions in the Rust integration target.
Other display settings and reduced motion still need live checks. See the speech results above.

The runtime test pauses a render during its first message lookup. The active render keeps its original language after the context changes.
The next render uses the new language. Both change directions pass.
The Chromium server check starts a file update while the command has keyboard focus.
It delivers the language reply and the streamed file update in both orders.
The command becomes Fichier and retains focus. The list ends at Archive and the file named File keeps its name.
Before the fix, a delayed language reply replaced Archive with Notes. See [issue 2270](https://github.com/ewe-studios/ewe_platform/issues/2270).

Local frame tests verify both arrival orders in French and Arabic on the Desktop, Apple and Android protocol targets.
Local Chromium receives the file update through the browser data feed. The language reply comes from the selected option.
Both arrival orders preserve the updated file, original name, command focus and current layout direction in French and Arabic.
Local Android verifies both arrival orders with real taps and a controlled file producer.
It checks language, direction, focus, Enter, photo selection and both file names. [Android mounted update evidence](../../checks/mobile-language/android-local-mounted.md)
The generated local Apple application uses the real language action and a controlled file producer.
Both arrival orders pass in French and Arabic. The next file ends at Archive. The private name stays File.
The Arabic command moves from 30.3 to 286 points from the left edge.
The test uses device taps. Live keyboard focus for `focused-command` remains open on Apple.
The ordinary native server apps receive the same independent file update from the test server's live stream.
On Apple and Android, the baseline shows File and Archive while the language reply waits. The reply then restores Notes.
With the mounted update, both server arrival orders keep Archive and the private File name.
Apple and Android verify French and Arabic in both orders. The Apple check restores the French preview and passes the host input guard.
On Android, system touch mode can clear the keyboard focus while the reply waits. The command regains focus after the reply. [Android server evidence](../../checks/mobile-language/android-server-mounted.md)
The owned desktop windows verify both arrival orders on isolated X11 and Wayland.
Both modes keep the named command focused and the selected photo unchanged.
The file update reaches the window while the language reply is held in the file-first case.
The Arabic command moves to the right. The private name stays File.
Hosted macOS passes all eight overlap checks at revision `61c01fc86`.
Hosted Windows passes all four Local overlap checks and two Server checks at that revision.
Both Server files-first checks time out. [Windows receipts](desktop-evidence.md#windows-fixture-requests)

The macOS panel and isolated Linux X11 and Wayland runs check all seven cases in both modes.
Each uses the named desktop focus handle and sends Enter to its own window. The operating system reports the translated accessible name.
Hosted Windows Server 2025 verifies the corresponding Local and Server cases at the signed registration revision `1a46c3880`.
Windows moves the command from x=20 to x=947 in Arabic and returns it to x=20 in English.
The hosted check uses separate owned processes and requires both completion receipts.
[Windows desktop job](https://github.com/ewe-studios/ewe_platform/actions/runs/49185156367/job/151312926102)

Windows and macOS speech and the normal macOS application window remain open.
The macOS AppKit panel preserves the foreground application and physical input, as checked by the guard.

Two browser tabs on one server keep separate language, menu and list state.
The server frame tests cover missing, invalid, expired and evicted view tokens. A forced collision preserves the first document.
See [issue 2252](https://github.com/ewe-studios/ewe_platform/issues/2252).

## Logs

The worktree keeps the current command output and captures under `.artefacts/foundation-ui-platforms/language/`.
Use `ios-french-final-localized.png`, `ios-french-final-menu.png`, `ios-french-final-refresh.png`, and `ios-french-final-catalog.png` to review the iOS states.
Use `ios-french-final-return-english.png` to review the change back to English.
The Apple Device Hub window is in `ios-french-final-native-window.png`.
The device accessibility snapshot is in `ios-french-accessibility.json`.
The on-device iOS build and install logs start with `story-01-ios-native-`.
The on-device command captures start with `ios-on-device-`. Both iOS case runs are in `story-01-ios-case-matrix.log`.
The final restored server view is `ios-four-locales-restored-french.png`.
The Japanese and Arabic captures start with `ios-four-locales-ja` and `ios-four-locales-ar`.
The current live preview log is `story-01-final-ios-direction-preview.log`.
The compatible iOS preview captures start with `ios-direction-preview-`. It stays open in `ios-direction-preview-restored-french.png`.
The dark appearance, text size and direction captures start with `ios-french-dark`, `ios-french-large-text` and `ios-arabic-direction`.
The Chromium captures use `local-` and `server-` names under `browser-captures/`.
See `story-01-final-direction-sessions-chromium.log` for the three live browser tests.
The native frame, handshake and server session results are in `story-01-final-android-hello-and-session.log`.
The paused render test results are in `story-01-language-overlap.log`.
The server browser overlap reproduction and verification logs start with `story-01-live-overlap-`.
The local frame reproduction is `story-01-native-overlap-reproduction.log`.
The local browser data feed check is `story-01-local-overlap-feed-chromium.log`.
The standard Chromium check is `story-01-local-overlap-production-chromium.log`.
The final local frame and server session checks have `story-01-local-overlap-` and `-final.log` in their names.
The local Apple test source and captures are under `native-live-overlap/`. The test starts from the generated local host.
It holds the language reply or the file producer. Its producer runs the refresh action and sends its output through `NativeCore::push_ops`.
Run `native-live-overlap/replay.sh` in the assigned worktree to rebuild the fixture and repeat the guarded test.
See `ios-keyboard-probe/nativeOverlapFinal-xcodebuild.log` for the device checks and `native-live-overlap/native-proof-final-restore.log` for the preview restoration.
The native server captures and producer logs are under `native-server-overlap/`.
See `ios-keyboard-probe/nativeServerOverlapBaseline-xcodebuild.log` and `ios-keyboard-probe/nativeServerOverlapShared-xcodebuild.log` for the Apple server results.
Earlier runs reached the end of the server scenarios and failed during browser shutdown. See [issue 2272](https://github.com/ewe-studios/ewe_platform/issues/2272).
The Android capture and accessibility files start with `android-`.
The action results are in `story-01-android-observations.log` and `story-01-android-on-device-observations.log`.
The current builder and check results are in the [platform progress](../../progress.md).
