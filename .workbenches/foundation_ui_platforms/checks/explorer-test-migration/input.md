# Input test migration

The [Input story](../../stories/28-input/STORY.md) and the
[Component Explorer plan](../../plans/component-explorer.md) identify the checks for this split.

| Check | Test | Observation |
| --- | --- | --- |
| Decimal rules | [Input unit tests](../../../../backends/foundation_ui/tests/units/input/mod.rs) | Five display cases preserve signs, grouping, and precision. Five invalid drafts return no display value. |
| Pattern rules | [Input unit tests](../../../../backends/foundation_ui/tests/units/input/mod.rs) | Four display cases preserve partial code groups. Four invalid drafts return no display value. |
| Rendered format | [Explorer Input integration tests](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/input.rs) | Render the amount field with three fractional digits and recover that exact format from its classes. |

All 18 formatter cases match the original inputs and expected results. Each case has one owner.
The submit and mobile focus checks in the same Explorer module retain their original assertions.

## Verification

Run these commands on the arm64 Mac with the configured Cargo cache and worktree target.

```sh
cargo test --locked -p foundation_ui --test units
cargo test --locked -p component_explorer --test integration panels::input::
```

The unit target passed both tests. The Explorer filter passed all three tests.
A source comparison confirmed all moved cases and both retained tests.
The Rust format check and the Git whitespace check passed.

## Controlled failures

The Rust compiler linked temporary test copies to the same libraries that Cargo built.
The unmodified roundtrip check passed in isolation.
Each changed expectation failed at its assertion.

| Changed expectation | Observed value |
| --- | --- |
| Decimal display `-2345.00` | `-2,345.00` |
| Partial code display `xyz1b2` | `xyz-1b2` |
| Recovered format with two fractional digits | Decimal format with three fractional digits |

The temporary copies and their binaries were removed.

## Desktop behavior and rendering

[Issue 2510][issue] moves eighteen desktop checks from commit `58d5f80d9`.
The [Input][input-story] and [Input Group][group-story] stories describe the gallery outcomes.
The [desktop review][desktop-review] lists the supported actions and expected results.

| Original check | Preserved observations | Replacement |
| --- | --- | --- |
| [Clear the message][clear] | Submit `saved` after setting the phone. Enter `x` before each clear. Escape, Enter and a center click empty the draft and restore focus. Each clear keeps the saved status, count of one and both phone readouts. Back shows an empty gallery draft. Typing changes it to `x`. Escape and reopen show an empty detail draft. Phone Escape preserves its digits. Reset empties the phone and restores zero submissions. | [Clear message][review], nine cases per mode |
| [Correct the order][quantity] | Escape keeps `ada`. Submitting `2001` preserves both drafts, shows the range error and accepts zero orders. Backspace and Enter produce the receipt for `200`, count one and restore the quantity prompt. The name remains `ada`. | [Correct quantity][review], three cases per mode |
| [Edit the phone][phone] | Committing `415x55501989` keeps `4155550198`. Backspace changes the raw and formatted readouts. Typing `2` completes the displayed number. No message submission occurs. | [Phone edits][review], three cases per mode |
| [Edit formatted examples][formatted] | Preserve `12345.678` and display `12,345.678`. Keep `abc2z3def` and display `abc-2z3-def`. Reject the final replacement digit. The validation field keeps `12.5` and the currency display stays intact. Reset empties all three drafts. | [Formatted edits][review], five cases per mode |
| [Use locked fields and reveal the password][locked] | Disabled and read-only drafts start nonempty. The disabled field rejects focus. The read-only field accepts focus and rejects typing, Backspace and Escape. Reveal and hide change accessibility exposure of `sample42` and preserve the draft. Reset empties the password. | [Locks and password][review], nine cases per mode |
| [Follow the focused value][focus] | Typing `x` or `4` updates the readout for the focused field. Refocusing the message restores `x`. The password and reset button show `No public value`. A separate accessible label also announces the live `x`. | [Focused value][review], five cases per mode, and the separate label [renderer test][renderer] |
| [Clear the prefilled example][defaults] | Start with text that contains `世界` and an accessible Email role. Enter `a@b.c`. Clear empties the prefilled field and restores focus. The email draft and empty message draft remain. Reset restores the original text and empties email. | [Default fields][review], two cases per mode |
| [Edit appearance examples][appearance] | Append `x` to the centered, right-aligned, plain and colored drafts in order. Check each edit and all four drafts together. Reset restores each original draft. | [Appearance fields][review], five cases per mode |
| [Use the content types][content] | All twelve examples start nonempty, append `7` and announce their distinct labels and roles. Both passwords and the card security code mask each character before and after the edit. No accessibility attribute exposes the private text. All twelve edited drafts remain independent. | [Content types][structured], twelve cases per mode |
| [Use the composed search group][composed] | Enter `q` in search and `a1!b` in filtered search. The filter retains `a1b`. Disabled search rejects focus and its clear action. Enabled clear empties its own field and restores focus. The other search drafts persist. | [Composed search][structured], four cases per mode |
| [Use the context menu][context] | Shift+F10 opens each menu. The custom action reports `q` and restores focus. Copy returns focus and places `q` on the clipboard. Backspace, `a` and Paste produce `aq` and leave the message empty. Escape hides Copy and restores focus. | [Context commands][structured], four cases per mode |
| [Save and restore references][token-states] | Start with person and image references. Save, focus and press Backspace. The person remains and the image disappears. Restore recovers the same reference text. Read-only accepts focus and rejects Backspace. Disabled rejects focus. | [Token states][structured], five cases per mode |
| [Choose a suggestion or completion][suggestions] | Enter `gpu` to show a match. Escape hides it and preserves the draft. Add `i` and select the first match. The result contains `gpui` regardless of case and focus returns. A dollar sign opens completion. Enter inserts a longer value, closes the choice and leaves the message submission count at zero. | [Suggestions and completion][structured], five cases per mode |
| [Select and undo an inline token][token-keys] | Shift+Left and the platform copy keys capture `[Image 1]`. Delete removes the image reference. The platform undo keys restore both the original draft and the same references. | [Token keyboard][structured], three cases per mode |
| [Use suggestion keys and submit free text][list-keys] | Down twice selects the second search match. Up selects the first. Enter inserts `GPUI Kit`. After reset, submit `xz` in the list and `ab` in completion. Their readouts retain the exact text and message submissions stay at zero. | [Suggestion keys][structured], five cases per mode |
| [Reach the suggestion actions][popup] | Scroll the list into view. Type `gpu` and press Down to select the first match. Both actions fit within all four popup edges and measure at least 44 points on each axis. Click six points from the outer edges. Next selects match two and Previous selects match one. Both clicks keep `gpu`. | [Popup edge click renderer test][renderer], both widths and modes |
| [Change the Input size][size] | Each of the four controls fits within the viewport and becomes selected. All 23 fields grow through the sequence. Medium matches the initial heights. The message and search drafts stay `x` and `q` with zero submissions. Reset restores Medium and its original heights. | [Size choices][sizing], five cases per mode, and the field-height [renderer test][renderer], both widths and modes |
| [Measure the centered column][column] | The phone field is at least 400 points wide and within one point of the panel center. The twenty measured rows share its left and right edges. Five actions stay inside the column. | [Centered column renderer test][renderer], both widths and modes |

