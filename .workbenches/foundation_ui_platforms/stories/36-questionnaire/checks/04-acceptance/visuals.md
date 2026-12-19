# Questionnaire visual checks

Compare Local and signed Server separately. Use English and Medium.
Use the [exact heading and description table](../../features/03-story.md#scenarios) for every section below, in order.
Reject additional or missing headings, controls, badges, icons and supporting lines.
Check each control against its own question. Reject overlap, reordered rows and misplaced errors.

## Coordinate system

Both original light images measure 1141 × 1399 pixels. Measurements below start at the upper left.
Each rectangle gives approximate left, top, width and height in screenshot pixels.
Do not treat these positions as source sizes or carry scroll offsets between images.

[Kit page header](../../../../design/explorer-review/reference/light/54-questionnaire.jpg) shows the sidebar divider at x254.
The bold Questionnaire title starts near (271,60). Its muted description starts near (271,100).
The header ends at y135. The bottom bar starts at y1370. Size: Medium occupies (1020,152,105,24).
Section headings and smaller descriptions share x271. White rounded panels have thin pale gray borders and end at x1125.
The page leaves about 16 pixels on each side of the panels. Main text is near black.
Ordinary buttons use dark text on white with light outlines. Primary actions use white text on near black.

[Kit source](../../research/01-source.md) sets a vertical gap of four spacing units between sections.
It limits the first inner column to 448 logical pixels and the others to 600.
Center each column. Keep questions left aligned and summaries centered. Allow summaries to wrap within their column.
Medium uses large titles, medium labels, small muted descriptions and extra small muted progress.
Use empty circular outlines for single choices. Selection adds a dark circle with a contrasting center.
Multiple choices use rounded squares with a Check when selected. Keep marks left and shortcut badges right on the first line.
Reject full-width inner columns, stretched action buttons, displaced marks and clipped feedback.

## Complete flow

[View 1](../../../../design/explorer-review/reference/light/54-questionnaire.jpg) shows the heading at y196 and panel (271,243,854,432).
Question 1 of 3 starts at (474,264). “What should we prototype next?” starts at y300.
“Choose one direction or write your own.” starts at y340.
Rows start at x474, span 448 and leave 8 between them. Labels start at x513.
Indicators measure about 16 across at x487. Outlined badges measure about 20 across at x889.

| Top | Height | Choice | Badge | Supporting line |
| --- | --- | --- | --- | --- |
| 372 | 68 | Delegation | A | Show how work moves to a specialist. |
| 448 | 68 | Question prompts | B | Show choices while the interface waits. |
| 524 | 46 | Both together | C | None |

Only Delegation starts selected with gray fill and a darker border.
“Type another direction…” occupies (474,578,448,32). Only Next appears at (872,626,50,32).
Reject equal row heights or a blank description row under Both together.

Source only after Next. “Which tools do you use?” shows “Choose any that belong in the prototype.”
Editor, Terminal and disabled Browser precede Another tool. Its placeholder is “Add another tool…” and its initial text is Terminal.
The Terminal checkbox starts clear. “What tone should the interface use?” shows “This optional question can be intentionally skipped.”
Direct precedes Warm. Previous sits left. Skip precedes Next or Submit on the right.
Never show Advanced preferences or Enable advanced options.

## Validation and external errors

[View 1](../../../../design/explorer-review/reference/light/54-questionnaire.jpg) shows the heading at y719 and panel top at y766.
Center Internal validation at y790. Align Question 1 of 2, Choose a public handle and “The validator rejects short handles.” at x398.
Their tops are about 829, 865 and 906. “At least three characters” occupies (398,937,600,32).
Next occupies (948,985,50,32). Reject a premature error. A valid handle opens “How should we summarize it?” with Short then Detailed.

Center External error lifecycle at y1040. Question 1 of 1 starts at (398,1079).
“Which workspace should we connect?” starts at y1114. Personal and Team start at y1167 and y1221.
Both measure 600 × 46 at x398. Both have red rounded outlines, empty radios and no shortcuts.
“This workspace is not available.” appears in red at (398,1296). Submit occupies (932,1327,66,32).
Reject red borders on the handle or a message above Team.
Below the crop, source groups Apply server error, Clear error and primary Fix and submit again with two spacing units between buttons.
Center “External error: This workspace is not available.” below them. After correction show “External error: none”.

## Navigation state

[View 2](../../../../design/explorer-review/reference/light/54-questionnaire-page2.jpg) omits the heading. The panel occupies (271,151,854,248).
Center Reset complete flow at (621,168,154,32). Center the following muted lines at about y223, 260, 295 and 330.
The last line wraps to three lines. Reject truncation or extra initial events.

```text
Current: direction · enabled items: 3 · complete: false
direction: Answered · tools: Answered · tone: Unanswered · advanced: Unanswered
Navigation: previous=false · next=true · skip=false · submit=false · can_confirm=true
Answers: direction=QuestionnaireAnswer { choices: ["delegation"], freeform: None } · tools=QuestionnaireAnswer { choices: [], freeform: Some("Terminal") } · tone=QuestionnaireAnswer { choices: [], freeform: None }
```

Source appends up to four recent events beneath the answers. Reject advanced in the answer list.

## Shortcuts and keyboard

[View 2](../../../../design/explorer-review/reference/light/54-questionnaire-page2.jpg) shows the heading at y442 and panel (271,490,854,623).
Center these small muted instructions between y514 and y651. Source separates them by one spacing unit.

```text
Up/Down: move through choices and the freeform input; text editing keeps native arrow behavior.
Left/Right: switch items outside text input and radio focus; Right requires an answer.
Enter: confirm a filled answer. Command/Ctrl+Enter: confirm the current item.
A–Z or 1–9: activate enabled choices. While input is focused, typed characters edit the draft and are not intercepted.
```

Source gives both columns equal flex and four spacing units between them. The capture shows unequal visible widths.
Letters begins at (398,680). Numbers begins at (861,710). Leave about 16 between the columns.
Show Question 1 of 2 and Question 1 of 1 respectively. Use the exact titles and badge pairs in [the shortcut scenario](../../features/03-story.md#scenarios).
Only Letters shows “Use Up/Down to include the freeform input in the answer focus order.”
Its three empty radio rows measure 447 × 46 at y819, 873 and 927.
Numbers starts its rows at y829, 883 and 937. The image clips the Numbers title and Submit at the panel edge.
Do not infer the hidden width. Reject stacked columns, exchanged badges or a second text input.
The Letters field occupies (398,981,447,32). Align Skip and Next at y1029. Align Skip and Submit at y999 in Numbers.
Center the following summary at y1082. Source allows four recent keyboard events below it.

```text
Letters focus: item group or none · answer=QuestionnaireAnswer { choices: [], freeform: None } · draft=""
```

Letters continues to “Confirm the keyboard result” with Keep it and Change it.

## Controlled current, conditional items, and custom actions

[View 2](../../../../design/explorer-review/reference/light/54-questionnaire-page2.jpg) shows the heading at y1157 and panel top at y1204.
Outlined Jump to runtime question occupies (463,1221,188,32). The muted status starts at x659 on the same row.
It reads “Environment disabled: choose Cloud on Runtime”. Question 1 of 2 starts at (398,1273).
“Where will this workflow run?” and “Selecting Cloud enables the Environment question.” start at y1309 and y1350.

Source below the crop selects Local before Cloud. Only Continue appears initially.
Cloud changes the status to “Environment enabled: Runtime is Cloud” and raises the total to three.
“How should updates be delivered?” offers Guided then Automatic.
“Which cloud environment?” offers Staging then Production only on the Cloud path.
Align outlined Back left and optional Not now right before primary Continue or Finish. Reject both primary actions together.

## Card and Dialog composition

[Last available image](../../../../design/explorer-review/reference/light/54-questionnaire-page2.jpg) ends before this section.
[Source](../../research/01-source.md) places the outlined Workspace access group above outlined Open Questionnaire Dialog.
Use the common centered column, ordinary radio rows and action spacing. Start with Question 1 of 2.
“Who can use this workspace?” offers Team members then Everyone. “Send setup updates?” offers Yes then No.
Reject Skip on the first item or a modal on initial load.

The dialog has zero outer padding. Its header has four spacing units of padding.
Show Workspace setup above “Questionnaire validates the answer; the Dialog host owns close and cancel.”
Use Small even when the toolbar changes. Apply four spacing units of horizontal and bottom padding to the questionnaire.
“Which workspace should we open?” offers Personal then Team. “How should we verify the setup?” offers Targeted checks then Full verification.
Place outlined Cancel before the navigation group in the footer. Never show Skip.
Cancel closes without submission. Valid submission closes the dialog. Reject changes to the card answers.

## Custom choice composition

[Last available image](../../../../design/explorer-review/reference/light/54-questionnaire-page2.jpg) ends before this section.
[Source](../../research/01-source.md) places “Choose a presentation” above two ordinary width choice rows without progress.
Compact uses a round indicator four spacing units across. It changes from muted to primary when selected.
Use two spacing units for content spacing. Put “A custom indicator and composed description.” one unit below the medium weight label.
Place an outlined A key at the trailing edge. Comfortable has no description.
Its default indicator and B badge use 65 percent opacity. Only Submit follows the choices.
Reject a standard hollow Compact radio, duplicate descriptions, Skip or additional badges.

## Open observations

No capture shows the later questions, recovery buttons, navigation heading, controlled answers, card, dialog or custom choices.
Neither image shows dark colors, alternate sizes, hover, focus transitions or submitted states.
Check those states against source. Leave their pixel comparisons open.
The desktop observation cannot prove font metrics, exact fills, border color, mark shape, opacity, clipping or focus order from text and rectangles.
It cannot send native Right or Enter through the current window steps, scroll to hidden rows or count private dialog and workspace submissions.
Check these separately. A changed selection alone cannot prove submission.

## Review at the reference width

Repeat these steps in Local and signed Server. Use the original light theme and Medium at the original scale.
Compare the content area at the same width. Align the left panel borders before measuring different window frames.
The coordinates below are measured screenshot pixels. Include both endpoints when counting border pixels.

1. Open [View 1](../../../../design/explorer-review/reference/light/54-questionnaire.jpg). Check the panel edges at x271 and x1124.
2. Check Complete flow from y243 through y674. Validation starts at y766.
3. Compare the 448 wide direction field with the 600 wide handle and workspace rows.
4. Check the right edges of the Next buttons at x921 and x997. Submit also ends at x997.
5. Scroll to match [View 2](../../../../design/explorer-review/reference/light/54-questionnaire-page2.jpg). Align Shortcuts at y490 and Controlled at y1204.
6. Check Letters from x398 through x844. The empty gap spans x845 through x860.
7. Check Numbers from x861 through x1123. The inside edge of the border stops the visible content at 263 pixels.
8. Check the three right badges near x1095 through x1114. Keep each numeral fully readable.
9. Check Skip at (1004,999,50,32). Submit starts at (1062,999). Only 62 pixels remain before the border.
10. Compare the cropped end of “Choose an answer with a number” and the missing right corners of Submit.
11. Reject overlap with the scrollbar, clipping of the numerals, or an earlier cutoff of the question or button.
12. Record any difference in clipping. The capture cannot establish the full width of the Numbers controls.

The executable check compares native rectangles with the reference offsets. Native bounds can extend outside the painted area.
Inspect the actual panel edge manually. The test cannot establish which pixels the window discards.

## Resize and preserve answers

Source values below use logical pixels at the default scale.
[Toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L580-L614) defines the menu order.
[Input sizing](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/sizing.rs#L281-L289) defines field heights.
[Choice metrics](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/questionnaire/components.rs#L88-L178) use the [spacing defaults](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/theme_tokens.rs).

| Size | Field height | Badge side | Choice gap | Indicator side |
| --- | ---: | ---: | ---: | ---: |
| XSmall | 20 | 16 | 4 | 12 |
| Small | 24 | 18 | 6 | 14 |
| Medium | 32 | 20 | 8 | 16 |
| Large | 44 | 24 | 10 | 18 |

1. Press Next under Delegation. Select Editor. Record the answer summary and the Terminal draft.
2. Open Size. Check that only Medium has a mark. Compare the menu order with the table.
3. Choose each row in table order. Return to Medium after Large.
4. At each step, reopen Size. Verify a single mark beside the current size. Dismiss the menu.
5. Compare the check square and shortcut against the table. Reject a resized label with an unchanged indicator.
6. Check Editor alone has a Check. Browser stays disabled. Terminal remains in the field. Compare the unchanged summary.
7. Open Questionnaire Dialog at each size. Compare the first question with its Small appearance.
8. Verify the dialog keeps Small spacing and indicators. Cancel before changing Size again.
9. At Medium, compare the returned layout with the original. Reject accumulated displacement or changed progress.

The menu check mark and painted indicator require direct inspection. Neither capture shows an open menu or dialog.
