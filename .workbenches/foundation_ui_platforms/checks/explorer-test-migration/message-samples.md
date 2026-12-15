# Clipboard and Message sample test migration

[Issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510) tracks the migration.
The [Clipboard], [Message], and [MessageScroller] stories describe the user outcomes.

Each shared case opens a fresh simulated desktop.
Each case applies one trigger after its setup.
The [Clipboard registration], [Message registration], and [MessageScroller registration] run eight cases in each delivery mode.
The Server cases use the in-process service.
The [desktop integration] runs the rejection fixture in Local mode and the row measurement in both modes.

## Original checks and replacements

| Original check | Shared scenario or desktop integration |
| --- | --- |
| [Filter to the Clipboard preview][old-filter]. Type `clipboard` into Gallery search with the native keyboard helper. The clipboard is empty. | [Filtering to the Clipboard preview][clipboard-filter] keeps the clipboard empty. |
| [Open Clipboard][old-open]. Named Enter reaches the Clipboard example. The clipboard is empty. | [Opening the Clipboard example][clipboard-open] asserts that Enter reaches the example and the clipboard stays empty. |
| [Edit the copy field][old-edit]. Type `sample` with the native keyboard helper. Read `Project brief.pdfsample` from the field. The clipboard is empty. | [Editing the copy field][clipboard-edit] requires the field value and checks its exact text. It also checks the empty clipboard. |
| [Copy the current text][old-copy]. Named Enter reaches Copy. The clipboard receives the captured field text. The confirmation says `Copied: Project brief.pdfsample`. | [Pressing Enter on Copy][clipboard-copy] starts with the edited field and an empty clipboard. It checks the activation, clipboard text, and exact confirmation. |
| [Reject a local host copy][old-reject]. Register both actions and open the fixture in a 320 by 160 pixel window. The clipboard is empty before and after named Enter. The surface reports an error. | [The Local rejection fixture][reject] keeps the same actions, window, input, and four assertions. |
| [Type a reply and retry][old-retry]. Open Message with named Enter. Type `sample` with the native keyboard helper. The draft ends in `sample`. Named Enter reaches retry. The full draft stays equal to its captured value. | [Typing the reply draft][message-edit] checks the draft suffix. [Pressing Enter on retry][message-retry] checks activation and the exact retained draft. The renderer case repeats these checks before Back. |
| [Go Back and open the conversation][old-navigation]. Named Enter reaches Back and MessageScroller in the same host session. Scroll to an offset of minus 64 pixels. The earlier row has bounds. | [The renderer case][geometry] replays the original route after retry. It requires the row bounds after the same scroll offset. The shared scroller cases open the conversation and prepare the earlier reading position before the trigger. |
| [Start the response][old-start]. Named Enter reaches Start. The reply reads `The sample response`. The top of Earlier note 6 stays equal to its captured position. | [Starting the response][scroller-start] checks activation and the first reply text. [The renderer case][geometry] checks both again after Back and compares the row top exactly. |
| [Read the next chunk][old-continue]. Named Enter reaches Continue. The same named reply reads `The sample response is ready.`. The earlier row top still equals the original position. | [Reading the next chunk][scroller-continue] starts from the first chunk and checks activation and complete reply text. [The renderer case][geometry] checks both again and compares the top with its position before Start. |

The renderer measures **Earlier note 6**, the legacy row in this Explorer sample.
The [MessageScroller story][MessageScroller] specifies **Message 9** and the **Latest** action.
Those outcomes need their own checks.

## Controlled wrong observations

Change the captured observation after the input. Leave preparation and command routing intact.
For the renderer, change the measured result after the command. Keep the original position for comparison.

