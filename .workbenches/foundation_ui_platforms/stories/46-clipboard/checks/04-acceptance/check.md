# Clipboard gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/clipboard_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/15-clipboard.jpg)

Check [section geometry and visual limits](visuals.md). Run all eleven cases in Local and signed Server modes.
The [desktop specification](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/clipboard/spec.rs) also checks search without copying.
Record the mode, action, clipboard text, notification, icon pair and measured differences for each case.

## Independent desktop cases

Each gallery scenario maps to its lowercase name with underscores for spaces.
Run each case with a fresh desktop in both modes. These rows expand three scenarios.

| Gallery scenario | Desktop case | Expected result |
| --- | --- | --- |
| Compare the visible headings and descriptions | `compare_the_page_description` | Only the Page row supplies the expected description. |
| Compare the visible headings and descriptions | `compare_the_visible_headings_and_descriptions` | Clipboard, Default, Copy value and With Input have exact text. Both section descriptions match. |
| Compare the visible headings and descriptions | `compare_the_section_order` | The header, sections and field follow the reference order without overlap. |
| Choose Copy value | `confirm_the_default_copy_once` | Silence changes to one matching notification. An immediate repeat leaves one visible notification. |
| Open Clipboard | `compare_the_resting_input_paint` | The white field has a thin neutral border and four rounded corners. |
| Open Clipboard | `measure_the_clipboard_layout` | Both frames, icons, label and input match the measured layout. |
| Open Clipboard | `compare_the_copy_actions` | Exactly two copy buttons have the names Copy value and Copy. No reset appears. |
| Open Clipboard | `open_clipboard` | The address, icons and edited field match. Opening and editing produce no copy or notification. |

The additional `filtering_to_the_clipboard_preview_does_not_copy` case checks search alone.
Only `compare_the_page_description` reads the page description text. Order and layout use its bounds.
