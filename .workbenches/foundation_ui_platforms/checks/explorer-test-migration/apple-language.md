# Apple language test migration

[Story 01](../../stories/01-read-in-my-language/STORY.md) defines the seven language cases.
The [Explorer correction plan](../../plans/component-explorer.md#one-scenario-per-user-outcome) requires independent host and delivery registrations.
The draft for the [Apple test target] adds one typed case for each Local and Server pair. Both original batches remain registered.

## Cases and observations

Each registration launches the application and confirms the English opening state.
The remaining routes go through the catalog. Each route selects the locale that the original batch uses before opening it.
Each screenshot keeps the original attachment name.

| Case | User observations |
| --- | --- |
| `FocusedCommand` | French shows Fichier. The private name remains File. The command opens the menu once. |
| `MissingCommand` | The count reads Photo 2 sur 5. The untranslated command reads File and opens its menu once. |
| `UpdatedList` | Refresh changes Notes to Archive. The command stays Fichier and the private name stays File. |
| `ConcurrentList` | English shows File. Refresh shows Archive. French shows Fichier and preserves Archive and File. The case keeps the original order of actions. |
| `PhotoOrder` | Japanese shows the original counter and selected photo text. |
| `PrivateName` | French shows Fichier and Photo 2 sur 5. The private name stays File {draft}. |
| `MissingCounter` | French shows Fichier. The counter falls back to Photo 2 of 5 and the private name stays File. |

The four held or unfocused reply methods check delivery during another action.
The two keyboard and two VoiceOver methods keep their original input and observations.
The [Apple test guide] gives each prerequisite. The keyboard issue remains under [issue 2280](https://github.com/ewe-studios/ewe_platform/issues/2280).

## Controlled wrong results

| Case | Changed action | Expected failed observation |
| --- | --- | --- |
| `FocusedCommand` | Select English in place of French. | File fails the Fichier check. |
| `MissingCommand` | Enter the case from the English catalog. | The counter fails the French text check. |
| `UpdatedList` | Leave the list unchanged. | Notes fails the Archive check. |
| `ConcurrentList` | Leave the list unchanged before the language update. | Notes fails the Archive check. |
| `PhotoOrder` | Select English in place of Japanese. | The counter fails the Japanese text check. |
| `PrivateName` | Open the ordinary File example. | File fails the File {draft} check. |
| `MissingCounter` | Open the ordinary counter example. | The French counter fails the English fallback check. |

## Mac verification

The dedicated Ewe Component Explorer simulator runs iOS 27.0.
The host uses Xcode 27.2 and Swift 6.4.2.
The test runner uses the generated Server app, an installed Local app and a loopback service.

- The original Local batch reaches Photo Order. The installed December 13 fixture shows `Selected photo: 2` in English.
  The December 14 source expects the Japanese selected photo label. The earlier fixture cannot supply current Local evidence.
- The original Server batch initially fails to terminate the installed Server app.
  After the current Server app installs, the batch enters the catalog and the app aborts.
- The isolated Server Missing Command case reproduces the same catalog crash.
  UIKit rejects an infinite width from [the search field][search-field]. See [issue 2340](https://github.com/ewe-studios/ewe_platform/issues/2340).

The current Local fixture build stopped when UniFFI generated includes that cross the shared registry link.
Issue [2101](https://github.com/ewe-studios/ewe_platform/issues/2101) records the same nine template errors.
The old Local fixture stays available. It has no current verification result.

The search field uses UIKit fitting widths for unspecified and unbounded proposals.
The dedicated simulator directly measured 393 × 56 for unspecified, 10,000 × 56 for unbounded and 320 × 56 for a width of 320.
All three [renderer regression tests][search-tests] pass in 0.40 seconds on the dedicated simulator.
The full package test command stops before the runner because it also builds the desktop observer for iOS.
Issue [2554](https://github.com/ewe-studios/ewe_platform/issues/2554) tracks that error.
A temporary package manifest omits that executable and compiles the same renderer and tests.
Commit [82c0df48a](https://github.com/ewe-studios/ewe_platform/commit/82c0df48a) contains the verified renderer change and tests.

The catalog still fails to finish layout after UIKit accepts the search size.
A simulator process sample shows repeated SwiftUI stack measurements on the main thread.
Issue [2551](https://github.com/ewe-studios/ewe_platform/issues/2551) tracks the layout stall.
The isolated `testServerFocusedCommand` passes on the simulator in 23.529 seconds.
The other independent Apple checks and controlled results remain open. Both batches stay registered until the replacements pass.

## Reproduce the checks

1. Use the dedicated simulator with iOS 27.0 and full Xcode 27.2.
2. Follow the [Apple test guide] to install the current Local application and start the loopback service.
3. Use the checked-in Explorer scheme and select `testLocalLanguageCases` and `testServerLanguageCases`.
4. Select the named Local and Server checks to verify the individual scenarios.

The following command selects the original batches. Set the simulator identifier and loopback address as described by the guide.
Run it from the Explorer `ios` directory.

```sh
DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer \
  xcodebuild test -project component_explorer.xcodeproj -scheme component_explorer \
  -destination "platform=iOS Simulator,id=${EWE_IOS_UDID:?}" \
  -parallel-testing-enabled NO \
  -only-testing:LanguageUITests/LanguageUITests/testLocalLanguageCases \
  -only-testing:LanguageUITests/LanguageUITests/testServerLanguageCases \
  EWE_EXPLORER_IOS_LOCAL_APP="${EWE_EXPLORER_IOS_LOCAL_APP:?}" \
  EWE_EXPLORER_IOS_SERVER="${EWE_EXPLORER_IOS_SERVER:?}"
```

For the sizing regression, copy `Package.swift` into a temporary worktree directory and link its `mobile` directory to the checkout.
Remove the `EweDesktopObserver` executable target from the temporary manifest.
Run the following command there. The selected class uses the checkout renderer and test source.

```sh
DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer \
  xcodebuild test -scheme EweUI-Package \
  -destination "platform=iOS Simulator,id=${EWE_IOS_UDID:?}" \
  -parallel-testing-enabled NO -only-testing:EweUITests/SearchFieldTests
```

[search-tests]: ../../../../mobile/ios/Tests/EweUITests/SearchFieldTests.swift
[search-field]: ../../../../mobile/ios/Sources/EweUI/SearchField.swift

[Apple test target]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/ios/LanguageUITests.swift
[Apple test guide]: ../../../../backends/foundation_ui/examples/component_explorer/ios/README.md#run-the-checks
