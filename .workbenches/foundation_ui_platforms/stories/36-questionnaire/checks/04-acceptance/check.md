# Questionnaire gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/54-questionnaire.jpg)
- [View 2](../../../../design/explorer-review/reference/light/54-questionnaire-page2.jpg)

Use the [visual checks](visuals.md) in Local and signed Server modes.
Compare each new capture with the same Kit region. Record gaps separately for each mode.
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
