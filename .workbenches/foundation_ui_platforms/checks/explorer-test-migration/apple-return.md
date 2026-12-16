# Verify Apple catalog return and language cases

[Story 01](../../stories/01-read-in-my-language/STORY.md) defines the outcomes.
[The migration check](apple-language.md) maps the original observations to the independent cases.
[The direct return check](direct-story-return.md) records the change in `3b988b055`.

## Signed Server on the simulator

The Mac runs macOS 27.2.1 and Xcode 27.2 (27B52). The dedicated Ewe Component Explorer simulator runs iOS 27.0.
The generated Server app uses [the checkout search field][search-field]. The service uses the current source and listens on loopback.
The check uses the existing simulator and installs the generated Server app in place.

The isolated `testServerMissingCommand` passes in 25.301 seconds.
It selects French in the focused case and taps Back to stories.
The catalog responds and opens Missing Command. The counter reads `Photo 2 sur 5`.
The command reads `File` and opens the menu once.

The first full signed run passes seven tests in 181.357 seconds, with zero failures or skips.
Every case creates its original screenshot attachment.
After the controlled run, the restored source builds and all seven cases pass again in 270.510 seconds.
In that run, the Missing Command launch takes 53.08 seconds to reach automation setup. The catalog actions then complete.

| Test method | Observation | Screenshot attachment |
| --- | --- | --- |
| `testServerFocusedCommand` | Fichier opens the menu once. The private name stays File. | `focused-command` |
| `testServerMissingCommand` | File remains usable. The French counter shows the correct numbers. | `missing-command` |
| `testServerUpdatedList` | Notes changes to Archive. Fichier and the private name stay the same. | `updated-list` |
| `testServerConcurrentList` | The ordered list and language actions keep Archive and File. | `concurrent-list-ordered` |
| `testServerPhotoOrder` | The Japanese counter reads `5枚中2枚目`. The selected photo stays second. | `photo-order` |
| `testServerPrivateName` | The French text changes. The private name stays `File {draft}`. | `private-name` |
| `testServerMissingCounter` | Fichier uses French. The counter falls back to `Photo 2 of 5`. | `missing-counter` |

The ordered list check runs each step once. The separate held-reply methods cover overlap.
The [original Local and Server batches][tests] stay registered. Their case body stays intact.

## Default Server catalog