| Case | Temporary change | Expected failure |
| --- | --- | --- |
| Filter to Clipboard | Report text on the clipboard after filtering. | The empty clipboard check fails. |
| Open Clipboard | Report text on the clipboard after opening. | The empty clipboard check fails. |
| Edit the copy field | Report `Project brief.pdf` in place of the edited value. | The exact field value check fails. |
| Copy the current text | Report the original clipboard value or replace the confirmation. | The copied value or confirmation check fails. |
| Type the reply draft | Report the draft without the typed suffix. | The draft suffix check fails. |
| Retry the attachment | Report the draft without the typed suffix after retry. | The retained draft check fails. |
| Start the sample response | Report the completed reply after Start. | The first reply text check fails. |
| Read the next chunk | Report the first reply text after Continue. | The complete reply text check fails. |
| Local rejection | Use a missing surface error after the rejected copy. | The error check fails. |
| Renderer row measurement | Add one pixel to the observed row top after Start or Continue. | The exact row-top comparison fails. |

## Verification

Scoped Rust formatting passes on the Mac with `rustfmt --edition 2021 --check`.
A standalone Rust compiler check covers the three shared modules, desktop adapters, registration, and integration against host method signatures.
The source comparison and evidence links pass. The story coverage check reports zero problems for all three story records.
The underlying host behavior and procedural attributes require the full test target.
The Mac test build uses the default profile and the assigned Cargo storage.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
cargo test --locked -j 2 -p component_explorer --test desktop_headless --features desktop-headless-acceptance --no-run
```

The combined Messages, Gallery detail and owned workflow run uses exact test names.
The build adds 142 owned frame checks, 48 simulated desktop outcome checks and 10 integration checks.

| Run | Result | Elapsed test seconds |
| --- | --- | --- |
| Before retirement | All 11 originals and 200 replacements pass. Discovery lists 2,915 tests. | 98.51 |
| Changed observations | All 352 runs fail at their expected assertion lines. | 211.89 |
| After retirement | All 200 replacements pass. Discovery lists 2,904 tests and drops only the 11 originals. | 97.35 |

The runner restores the temporary edits byte for byte before retirement and the final build.
Scoped Rust formatting, Git whitespace and coverage checks for all 118 stories pass.

All three originals, 16 shared registrations and two integration registrations pass.
The changed results produce 32 expected failures.
Both delivery modes detect an altered row position after Start and Continue.
The local rejection fixture detects an unexpected clipboard value or an absent error.

The migrated Clipboard checks cover the edited field value, confirmation, and local error handling.
Copy count, field retention after copy, the fixed-text comparison, and pointer activation need separate evidence.
Message retry count, attachment targeting, focus without activation, and reading direction need separate evidence.
MessageScroller's Latest action, Message 9 position, reply count, jump button placement, and empty state need separate evidence.
Live signed Server, live device input, browser, Apple mobile, Android, and Kit visual checks remain open.

[Clipboard]: ../../stories/46-clipboard/STORY.md
[Message]: ../../stories/82-message/STORY.md
[MessageScroller]: ../../stories/83-message-scroller/STORY.md
[Clipboard registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/clipboard/desktop.rs
[Message registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/message/desktop.rs
[MessageScroller registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/message_scroller/desktop.rs
[desktop integration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/message_samples_simulated_desktop.rs
[clipboard-filter]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/clipboard/spec.rs#L21
[clipboard-open]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/clipboard/spec.rs#L26
[clipboard-edit]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/clipboard/spec.rs#L32
[clipboard-copy]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/clipboard/spec.rs#L41
[message-edit]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/message/spec.rs#L19
[message-retry]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/message/spec.rs#L25
[scroller-start]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/message_scroller/spec.rs#L20
[scroller-continue]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/message_scroller/spec.rs#L28
[reject]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/message_samples_simulated_desktop.rs#L36
[geometry]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/message_samples_simulated_desktop.rs#L55
[old-filter]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/message_samples.rs#L17-L24
[old-open]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/message_samples.rs#L25-L26
[old-edit]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/message_samples.rs#L27-L32
[old-copy]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/message_samples.rs#L33-L42
[old-reject]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/message_samples.rs#L46-L79
[old-retry]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/message_samples.rs#L84-L97
[old-navigation]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/message_samples.rs#L99-L104
[old-start]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/message_samples.rs#L105-L114
[old-continue]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/message_samples.rs#L115-L124
