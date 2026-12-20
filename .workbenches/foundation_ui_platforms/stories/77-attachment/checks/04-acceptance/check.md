# Attachment gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/05-attachment.jpg)
- [View 2](../../../../design/explorer-review/reference/light/05-attachment-page2.jpg)

[Dark appearance · 05-attachment](../../../../design/explorer-review/reference/dark/05-attachment.jpg)

## Desktop verification

Compare [section geometry and paint](visuals.md). Run 55 Rust cases per mode. Each example starts with a fresh gallery.
Run the signed session test `signed_attachment_actions_keep_the_gallery_in_order` for the server actions.
Use the desktop headless target with the Attachment filter. Record host, mode, case, observed result and capture.
The driver expects named Attachment parts. A missing part fails its comparison.
Check the mutable draft separately in the Messages category preview.

Case 18 measures the page heading and description and compares the five sections. Only case 21 compares the page description text.

Each removal outline starts on the page title. The taller window keeps the title visible above all cards.
The leave cases check the cross before moving the pointer back to the title.
The table groups outline rows by action. Each row names one card in [the gallery examples](../../features/03-story.md#scenarios).

Sizes displays four fixed cards together. Cases 7 and 20 compare them. Kit has no size selector or size transitions.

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
| 21 | Read the Attachment page description | `page_description` |
| 22–35 | Reveal Remove on the `<card>` | `reveal_remove` |
| 36–49 | Leave the `<card>` | `leave_card` |
| 50–54 | Inspect the `<card>` without removal | `without_removal` |
| 55 | Compare the upload rings | `upload_rings` |

## Mac verification on 20 December 2026

All 55 cases pass locally. All 55 cases pass with the in-process server. No cases are ignored.
The headless window measures 1141 × 900 pixels. The removal outlines use a 1141 × 2000 window.
These checks measure rendered elements and pointer responses. Compare the captures separately for visual differences.

The six integration checks pass. The signed session keeps all eight cards in order after both retries and both preview actions.
The desktop draft rejects a late upload result after removal. Reset restores the retry action.
All 12 workflow checks pass. The base retry test also rejects late completion.

Run the gallery from the project root.

```sh
cargo test --locked --profile uat -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- attachment::desktop:: --test-threads=1
cargo test --locked --profile uat -p component_explorer --features desktop-headless-acceptance --test integration -- signed_attachment removed_draft_attachment
cargo test --locked --profile uat -p foundation_ui --test ui_base a_retry_ignores_old_or_removed_attempts
```
