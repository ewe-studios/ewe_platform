# Dialog gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/23-dialog.jpg)
- [View 2](../../../../design/explorer-review/reference/light/23-dialog-page2.jpg)

[Dark appearance · 23-dialog-open](../../../../design/explorer-review/reference/dark/23-dialog-open.jpg)

[Dark appearance · 23-dialog](../../../../design/explorer-review/reference/dark/23-dialog.jpg)

Use the [section measurements and open states](visuals.md) for each comparison.
Run all 30 scenarios separately in Local and signed Server modes.
Use a fresh page before each scenario. Record the first differing value, geometry or action.
Keep visual checks open until the corresponding capture or observation exists.

## Selection and copy coverage

The original case 14 now has two examples. The other 28 examples keep their names and outcomes.
Use the [Selectable text reference](visuals.md) and run each example on a fresh page.

| Example | Existing desktop case | Evidence to collect |
| --- | --- | --- |
| Select part of a paragraph | `MESSAGE.copy_only_prefix` prepares the selection. | Capture the seven highlighted characters before Copy. Verify the clipboard still reads “before”. |
| Copy the selected paragraph prefix | `MESSAGE.copy_only_prefix` checks the clipboard result. | Compare the exact clipboard text. Capture the unchanged highlight after Copy. |

On the Mac, put “before” on the clipboard before each example.
For the copy example, prepare the selection with the pointer. Check both selection edges before pressing Command+C.
On Linux or Windows, use Control+C for the same action.
The desktop case checks the final clipboard value. It cannot establish the highlight or the earlier clipboard value.
Record both observations separately in each delivery mode.
