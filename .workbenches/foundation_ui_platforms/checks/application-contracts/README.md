# Foundation application contracts

The [mapping](mapping.md) links 275 changed feature records to their locked and candidate text.
It covers 77 Base, 80 Styled and 118 Gallery records. The findings describe revision `1ce8075e8`.
The locked records define the earlier outcomes. The Kit gallery cases use their own inputs and expected results.

The application cases and retained gallery checks appear under Scenarios in their story features.
The review compiles 25 application cases and five retained gallery cases.
The [three Date Picker confirmation cases](../../stories/38-date-picker/features/01-base.md#scenarios) cover the explicit confirmation workflow.
They have a separate commit point from the [Kit Date Picker cases](../../stories/38-date-picker/features/03-story.md#scenarios).

## Reported removals

| Story and layer | Where the earlier outcome is checked |
| --- | --- |
| Form, Styled and Gallery | Preserve Email naming when labels move and retain drafts during reflow in the [Form cases](../../stories/35-form/features/02-styled-component.md#scenarios). |
| Questionnaire, Base and Gallery | Keep earlier answers in the emitted result after correction in the [Questionnaire cases](../../stories/36-questionnaire/features/01-base.md#scenarios). |
| Data Table, Base | Compare the complete column order during scrolling in [retained gallery checks](../../stories/68-data-table/features/01-base.md#scenarios). |
| Diff, Base | Disable both navigation commands in the unchanged file of the [file-local fixture](../../stories/80-diff/features/01-base.md#scenarios). |
| Empty, Base | Clear selection and block Next in the [project chooser fixture](../../stories/92-empty/features/01-base.md#scenarios). |
| Image, Styled | Read the selected image fallback twice in the [collection fixture](../../stories/104-image/features/02-styled-component.md#scenarios). |
| Date Picker, Styled | Disable Confirm for an incomplete or blocked range in [existing confirmation cases](../../stories/38-date-picker/features/01-base.md#scenarios). |
| Accordion, Styled | Keep at most one single-mode answer open in [Base scenarios](../../stories/52-accordion/features/01-base.md). |
| Collapsible, Styled | Preserve the child state across parent closure in [Base scenarios](../../stories/54-collapsible/features/01-base.md). |
| Dock, Styled | Restore the saved arrangement in the [Restore layout case](../../stories/55-dock/features/03-story.md#scenarios). |
| Group Box, Styled | Preserve headings and neighboring values in [retained gallery checks](../../stories/57-group-box/features/02-styled-component.md#scenarios). |
| Reveal Tab Focus, Styled | Check the visible focus indicator in both themes in [retained gallery checks](../../stories/62-reveal-tab-focus/features/02-styled-component.md#scenarios). |
| Attachment, Styled | Ignore late retry success after removal in the [attachment fixture](../../stories/77-attachment/features/02-styled-component.md#scenarios). |
| Bubble, Styled | Check zero actions on focus and one action on activation in the [reaction fixture](../../stories/78-bubble/features/01-base.md#scenarios). The application supplies the count. |
| Diff, Styled | Keep the second change and its file through the layout switch in the [file-local fixture](../../stories/80-diff/features/01-base.md#scenarios). |
| Message, Styled | Keep edited draft text during retry in the [Base contract](../../stories/82-message/features/01-base.md) and [desktop check](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/message/spec.rs). |
| Empty, Styled | Show the complete recovery action at narrow width in [retained gallery checks](../../stories/92-empty/features/02-styled-component.md#scenarios). |
| Alert, Gallery | Keep the close count at one after repeat close in the [banner fixture](../../stories/75-alert/features/01-base.md#scenarios). |
| Image, Gallery | Move from an unavailable second image to the third in the [collection fixture](../../stories/104-image/features/02-styled-component.md#scenarios). |

## Separate fixture conditions

| Story | Application condition | Kit gallery condition |
| --- | --- | --- |
| Button | Save has an outstanding request and reports completion. | The user activates Press me with Loading selected. |
| Radio | The application theme displays a selection dot and a focus indicator. | The Kit theme displays a Check inside the selected circle. |
| Settings | The command selects Updates and moves keyboard focus to Auto Update. | The command highlights Auto Update and leaves keyboard focus in place. |
| Date Picker | The application accepts the complete draft on Confirm. | The second valid date completes the range. |
| Speech | Cancel stops the recognizer and preserves the draft. | Stop commits the partial phrase once. |
| Resizable | The programmatic fixture requests 80 pixels and permits that width. | The Kit example clamps the 80 pixel request to a 100 pixel minimum. |
| Bubble | The application supplies the count and selection after handling one action. | The fixed gallery data keeps the supplied counts. |
| Diff | The file-local fixture navigates changes only in the selected file. | Patch navigation traverses visible rows across files. |
| Empty | The project chooser owns a selection and Next. | The search panel clears its query and returns to its reset state. |
| Image | The image collection has a separate description for each item and a Next action. | The gallery displays one remote illustration. |

The Gherkin compiler checks the scenario structure and expands the examples. Runtime verification requires a driver for each fixture.