Start the generated Server app at `/` on the dedicated simulator.
The screen shows Components selected, a Stories tab, and the component list.
The process samples idle by 25 seconds. This launch uses the initial Server catalog frame, which has no interactive search field.
The interactive catalog stall remains tracked by [issue 2551](https://github.com/ewe-studios/ewe_platform/issues/2551).

## Local startup before the catalog change

The current arm64 simulator application builds and passes signature verification. Install it over the existing Local application.
The default launch shows `Opening` after 151 seconds. The process uses 98.8 percent of one processor core at that time.
Two samples show repeated SwiftUI `StackLayout` measurements on the main thread.
The Stories control never appears during the probe. The seven Local cases depend on that control.

[The Local launcher][local-app] requests the interactive component catalog through [its core][local-core].
[The catalog][catalog] puts the `catalog-content` stack inside `component-results-scroll`.
The stack holds each component card and its preview. [The renderer][screen] places it inside a `ScrollView`.
[The stack implementation][column] uses an eager `VStack`. The existing list renderer uses a `LazyVStack`.

## Scoped layout check

A temporary copy of the Apple renderer uses `LazyVStack` for the `catalog-content` stack.
The scope uses the same Local Rust library, resource payload, card records, and actions.
The Local app opens Components with its search field, category control, and live card previews.
At 30 seconds the process is idle. The sample shows the main thread waiting for input.

The simulator input check passes in 40.747 seconds with paced typing.
It searches for Avatar, clears the search, opens Checkbox, and returns to Components.
It selects Stories, opens Focused Command, and reads File.
A separate rapid `Avatar` input leaves `A` in the search field. The accessibility snapshot reports matches for `A`.

## Apple catalog frame

[The production change][catalog] uses a `List` for `catalog-content` on the native iOS surface.
The list owns scrolling and contains the card records directly. The existing Apple renderer lays out the rows lazily.
The catalog search replaces the same named list. The named search field stays mounted during search.

[The frame check][catalog-test] fails before the change because `catalog-content` has kind `STACK`.
It passes with the new `LIST` frame, all 84 cards, the Avatar result, and the restored catalog after clear.
The check also verifies that Components starts selected and that the search field keeps its identity.

The rebuilt signed Server passes all seven simulator cases in 192.416 seconds. Missing Command passes in 23.258 seconds.
SpringBoard records a termination signal (SIGTERM) for the app at 08:25:46 on December 16.
This occurs at the end of the final passing test. The test runner then exits normally.

The interactive signed catalog shows Components, the search input, and live previews after returning from a story.
The Checkbox card shows `Update this client to try Checkbox.` and omits its open action on this connection.
The current Swift client declares wire vocabulary 15. [Issue 2569](https://github.com/ewe-studios/ewe_platform/issues/2569) tracks the signed capability limit.

## Local launch and catalog actions

Rebuild the [Local fixture](apple-local-build.md) against the catalog change and install it over the existing simulator app.
The rebuilt application passes its signature check. Its default launch selects Components and shows the Checkbox card.
In the simulator, paced typing shows Avatar and removes Checkbox from the filtered list.
Clear text restores Checkbox. The detail opens and shows the selected-files count.
The test returns to the catalog, selects Stories, opens Focused Command, and reads File.
The check passes in 33.062 seconds on the production Local application.

The production rapid-input test expects `Avatar` and reads `A` from the search field after typing the complete query.
The test fails at that label assertion. [Issue 2568](https://github.com/ewe-studios/ewe_platform/issues/2568) tracks the text loss.

## Controlled wrong results

Each case runs with a temporary wrong input. A short label wait records the actual label at the intended assertion.
The signed run has seven expected failures and zero skips.

| Case | Changed input | Expected label | Actual label |
| --- | --- | --- | --- |
| Focused Command | Choose English. | `Fichier` | `File` |
| Missing Command | Open the story from the English catalog. | `Photo 2 sur 5` | `Photo 2 of 5` |
| Updated List | Leave the list unchanged. | `Archive` | `Notes` |
| Concurrent List | Leave the list unchanged before the language update. | `Archive` | `Notes` |
| Photo Order | Choose English. | `5枚中2枚目` | `Photo 2 of 5` |
| Private Name | Open the original File example. | `File {draft}` | `File` |
| Missing Counter | Open the ordinary counter example in French. | `Photo 2 of 5` | `Photo 2 sur 5` |

## Reproduce the signed checks

Use the Mac and the [Apple test guide][apple-guide]. Build and start the loopback service from the `foundation_ui` worktree.

```sh
CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache \
  cargo build --locked -j 2 -p component_explorer --bin component_explorer
./target/debug/component_explorer 127.0.0.1:8191
```

Build the checked-in Explorer scheme with `EWE_EXPLORER_IOS_SERVER=http://127.0.0.1:8191`.
Use the dedicated simulator and two build jobs. Keep Derived Data in the assigned worktree.
In the test command, turn off parallel testing and select the methods in the table.
Use `-only-testing:LanguageUITests/LanguageUITests/testServerMissingCommand` for the isolated return.

[apple-guide]: ../../../../backends/foundation_ui/examples/component_explorer/ios/README.md#run-the-checks
[catalog]: ../../../../backends/foundation_ui/examples/component_explorer/src/catalog.rs
[catalog-test]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/catalog.rs
[column]: ../../../../mobile/ios/Sources/EweUI/ContainerViews.swift
[local-app]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/ios/fixtures/LocalLanguageApp.swift
[local-core]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/ios/fixtures/local_core.rs
[screen]: ../../../../mobile/ios/Sources/EweUI/Screen.swift
[search-field]: ../../../../mobile/ios/Sources/EweUI/SearchField.swift
[tests]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/ios/LanguageUITests.swift
