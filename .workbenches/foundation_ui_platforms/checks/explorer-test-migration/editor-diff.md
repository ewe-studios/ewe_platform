# Editor Diff test migration

[Story 34](../../stories/34-editor-diff/STORY.md) covers comparison of original and modified source lines.
The [shared acceptance specification](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/editor_diff/spec.rs) observes the labeled sources, line numbers, and synchronized scrolling.
The [desktop renderer test](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/editor_diff_simulated_desktop.rs) measures the column geometry through the original input sequence.

## Check the source comparison

Open [Editor](editor.md) to test changes to the text.
Use [the comparison image](../../design/explorer-review/reference/light/27-editor-diff.jpg) to check both read-only panes.

1. Check both headings and all 64 line numbers.
2. Compare the marks at lines 10, 38, 44 and 51.
3. Select lines 10 and 11 in each pane. Copy the selection without numbers or signs.
4. Try to change each source. Check both complete documents.
5. Open Options. Change the gutter layout and the order of the icons.
6. Scroll each pane down to line 64. The other pane must follow.
7. Scroll each pane sideways. The other pane must keep its horizontal position.
8. Find `schedule` in Original. Find `milestone` in Modified.

Run the two desktop suites and the [signed session checks](editor.md#run-the-checks).
The results apply only to the platforms that run these checks.

## Previous comparison

The old example has a switch for line numbers. The following table records the previous checks.

| Original assertion in `desktop_review_editor_diff_keeps_labeled_columns_aligned` | Acceptance evidence | Desktop renderer evidence |
| --- | --- | --- |
| The headings read `Original` and `Modified` at each width. | Given and Then read both headings from the comparison. | Measure both named headings after each resize. |
| Row tops match with the line numbers hidden and shown. Each column starts under its heading. | The show and hide scenarios check the corresponding source text, aligned rows, and separate labeled columns. | Measure the row tops and compare the left edge of each source column to its heading. |
| Modified starts at least eight pixels after Original and ends inside the rail. | Check that both labeled columns remain separate and that Modified stays inside the viewport. | Keep the eight-pixel gap and exact containment measurements. |
| Enter toggles the gutter control. The status reads `Line numbers shown`, then `Line numbers hidden`. | Test show and hide as separate actions. Check that the first line number appears or disappears with the status. | Keep both Enter actions in the measurement sequence. |
| A negative 96-pixel wheel step moves both rows up together. The Original heading stays fixed. | `scrolling_down_moves_both_sources_under_fixed_headings` checks both relative positions, alignment, fixed headings, and the source text. | Send the original wheel event at the viewport center and compare the measured row and heading positions. |
| A positive 96-pixel wheel step returns the aligned rows to the start. The Original heading stays fixed. | `scrolling_up_returns_both_sources_to_the_start` puts the down step in Given. Then it checks the return, alignment, fixed headings, and source text. | Keep the reverse wheel step after the downward step and verify the exact starting position. |

The desktop fixture registers four scenarios at both 1320 and 640 pixels for each delivery mode.
It opens a fresh panel for each of the eight Local and eight in-process Server cases.
The renderer test reuses the panel across both widths in each mode, as the original check does.
The existing `owned_outcomes` case retains the reset action and the separate check for a later source row.

## Verification on the Mac

The original test passes. All 16 acceptance cases and the renderer test pass with the original and again after retirement.
The controlled run rejects one wrong observation in each of the 17 replacements.
The scoped Rust formatting and Git whitespace checks pass.
The story coverage check for `34-editor-diff` reports zero problems.

## Controlled wrong observations

| Case | Controlled observation | Expected failure |
| --- | --- | --- |
| Show and hide line numbers | Replace the status returned after each toggle. | The status check fails. |
| Scroll down | Report that Original moved down from the start. | The check for upward row movement fails. |
| Scroll up | Report that Original stays above the start. | The check for return to the start fails. |
| Renderer columns | Subtract 800 pixels from the observed left edge of Modified. | The eight-pixel gap check fails. |
