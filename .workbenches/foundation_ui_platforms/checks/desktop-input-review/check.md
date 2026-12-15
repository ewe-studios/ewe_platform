---
id: desktop-input-review
trigger: workbench
scope: Edit independent drafts in the Input panel and the quantity correction story
---

# Check short text and form correction

Use the [Input checklist](../explorer-coverage/03-forms.md#input) and the [correction story](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/03-enter/STORY.md).
Compare the [first reference page](../../design/explorer-review/reference/light/36-input-visual-only.jpg),
[formatting examples](../../design/explorer-review/reference/light/36-input-visual-only-page2.jpg)
and [advanced editing examples](../../design/explorer-review/reference/light/36-input-visual-only-page3.jpg).
Check the draft and phone fields against the Kit examples above.

## Run

Use the assigned Cargo home and shared target. Run the test from the repository root.

```sh
cargo test --locked -p component_explorer \
  --features desktop-headless-acceptance --test desktop_headless -- \
  input::desktop::review:: input::desktop::structured:: input::desktop::sizing:: --test-threads=1
cargo test --locked -p component_explorer \
  --features desktop-headless-acceptance --test desktop_headless -- \
  input_integration:: --skip number_input_integration:: --test-threads=1
cargo test --locked --offline --profile uat -p component_explorer \
  --features desktop-headless-acceptance --test integration -- panels::input::
```

The [desktop acceptance checks][acceptance] and [renderer checks][renderer] use the simulated desktop window.
Each check covers Local and in-process Server delivery.
The [migration record](../explorer-test-migration/input.md#desktop-behavior-and-rendering) maps the eighteen original tests to their replacements.
The [view data checks](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/input.rs) check submission, formatting and generated mobile views.

## Expected behavior

| Check | Action | Expected result |
| --- | --- | --- |
| Mobile view data | Open Input for Android and iOS. | Both views keep the message and phone fields. Neither view contains a desktop focus readout. |
| Format rules | Check signs, zeroes, partial groups and invalid symbols. | Accepted values keep precision. The formatter rejects unsupported symbols. |
| Default | Clear the prefilled example after typing an email address. | The email field keeps the address and announces its email role. |
| Clear on Escape | Submit a message. Edit the draft. Press Escape. Repeat by keyboard and pointer. Return to the gallery. | Only the draft clears. Focus returns to the field. The submission count stays at one. |
| Quantity correction | Type a name. Submit 2001. Remove the final digit and submit again. | The form keeps the name, explains the error and accepts 200 once. |
| Focused value | Switch focus between the draft, phone, password and reset button. | The readout follows unsubmitted public text. A password or button gives the fallback. |
| Alignment, custom appearance and text color | Edit the centered, right-aligned, monospace and colored examples. | Each field stores its own edit. Reset restores the original values. Check appearance separately in the captures. |
| Phone mask | Type digits with an extra letter and digit. Remove and replace the last digit. | Both readouts track the ten accepted digits. |
| Currency | Type 12345.6789. | The raw number is 12345.678. The display groups the thousands. |
| Mask pattern | Enter a code using three letters, three letters or digits, and three letters. | The display separates the groups. The raw code excludes separators. Invalid edits leave it unchanged. |
| Validation | Type 12x.5. | The field retains 12.5. |
| States | Attempt to edit locked fields. Reveal a sample password, then mask it again. | The disabled field rejects focus. The read-only field keeps its value. Only the revealed password appears in accessibility data. |

See [progress](progress.md) and [findings](learnings.md) for verified results and open work.

## Additional field examples

Use the [structured examples][structured] and the desktop filter `input::desktop::structured::`.

| Check | Action | Expected result |
| --- | --- | --- |
| Content type | Edit each of the twelve fields. Inspect the accessibility tree before and after each private edit. | Each field keeps its own draft. Passwords and the card security code show one mask character per typed character. |
| Prefix and suffix | Enter letters, digits and punctuation in the filtered search field. | The search field retains the letters and digits. The first field keeps its separate query. |
| Composed states | Clear the enabled example. Try the disabled field and its clear action. | Focus returns to the enabled field. The disabled field keeps its value. |
| Context menu | Press Shift+F10. Choose the custom action, copy the draft, then paste after a new letter. | The command applies to the current field. The clipboard contains its text. Escape closes the menu. |
| Atomic inline tokens | Save the draft, remove the last image with Backspace and restore the saved draft. | The person reference survives. Restore recovers the same image reference. Read-only and disabled modes reject edits. |
| List | Type `gpu`. Dismiss the matches. Continue typing, then select a result. | Escape keeps the draft. Selection applies to this field and returns focus. |
| Completion | Type a dollar sign. Press Enter with a choice visible. | The variable replaces the query. The message submission count stays at zero. |
| Rendered readout | Type `x` without submitting. | A separate text label exposes `x` in the painted accessibility tree. |
| Token keyboard input | Press Shift+Left. Copy, delete and undo. | The clipboard contains the full image label. Undo restores the text and the reference identifier. |
| List keyboard input | Press Down twice, then Up and Enter. Submit unmatched text after reset. | The selected row changes. Enter accepts the match. Unmatched text submits without changing the message. |
| Free text | Type plain text in the variable field and press Enter. | The example reports the submitted text without modifying the message. |

## Suggestion popup targets

[Issue 2467](https://github.com/ewe-studios/ewe_platform/issues/2467) tracks the Next match button outside the popup border.
Use `input_integration::suggestion_actions_fit_inside_the_popup_and_accept_outer_edge_clicks` as the desktop test filter.

1. Open the Input detail in Local and in-process Server modes at 640 by 760 and 1320 by 1000 points.
2. Scroll to Search suggestions with the wheel.
3. Type `gpu` and press Down. Verify that the first match is highlighted.
4. Compare all four edges of Previous match and Next match with the popup edges.
5. Check that each action has at least 44 points of height and width.
6. Click six points inside the right edge of Next match. Check that the second match is highlighted.
7. Click six points inside the left edge of Previous match. Check that the first match is highlighted.
8. Check that the field still contains `gpu` after each click.
9. Review the popup border in light and dark captures at both widths.

## Input sizes and field width

Use the [size choice examples][sizes] and the [renderer checks][renderer].
Select `input::desktop::sizing::` for size choice behavior.
Select `input_integration::` for the measured heights and centered column.
Use the [default reference](../../design/explorer-review/reference/light/36-input-visual-only.jpg) to compare the field column.

1. Open Input in Local and in-process Server modes at 640 by 760 and 1320 by 1000 points.
2. Enter a message draft and a separate search query.
3. Select XSmall, Small, Medium and Large in order.
4. Verify that all 23 measured fields grow at each step. Check that Medium restores the initial heights.
5. Verify that both drafts stay intact and that no submission occurs.
6. Reset the example. Check the Medium selection and the initial field heights.
7. Check that the phone field is centered within one point of the panel center.
8. Compare both edges of each example row to the phone field. Check that separate action targets fit within that column.

See [progress](progress.md) for the observed macOS results and the current verification status.
Visual comparison supplies text alignment and color evidence separately.

[acceptance]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/input/desktop.rs
[structured]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/input/spec/structured.rs
[sizes]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/input/spec/sizing.rs
[renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/input_simulated_desktop.rs
