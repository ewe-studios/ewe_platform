# Menu gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/43-menu.jpg)

Run each scenario in Local and signed Server delivery. Use the simulated desktop.
Compare the closed page at 1141 by 1399 pixels. The three regions span 640 pixels.
They have dashed borders, at least 80 pixels of height and gaps of 16 pixels.
Read the first hint under its title. Confirm the first About omits the external link icon.
Compare each lower About with the first. Follow Settings through Deepest and verify the leaf action.
Compare the custom subtitle below its label with the inline checked caption.
Check link destinations through captured requests. Compare both check marks after each change.
Align both scroll menus to the right of their triggers. Check the 100-pixel minimum width.
Inspect separators before each group of five long rows. The short list has none.

The executable cases live in Menu tests (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/menu/spec.rs`).
Record both results separately. Browser and mobile checks remain pending.

Use the [measured layout](visuals.md) for section positions and outstanding visual checks.

## Context menu case mapping

The 29 written examples map to 25 existing executable cases in each delivery mode.
The following cases still share executable setup and checks. Record each intermediate result separately.

| Written examples in action order | Existing executable case |
| --- | --- |
| Right-click the first region → Open Settings | `right_click_the_first_region` |
| Open More → Open Even More → Open Deepest → Choose Leaf 2 | `navigate_through_even_more_to_deepest` |

The other 23 examples retain their matching case names.
