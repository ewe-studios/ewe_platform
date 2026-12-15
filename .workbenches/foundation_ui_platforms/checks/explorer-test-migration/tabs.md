# Tabs test migration

[Story 69](../../stories/69-tabs/STORY.md) defines tab selection, disabled choices and the order of added tabs.
The [shared acceptance suite](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tabs/) uses a fresh Explorer fixture for each case.
The [desktop renderer suite](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/tabs_simulated_desktop.rs) checks bounds and the raw accessibility tree.

| Original `tabs_review.rs` test | Acceptance evidence | Desktop renderer evidence |
| --- | --- | --- |
| [`tabs_rows_support_pointer_keyboard_and_disabled_choices`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L67) | Read all eight titles and default selections. Right moves focus. Enter selects the focused tab and clears the first selection. Click restores the first selection. The disabled Profile rejects click, focus and invocation in Standard, Pill and Outline. | Check `TabList` and the selected `Tab` role and label in all eight rows after Enter. Restore the first selection before testing the next row. |
| [`tabs_more_keeps_one_selection_and_restores_focus`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L114) | Select and focus License. Narrow the window and focus More. Open More and read the selected License and its selected menu item. Choose Mail and return focus to More. Widen the window, check all eight selection flags and focus Mail. Reset to Account. | Check the selected Mail role and label after widening. |
| [`tabs_editing_preserves_identity_and_handles_the_last_tab`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L157) | Add and select Tab 3 after the original tabs. Click the inline Close icon and select Tab 1. Reject focus on its Close icon. Open the menu on Tab 0, close it and select Tab 2. Remove to Tab 2 and then Tab 1. Reject Remove and context Close when Tab 1 is the last tab. After both rejections, Add still selects Tab 4. Reset to Tab 0 and remove Tab 4. | |
| [`tabs_size_and_width_change_layout_without_losing_selection`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L190) | Read the full Documents & Files label in Pill and Outline. Change all four sizes and all four width caps. Clear the cap and retain the full Pill label. Keep Profile selected and visible when the window narrows. | Compare the three original height inequalities. Check eight bounds at each cap, the Pill width formula and the unchanged Map icon width. Restore the unlimited width. Check equal fill widths, order and combined width at both window sizes. |
| [`tabs_drag_reorders_only_siblings_and_keeps_the_selected_document`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L329) | Drag to the same tab and to another row. Keep the original order and selection. Move Tab 0 to the middle and end. Move it back in two steps. Run each case in both reading directions. | Check the drop point is inside the viewport. Compare all three tab centers after each drag in both directions. Check for a surface error. |
| [`tabs_context_commands_use_the_invoked_tab`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L371) | Alt+Left and Alt+Right move the focused tab in opposite directions and preserve selection. Open the pointer menu on Tab 1. Move Left is absent. Close Right removes Tab 2. Open the keyboard menu on Tab 1. Close Right rejects invocation. Close Others removes Tab 0 and selects Tab 1. | Read dynamic tab order from drawn positions in the desktop driver. Reject tied centers before comparing order. |
| [`tabs_strip_icons_do_not_create_independent_actions`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L398) | Click, focus and invoke each of the five strip icons. Keep Account selected and Folder Tab 8 absent. The Folder Mail Close icon selects Mail on click and rejects direct invocation. Right moves focus past disabled Profile and leaves Mail selected. Space selects Documents. | |
| [`tabs_static_examples_share_an_index_but_dynamic_choices_stay_independent`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L430) | Select Dynamic Tab 2 and then Documents. Check the five related static choices, both unselected fill choices and Dynamic Tab 2. Select Profile in Filling Space. Underline and Standard select Profile. Standard Profile stays disabled, and Dynamic Tab 2 stays selected. | |
| [`tabs_more_menu_lists_every_choice_for_six_strips_only`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L464) | More starts absent. Enable More and cap the widths. Check all eight menu choices per row and all seven Segmented choices. Three disabled Profile entries reject invocation. Pill and Outline retain the full Documents & Files menu label. License selects and closes the menu in each row. Dynamic Tabs and Filling Space have no More. | |
| [`tabs_dynamic_add_scrolls_the_segmented_strip_to_the_new_tab`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs#L531) | Add each tab from 3 through 9 at the narrow width. The new tab is selected and its center is inside the strip. | Compare each new tab's top edge with Tab 0. Check that Tab 0 moves left. |

## Verification

Run the desktop headless target on the Mac with its configured Cargo storage.
```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance 'tabs::' 'tabs_integration::'
```

Discovery lists 121 acceptance cases per delivery mode and five renderer tests.
Each renderer test exercises both Local and in-process Server delivery.
Check discovery after retiring the old module.

For a controlled wrong result, change each captured reading before Then.
Invert selection, visibility, focus, reachability and action results.
Substitute an incorrect label and report tied centers for tab order.
For each case, change a value that its Then checks. Confirm that Given passes and Then fails.
For the five renderer tests, change the Underline and Mail labels, the width cap check, drag order and tab line alignment.
The Underline fault runs after the Standard row restores its first selection.
Restore the clean sources and rerun the tests.

Formatting and source comparison pass in the assigned worktree.
The shared cases compile before and after fault injection on temporary copies.
The fault helper returns 121 acceptance names and five renderer names.
Each shared case has one trigger and at least one retained observation.
On [Dark Tower](linux.md), all 247 replacement cases pass across the initial and revised runs.
All 247 cases reject the controlled wrong results at the expected assertions.
The Mac baseline passes 256 of 257 cases in 2,286.77 seconds.
Ten of those passes come from the original module.
The failed renderer case leaves the shared selection on the second tab before opening the next row.
The revised Mac run passes all 59 selected cases in 383.87 seconds.
The final renderer case also passes on the Mac in 36.56 seconds.
The Mac results cover all 247 replacement cases across the baseline and revised runs.
Live signed Server and live desktop, browser, Apple mobile and Android coverage remain pending.
