# Message gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/45-message.jpg)
- [View 2](../../../../design/explorer-review/reference/light/45-message-page2.jpg)

[Dark appearance · 45-message](../../../../design/explorer-review/reference/dark/45-message.jpg)

Run all 17 [cases](../../features/03-story.md#scenarios) in Local and signed Server modes with a fresh fixture for each case.
Use the [section measurements](visuals.md) for both themes. Record missing image coverage separately.
Compare the accessibility tree before and after activation. Check for clipboard changes, link requests and surface errors.
Reject a draft editor, file retry, reset control, added reply or transfer status in the gallery.

## Map the 17 examples to the ten desktop cases

Each table row in a scenario outline starts a separate example. Run each example from its stated setup.
For Tab, record the initial ring and the only ring after one key. Reject any intervening stop.
For Enter, compare the immediate result and the next rendered view. Reject transient changes as well as persistent changes.

| Original case | Desktop method | Written examples |
| --- | --- | --- |
| 1 | `alignment` | Open Message |
| 2 | `avatar` | Compare the sender slots |
| 3 | `metadata` | Read the support message |
| 4 | `keyboard_actions` | Three single Tab transitions and three separate Enter activations |
| 5 | `failed_footer` | Inspect its footer |
| 6 | `attachments` | Read the two messages and separately press Enter on Open |
| 7 | `multiple_bubbles` | Read the assistant response and separately press Enter on Like this response |
| 8 | `group_custom_and_ghost` | Read Group and Custom style |
| 9 | `headings_and_descriptions` | Compare the visible headings and descriptions |
| 10 | `retry_keeps_the_response_and_report` | Activate its Retry action |

The existing desktop methods combine some examples. The keyboard method compares the initial clipboard without setting a specific value.
Verify the separate setups, the “Private note” value and visible focus rings manually until the driver covers them independently.
