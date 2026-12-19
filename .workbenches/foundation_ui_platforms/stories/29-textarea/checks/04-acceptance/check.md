# Textarea gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/77-textarea.jpg)
- [View 2](../../../../design/explorer-review/reference/light/77-textarea-page2.jpg)

## Desktop checks

Use the [measured anchors](visuals.md) and run every example separately in Local and in-process Server modes.
The desktop cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/textarea/desktop.rs`) use a tall viewport for pointer access.
Compare the original 1141 × 1399 views separately. Record the host, mode, observed values and differences.
The driver proposes named targets with the `textarea-` prefix. Only notes and chat currently match the intended fields.

| Scenario numbers in file order | Desktop cases |
| --- | --- |
| 1–5 | open, insert, replace, narrow, grow |
| 6–9 | spell, grow_no_wrap, shift_enter, enter |
| 10 and 13 | Manual image paste and removal. The paste_text case checks plain text fallback only. |
| 11, 12, 14 | undo, descriptions, prompts |
| 15–20 | save, remove, restore, send, readonly, disabled |

The toolbar case also checks insertion order, copy and icon names.

## Open manual checks

- Check every heading and control for extra copies. Compare exact fonts, colors, rounding, clipping and scroll positions.
- Verify the horizontal scroll offset changes and the last character becomes visible. Confirm that wrapping preserves the caret.
- Check the red underline, suggestion menu placement and absence of underlines on known words.
- Paste two images together. Check order, unique names, format and byte counts against the clipboard entries.
- Hover each attachment. Compare its detail with the pill. Check FileText and Close placement. Remove the first and verify the second.
- Paste again. Expect pasted-image-2.png. Reject reused names, changed text and extra pills.
- Check each inline chip icon, tooltip, partial selection and token click status. Compare the disabled appearance and keyboard behavior.
- Check size changes across the first seven fields. Verify that the token group keeps its independent size.
- Compare both scroll positions and focus appearance manually. The supplied captures cover only the initial light appearance.

The simulated server runs in the test process. A signed remote session requires separate verification.

## Clear and retype

Run `notes_prompt`, `grow_prompt` and `grow_no_wrap_prompt` in Local and in-process Server modes.
Inspect the painted text separately. The driver reads named text and bounds but cannot confirm glyph color or overlapping paint.

1. Open Textarea at Medium. Check Textarea, Auto Grow and Auto Grow with No Wrap separately.
2. Check that each populated field hides its prompt. Focus the field, select all and press Backspace.
3. Expect one gray `Enter text here...` at the first text inset. Check three periods and no trailing space.
4. Confirm that no old letters remain. Type `x` without changing focus.
5. Expect only a dark `x` at the same inset. Reject any remaining prompt or overlap.
6. Press Backspace again. Expect the same gray prompt and an empty value.
7. Clear No Wrap and Spell Check separately. Neither field uses this prompt.
