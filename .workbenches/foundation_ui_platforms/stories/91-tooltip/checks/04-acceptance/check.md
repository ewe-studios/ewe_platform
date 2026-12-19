# Tooltip gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/82-tooltip.jpg)

[Compare the nine sections](visuals.md). Use the original light capture for the resting state.
Open a fresh Local or in-process Server gallery for each simulated example.
The native fixtures separately check button replacement in Local and signed Server modes.

## Executable examples

The simulated suite uses tests/acceptance/controls/tooltip/headless.rs and gallery.rs.
Its driver is tests/infra/simulated_tooltip.rs. These paths start in the component_explorer example.
The driver expects named parts under tooltip- and the standard panel title and description.
These names describe test targets. The current gallery does not supply the nine groups.

| Gallery case | Test in both simulated modes |
| --- | --- |
| Open Tooltip | `initial_layout` |
| Hover over Search | `search_left` |
| Hover over Info | `info_below` |
| Hover over Hover me | `hover_right` |
| Enter Immediate | `immediate` |
| Hover over Slow for less than one second | `slow_pending` |
| Wait one second | `slow_ready` |
| Move directly to another tooltip trigger | `direct_move` |
| Hover over the checkbox | `checkbox` |
| Hover over the radio option | `radio` |
| Hover over the switch | `switch` |
| Hover over Bold | `bold` |
| Hover over the icon | `favorite` |
| Hover over Copy | `copy_hint` |
| Click Remove me | `remove` |
| Choose Restore button | `restore` |
| Compare the visible headings and descriptions | `descriptions` |
| Read the controls before hovering | `initial_values` |
| Read the default delay hint | `default_delay` |
| Read the custom action hint | `custom` |
| Read the removal warning | `warning` |
| Leave Slow early | `cancel_slow` |
| Remove a pending warning | `remove_pending` |
| Copy the greeting | `copy_value` |

## Open evidence

Record the host, mode, actual values, screen captures and action counts.
Check the [visual limits](visuals.md#review-limits) and the signed Server workflow separately.
Verify accessible control names, keyboard traversal, grace expiry, focus styling and platform shortcut glyphs live.
Check that hover sends no action, Copy writes once, and removal and restoration each issue one action.
Reject extra controls or sections, including the old shortcut target and Reset sample.