The [registration][registration] defines 84 fresh cases per delivery mode.
Each case replays its starting actions and observations before the named trigger.
Five cases run at both 640 by 760 and 1320 by 1000 points.
The [renderer checks][renderer] run in both modes and apply the width choices to the three geometry checks.
The [desktop driver][driver] handles focus, simulated keys, clipboard data and accessibility frame data.
The [shared fixture][fixture] opens the same Input and correction routes used by the originals.
In-process Server uses the signed view protocol with a service in the test process.

### Verification of the desktop split

Use the [desktop review commands][desktop-review] on the arm64 Mac.
The test target uses the default profile and the `desktop-headless-acceptance` feature.

| Run | Result | Time in seconds |
| --- | --- | --- |
| Historical baseline | All 18 original functions pass in one process from the earlier desktop executable. | 258.21 |
| Before retirement | All 18 originals, 168 shared cases and four renderer checks pass. | 299.42 |
| Controlled failures | All 168 shared cases and 22 renderer probes fail at the intended checks. | 281.91 |
| After retirement | All 172 replacements pass. Discovery removes exactly the 18 original functions and lists 2,105 tests. | 247.58 |

The historical executable lists 1,340 tests and predates Sidebar.
Only the current Cargo co-run establishes parity before the three original modules retire.
The source map preserves the observations from all 18 originals.
Scoped Rust formatting, the Git whitespace check and the evidence link check pass.
The coverage checks for both stories pass. The full coverage check passes all 118 stories.
Live signed Server, physical devices, browser, Apple mobile, Android and Kit visual comparison require separate results.

### Controlled failures in the desktop split

A temporary test build changes one observed result after setup for each shared case in each mode.
The runner checks the intended assertion in every failed case.
The original source bytes return before the final build.
Temporary sources, logs and test executable copies are removed after verification.

| Changed observation | Check that detects the change |
| --- | --- |
| Reverse the reported focus, activation, visibility, selection or label result. | The scenario rejects the changed result for its named target. |
| Restore the former digit after Backspace or report two accepted orders. | The phone digit or order count assertion fails. |
| Remove one mask character or truncate the copied image label. | The masked length or copied token assertion fails. |
| Change the restored reference after undo. | The exact reference check fails. |
| Suppress the separate live draft label in the observed accessibility data. | The renderer rejects the result in each mode. |
| Move a popup action beyond its border, reduce its width to 43 points, or report the wrong selected match after Previous. | Each of the three popup assertions fails at both widths in both modes. |
| Hold the field at its previous height or move a row edge by one point. | The height or alignment check fails at both widths in both modes. |

[issue]: https://github.com/ewe-studios/ewe_platform/issues/2510
[input-story]: ../../stories/28-input/STORY.md
[group-story]: ../../stories/30-input-group/STORY.md
[desktop-review]: ../desktop-input-review/check.md
[registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/input/desktop.rs
[review]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/input/spec/review.rs
[structured]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/input/spec/structured.rs
[sizing]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/input/spec/sizing.rs
[driver]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/input/infra/drivers/desktop.rs
[fixture]: ../../../../backends/foundation_ui/examples/component_explorer/tests/infra/simulated_input.rs
[renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/input_simulated_desktop.rs
[clear]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L9-L76
[quantity]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L80-L117
[phone]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L121-L150
[formatted]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L154-L194
[locked]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L199-L245
[focus]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L249-L283
[defaults]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L287-L312
[appearance]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_review.rs#L316-L337
[content]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L6-L102
[composed]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L106-L135
[context]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L139-L168
[token-states]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L173-L201
[suggestions]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L205-L237
[token-keys]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L241-L266
[list-keys]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L270-L306
[popup]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_examples.rs#L311-L385
[size]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_sizes.rs#L8-L95
[column]: https://github.com/ewe-studios/ewe_platform/blob/58d5f80d9146e4e28e6f1a4e4a8b198c571b0fc1/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/input_sizes.rs#L100-L162
