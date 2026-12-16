# Attachment gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/05-attachment.jpg)
- [View 2](../../../../design/explorer-review/reference/light/05-attachment-page2.jpg)

[Dark appearance · 05-attachment](../../../../design/explorer-review/reference/dark/05-attachment.jpg)

## Desktop verification

Compare [section geometry and paint](visuals.md). Use all 20 cases in fresh Local and in-process Server fixtures.
Check the signed delivery path separately if the runner cannot confirm signing.
Use the desktop headless target with the Attachment filter. Record host, mode, case, observed result and capture.
The driver expects named Attachment parts. A missing part fails its comparison.
Do not substitute the draft workflow for the gallery. Product verification remains open.

The module includes its driver directly. Register only the control module in the desktop headless target.

| Case | Gallery action | Desktop case in each mode |
| --- | --- | --- |
| 1 | Open Attachment | `open_attachment` |
| 2 | Retry photo.png | `retry_photo` |
| 3 | Retry Q3 statement.pdf | `retry_statement` |
| 4 | Inspect its error | `inspect_size_error` |
| 5 | Read Lifecycle | `read_lifecycle` |
| 6 | Choose Open | `choose_open` |
| 7 | Read Sizes | `read_sizes` |
| 8 | Scroll to Custom style | `custom_style` |
| 9 | Read the complete scrolling row | `complete_row` |
| 10 | Hover over the third image | `third_image` |
| 11 | Hover over the fourth image | `fourth_image` |
| 12 | Hover over the spreadsheet | `spreadsheet` |
| 13 | Click Remove on that image | `remove_image` |
| 14 | Compare progress indicators | `compare_progress` |
| 15 | Read the preview metadata | `preview_metadata` |
| 16 | Click the preview outside Open | `click_preview` |
| 17 | Inspect the custom media overlay | `play_overlay` |
| 18 | Compare the visible headings and descriptions | `headings` |
| 19 | Hover over the failed Q3 statement.pdf | `failed_statement` |
| 20 | Read the metadata beneath each filename | `size_metadata` |
