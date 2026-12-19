# NativeMenu gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/47-nativemenu.jpg)

Use the [measured visual guide](visuals.md) for each section.
Run the desktop cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/native_menu/desktop.rs`) in Local and signed Server modes.
The twelve desktop cases cover the following examples. Each row lists the observations in test order.
The driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_native_menu.rs`) reads named controls on the simulated desktop.
Record the native checks separately. Product verification remains pending.

Run the [macOS keyboard focus check](visuals.md#verify-keyboard-focus-with-the-macos-system-menu) after the simulated cases.

## Map examples to desktop cases

| Desktop case | Gallery examples |
| --- | --- |
| `open_native_menu` | Open NativeMenu → Primary click in Builder API → Primary click in Menu Items |
| `right_click_builder` | Right-click Right-click here |
| `choose_word_wrap` | Choose Word Wrap → Reopen the builder after clearing Word Wrap |
| `open_more` | Open More |
| `open_edit` | Open its Edit menu → Expand Share → Choose Email |
| `choose_open_menu` | Choose Open Menu → Dismiss Dropdown → Inspect the builder after dismissal |
| `read_descriptions` | Compare the visible headings and descriptions |
| `clear_in_builder` | Clear Word Wrap in the builder → Inspect Dropdown after clearing Word Wrap |
| `enable_in_dropdown` | Enable Word Wrap in Dropdown → Inspect the builder after enabling Word Wrap |
| `inspect_open_recent` | Inspect the first level of Open Recent |
| `open_github_once` | Open Github once |
| `reject_disabled_item` | Reject Disabled item from the keyboard → Reject Disabled item from the pointer |

Record the keyboard result before the pointer click. The current driver checks keyboard rejection immediately.
It reads the full menu and link results only after the click. Inspect the intermediate state manually in both modes.
Fail the keyboard example if the menu closes, the check changes or any action fires before the click.
Verify the pointer example separately. A later unchanged result cannot establish the earlier state.
