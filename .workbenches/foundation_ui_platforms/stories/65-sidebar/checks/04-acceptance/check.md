# Sidebar gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/66-sidebar.jpg)

Use the [section measurements](visuals.md) for the light comparison.
Run each [desktop example](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/sidebar/spec.rs) locally and through the in-process server.
Record failures separately from the manual comparisons. The light image does not prove changed states.

## Scenario coverage

The first 18 examples keep their original positions in [the gallery feature](../../features/03-story.md#scenarios).
Each additional example isolates one action from the original case. Run every group in both delivery modes.

| Original case | Current examples | Desktop groups | Result |
| --- | --- | --- | --- |
| 1 | 1, 20–22 | opening, options, project, project_position, project_tooltip | Default route, navigation, options, Plus placement, hover, dismissal and activation |
| 2, 15 | 2, 15 | company | Menu order and unchanged company and project |
| 3 | 3, 23 | branches, context | Playground children, switch and History context menu |
| 4 | 4, 24–25 | branches, routes, disabled | Models children and rejection of Quantum and Travel |
| 5 | 5, 26 | breadcrumb, branches | Tutorial selection and shared switch |
| 6 | 6 | branches | Settings child order |
| 7 | 7 | workspace, columns | Complete cards and figure spacing |
| 8 | 8 | activity | Titles and times in order |
| 9 | 9, 27–28 | compact, wide, narrow | Collapse, icon selection and reopening |
| 10 | 10, 29, 36 | retained | Width recovery, hidden focus rejection and restored path |
| 11 | 11 | wide, narrow | Fixed width and hidden toggle |
| 12 | 12, 30–31 | wide, narrow | Right placement, collapse and restored Tutorial |
| 13 | 13, 32–35 | dynamic | Generated labels, separate child actions and removal |
| 14 | 14 | opening | Exact title and description |
| 16 | 16, 19 | disclosure | First activation opens Documentation. The second keeps the same branch open. |
| 17, 18 | 17, 18 | breadcrumb | Parent clears Tutorial before Home restores Playground |

Check case 13 manually with the disclosure arrow. The dynamic desktop group checks initial expansion in case 35.

For case 16, record the four children, arrow direction, selection, path and heading immediately after the first activation.
Use that state for case 19. Record the same observations after the second activation.
The desktop disclosure sequence checks Introduction after the first activation and child order after the second.
Check the remaining observations manually at each step. A correct final state cannot excuse a failed first activation.

The driver uses the Kit name `sidebar-options` for the missing menu trigger.
The checks require that the selected mode and independent options expose their selection.
Review [manual checks](visuals.md#manual-evidence-still-required) for all details outside the driver.

Follow the [Projects action steps](visuals.md#check-the-projects-action) to check the painted Plus and tooltip.
