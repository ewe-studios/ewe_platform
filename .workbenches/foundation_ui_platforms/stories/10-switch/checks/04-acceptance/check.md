# Switch gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [Light appearance · 73-switch](../../../../design/explorer-review/reference/light/73-switch.jpg)

[Dark appearance · 73-switch](../../../../design/explorer-review/reference/dark/73-switch.jpg)

Use the [section measurements](visuals.md) for both themes.

**Pending local test mapping.** The paths and case names below refer to the local worktree. This documentation update excludes the revised tests.

Compare the sixteen cases with the desktop specification (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/switch/spec.rs`).
Record the delivery mode, theme, size, action and observed result.
Keep the comparison open until the interactive and visual checks pass.

See [progress](../../progress.md) and [differences from Explorer](../../learnings.md).

## Gallery examples and desktop cases

Use a fresh fixture for each row in both delivery modes.
The original size example now has four rows. The original keyboard rejection example now has two rows.
The other ten examples keep their original scope.

| Gallery example | Desktop case | Observation |
| --- | --- | --- |
| Open Switch | `read_all_switches`, `compare_sections`, `compare_track_positions` | Compare all nine values and four sections. Inspect icons manually. |
| Turn Product updates off | `click_product_updates` | Only Product updates changes. |
| Press Space on Security alerts | `space_enables_security` | Keep focus and accept one change. |
| Activate Automatically transcribe downloaded episodes | `click_transcribe` | Check both tracks. Test the wrapped text separately. |
| Try to toggle Airplane mode | `click_locked_airplane` | Verify the label hit area manually. |
| Turn Destructive on | `click_destructive` | Compare red, green and faded green. |
| Choose Small from Medium | `choose_small` | Reduce the track to 28 by 16 pixels. |
| Choose XSmall from Small | `choose_extra_small` | Change the caption and selection while preserving dimensions. |
| Choose Large from XSmall | `choose_large` | Increase the track to 44 by 24 pixels. |
| Choose Medium from Large | `choose_medium` | Restore the 36 by 20 pixel track. |
| Compare the visible headings and descriptions | `compare_sections` | Check order and exact text. |
| Reject focus on Airplane mode | `keyboard_on_locked_airplane` | Record the focus result before Enter. |
| Reject Enter on Airplane mode | `keyboard_on_locked_airplane` | Record the activation result and final state separately. |
| Read both long labels | `read_all_switches`, `compare_track_positions` | Check visible wrapping manually. |
| Try the second long label | `click_locked_download` | Verify the second line manually. |
| Separate the two green switches | `click_success` | Only Success becomes neutral. |

The desktop keyboard case combines two observations. Record each outcome separately.
Check the focus ring before and after Enter. A rejected focus request alone cannot prove activation rejection.
For each size, record the closed caption and dimensions before inspecting the menu again.
Reopen the menu for a separate visual inspection. Only the new size has a visible check mark.
See the [manual checks](visuals.md#manual-checks-after-the-desktop-assertions) for both themes.
