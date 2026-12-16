# Sidebar gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/66-sidebar.jpg)

Use the [section measurements](visuals.md) for the light comparison.
Run each [desktop example](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/sidebar/spec.rs) locally and through the in-process server.
Record failures separately from the manual comparisons. The light image does not prove changed states.

## Scenario coverage

The numbers follow the order in [the gallery feature](gallery.feature). Each group runs in both delivery modes.

| Cases | Desktop groups | Result |
| --- | --- | --- |
| 1 | opening, options, project | Default route, ordered navigation, option state and no creation prompt |
| 2, 15 | company | Menu order and unchanged company and project |
| 3, 4, 6 | branches, context, routes, disabled | Child order, context labels and disabled actions |
| 5, 16 | breadcrumb, disclosure, branches | Heading, shared switch and repeated parent activation |
| 7 | workspace, columns | Three complete cards and figure spacing at the reference size |
| 8 | activity | Titles and times in order |
| 9, 11, 12 | compact, wide, narrow | Rail widths, side, focusable destination and preserved selection |
| 10 | retained | Width recovery, hidden focus rejection and restored path |
| 13 | dynamic | Generated labels and unchanged route |
| 14 | opening | Exact title and description |
| 17, 18 | breadcrumb | Parent clears Tutorial before Home restores Playground |

The driver uses the Kit name `sidebar-options` for the missing menu trigger.
The checks require that the selected mode and independent options expose their selection.
Review [manual checks](visuals.md#manual-evidence-still-required) for all details outside the driver.
