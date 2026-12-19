# Questionnaire gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/54-questionnaire.jpg)
- [View 2](../../../../design/explorer-review/reference/light/54-questionnaire-page2.jpg)

Use the [visual checks](visuals.md) in Local and signed Server modes.
Compare each new capture with the same Kit region. Record gaps separately for each mode.

**Pending local test mapping.** The paths and case names below refer to the local worktree. This documentation update excludes the revised tests.

The controls specification uses the Questionnaire module in `tests/acceptance/controls/questionnaire`.
The current Explorer contact form cannot demonstrate the Kit interactions.

## Desktop coverage limits

The new driver proposes names under `questionnaire-` for the seven sections and their controls.
The current panel exposes `questionnaire-profile-` instead. The coordinator registers and runs the module.
Use the native accessibility tree to check exact roles, enabled states, names, selection and rectangles.
Check images named Check for selected tools. Inspect the actual check shape and radio circles separately.
Use the original scale and enough width for the full columns. Allow two logical pixels for rounding.

Run Right and Enter manually in each mode. The two Next cases exercise validation and confirmation by button only.
Check that clicking the Letters or Numbers title gives the group focus before shortcut input.
Check that B advances to review and Previous restores Second choice.
Check the workspace submission and dialog cancellation events with a recorder.
Review [all open observations](visuals.md#open-observations) before acceptance.

## Independent review 54

Run [the width and clipping comparison](visuals.md#review-at-the-reference-width) and [the size sequence](visuals.md#resize-and-preserve-answers) in both modes.
Record the scale, panel width and visible Numbers width. Save a crop at the right border.
Check the dialog at Small, then choose Personal. Expect “How should we verify the setup?” and Question 2 of 2.
Check Targeted checks above Full verification. Choose Full verification. Expect closure with the card unchanged.
Scroll to Custom choice composition. Compare the Compact and Comfortable indicators with [the source details](visuals.md#custom-choice-composition).
Press A, then B with the group focused. Verify that the solid Compact mark returns to muted.
Check that Comfortable alone has the selected center. Compare its reduced indicator and key opacity with Compact.
Leave the visual comparison open until matching Kit images exist for both examples.

## Rust correspondence for single actions

Use `tests/acceptance/controls/questionnaire/spec.rs` in Local and signed Server modes.

| Gallery examples | Rust scenario |
| --- | --- |
| Choose Question prompts and return to the saved direction | `choose_question_prompts` |
| Press B and return to the saved letter choice | `press_b` |
| Choose Cloud and skip Delivery on the Cloud path | `choose_cloud` |
| Press the single button “Fix and submit again” | `fix_and_submit_again` |
| All five size transitions in table order | `resize_keeps_tools_and_draft` |

The Rust size case selects Editor once. It saves the answer summary before the first change.
Each call to `resize_tools` checks one menu choice. The same fixture keeps the answers across all five calls.
For an isolated row, replay its history after selecting Editor. Keep the original summary for comparison.
The final Medium row follows Large. It checks recovery after all earlier sizes.
