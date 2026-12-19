# Checkbox gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/14-checkbox.jpg)

[Dark appearance · 14-checkbox](../../../../design/explorer-review/reference/dark/14-checkbox.jpg)

Use the [section measurements](visuals.md) for both images. Start a fresh desktop for each example.

**Pending local test mapping.** The paths and case names below refer to the local worktree. This documentation update excludes the revised tests.

Run the executable examples (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/checkbox/desktop.rs`) in Local and in-process Server modes.
Compare the six heading pairs, twelve values, eight file transitions and four indicator sizes.
Try Tab, Space, pointer actions, disabled Enter, supporting text and the separate link.
Fail on a wrong sibling value, duplicate link request, wrong destination or missing observation.
Record the mode and failing case. Review the remaining visual details separately.

The driver expects `checkbox-size` for the menu trigger.
It reads `-title` and `-description` on the checkbox-default, checkbox-unlabelled, checkbox-indeterminate, checkbox-disabled and checkbox-labels prefixes.
These named observations remain pending in the current product.


## Scenario mapping

Each row uses a fresh fixture in each delivery mode. Compare the marks and text against the [visual guide](visuals.md).

| Gallery scenario | Desktop cases |
| --- | --- |
| Open Checkbox | `exact_initial_selection` |
| Select Product updates | `click_product_updates` |
| Clear Remember this device | `click_remember_device` |
| Press Space on the unlabeled box | `space_selects_unlabelled` |
| Select All files | `select_all_project_files` |
| Clear Cargo.toml | `clear_cargo` |
| Clear All files | `clear_all_project_files` |
| Activate the disabled Checked box | `click_disabled_checked`, `enter_on_disabled_checked` |
| Activate the disabled Unchecked box | `click_disabled_clear`, `enter_on_disabled_clear` |
| Click Automatic updates | `click_automatic_updates` |
| Click its last line | `click_last_line` |
| Follow the terms of service link | `clicking_the_link_leaves_terms_unaccepted` |
| Compare the visible headings and descriptions | `section_order_and_copy` |
| Clear Product updates | `space_on_product_updates` |
| Select Remember this device again | `space_on_remember_device` |
| Clear README.md | `clear_readme` |
| Select Cargo.toml | `select_cargo` |
| Select main.rs | `select_main` |
| Select README.md | `select_readme` |
| Select All files using Space | `space_selects_all` |
| Tab past the disabled examples | `tab_from_main_to_automatic` |
| Click Accept the terms away from its link | `click_accept_terms` |
| Click Download updates when the application is idle. | `click_supporting_text` |
| Set Size to `<size>` | `xsmall_indicators`, `small_indicators`, `medium_indicators`, `large_indicators` |
| Compare the five sections at Medium | `rows_indent_and_wrapping`, `initial_indicator_paint`, `exact_initial_selection` |
| Choose a size from one menu | `choose_extra_small`, `choose_small`, `choose_medium`, `choose_large` |

## Separate Explorer workflow

The Explorer integration test (`backends/foundation_ui/examples/component_explorer/tests/integration/panels/checkbox_simulated_desktop.rs`) runs `explorer_workflow::reset_restores_files_medium_and_zero_changes` in both modes.
It selects the bare box and Cargo.toml, chooses XSmall and checks two accepted changes.
Reset restores Medium, clears the bare box, selects only README.md and returns the count to zero.
Kit supplies neither Reset nor a counter. The Kit checks compare the resulting selection directly.
A final selection alone cannot prove how many change events occurred.
