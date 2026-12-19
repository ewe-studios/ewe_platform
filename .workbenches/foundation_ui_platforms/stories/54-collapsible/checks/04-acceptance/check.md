# Collapsible gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/16-collapsible.jpg)

[Visual comparisons](visuals.md) cover the five photographed sections and two source-only sections.
Run all 28 scenarios on a fresh local desktop and a fresh in-process server desktop.
The executable cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/collapsible/spec.rs`) follow the [gallery cases](../../features/03-story.md#scenarios) in order.
After registration, run the desktop_headless test target with the collapsible filter. Expect 56 passing cases.
The first three cases separate the opening state, page description and frame measurements.

| Scenario | Method |
| --- | --- |
| Hover each nested row in both themes | `hover_nested_rows` |
| Open Collapsible | `open_collapsible` |
| Read the page description in both themes | `page_description` |
| Compare the initial frame geometry | `initial_frame_geometry` |
| Compare the visible headings and descriptions | `headings_and_descriptions` |

Only `page_description` compares the page caption. The other cases continue when that caption differs.
Record failures by mode and scenario. Check the manual items separately before reporting visual agreement.

The desktop driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_collapsible.rs`) uses proposed names with the collapsible- prefix.
It reads icon names through image source keys and action labels through the accessibility tree.
The source defines the expected icons and tooltips. The driver assumes matching keys and accessible names.
Confirm this mapping when the product exposes the seven sections. A missing observation fails the case.
