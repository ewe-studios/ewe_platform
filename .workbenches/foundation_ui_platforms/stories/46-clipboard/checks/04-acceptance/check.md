# Clipboard gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/clipboard_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/15-clipboard.jpg)

Check [section geometry and visual limits](visuals.md). Run all eleven cases in Local and signed Server modes.
The [desktop specification](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/clipboard/spec.rs) also checks search without copying.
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

## Desktop effects

Use a new simulated platform for every example. Never use the system clipboard.
Run the Clipboard module from the Explorer desktop headless tests.
Run the preview cases in the same module to check the original project file and Reset behavior.

| Observation | Check |
| --- | --- |
| Address and generated value | Compare the original address with the edited text. Preserve the space in `masked :false`. |
| Repeat before expiry | Count callback requests and completed writes separately. Each count must stay at one. |
| Independent timers | Copy the address one second after the generated value. The first action must return to Copy one second earlier. |
| Expiry | Advance simulated time by 1999 milliseconds. Check the mark, then advance one millisecond and check again. |
| Rejection | Send one copy request to the rejecting fixture. Check for an error and zero writes. |
| Notification timeout | Check the notice at 4999 milliseconds. At 5000 milliseconds it must disappear without another write. |
| Empty and padded values | Compare the actual paste result with the complete input, including spaces. |

[Gallery issue 2838](https://github.com/ewe-studios/ewe_platform/issues/2838) covers the two sections.
[Feedback issue 2839](https://github.com/ewe-studios/ewe_platform/issues/2839) covers the native copy action.

[Empty text issue 2841](https://github.com/ewe-studios/ewe_platform/issues/2841) distinguishes missing clipboard content from a copied empty string.
[Accessibility issue 2842](https://github.com/ewe-studios/ewe_platform/issues/2842) requires each observation to preserve the remaining notification time.
Read one matching announcement immediately, at two seconds and at 4999 milliseconds.
Read no announcement at 5000 milliseconds. These readings must not extend the deadline.
