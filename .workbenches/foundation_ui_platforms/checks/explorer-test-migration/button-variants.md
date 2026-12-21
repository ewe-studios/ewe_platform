# Button variant and group test migration

[Issue 2510][issue] tracks this migration.
The [Button][button] and [Button Group][group] gallery features describe the shared examples.
The new [shared specification][spec] checks behavior, and the [renderer tests][renderer] measure the view.
The [desktop driver][driver] uses the same named controls and native inputs as the original tests.
The [Save specification][save] retains its existing coverage.

## Info focus and artwork on 19 December 2026

The [Button feature](../../stories/02-button/features/03-story.md#scenarios) defines Info as the second icon.
The [reference image](../../design/explorer-review/reference/light/10-button-page2.jpg) shows its normal symbol.
[Issue 2658](https://github.com/ewe-studios/ewe_platform/issues/2658) records the previous permanent spinner.

| State | Focus | Content | Action |
| --- | --- | --- | --- |
| Rest | Shift+Tab leaves Info and Tab returns. | Info | No command |
| Loading | Shift+Tab leaves Info and Tab returns. | Spinner | No command |
| After Loading | The control stays enabled. | Info | No command |
| Disabled | A new focus request fails. | The test checks focus only. | No command |

The [desktop examples](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/button/variants/spec.rs) check focus and activation.
The [desktop integration checks](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/button_variants_simulated_desktop.rs) locate the symbol and spinner.
The [signed Server test](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/server_sessions.rs) checks the delivered nodes before, during and after Loading.
The signed test checks the response. It cannot establish keyboard focus or pixel accuracy.

Run these checks from the assigned Mac worktree with its configured Cargo storage.

```sh
cargo test --locked -p foundation_ui --features components --test ui_base
cargo test --locked -p component_explorer --test integration signed_info_icon_restores_after_loading
CARGO_PROFILE_DEV_CODEGEN_BACKEND=llvm cargo test --locked -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- info_icon button::desktop:: --test-threads=4
```

The Mac test build uses the compiler backend named `llvm` for the native window library.
The earlier build fails on its assembly instructions with Cranelift.
Before the fix, six of 12 desktop cases fail. Both modes reject focus at rest and during Loading.
Both modes also show the spinner at rest.
After the fix, all 12 cases pass across Local and in-process Server.
All 43 shared tests and the signed Server case pass.
All 32 desktop Save checks pass across two widths in Local and in-process Server modes.
[Issue 2661](https://github.com/ewe-studios/ewe_platform/issues/2661) tracks the Mac compiler settings.

## Variant actions

The [original action test][actions] checks 10 standard and nine outline variants.

| Original assertion or setup | Replacement |
| --- | --- |
| Open Components and Button. | Every fresh fixture uses the existing Button route setup. |
| At 1320 and 640, each variant displays its exact label and fits between the panel edges. | `variant_labels_at_both_widths` checks all 19 labels. `variants_fit_the_panel_at_both_review_widths` checks both edges of all 19 controls. |
| Every variant accepts focus. Alternate raw Enter and Space in the original order. | `keyboard_actions_record_each_variant_and_count` checks focus before the tested key. Each case replays the earlier keys as setup. |
| Each key shows the exact named action and adds one to the example count. Save's count stays zero. | The keyboard case compares the full receipt, cumulative example count and zero Save count after each key. |

## Shared options

The [original option test][options] checks Disabled, Loading, Selected and Compact in combination.

| Original assertion or setup | Replacement |
| --- | --- |
| Primary initially shows `Primary` and has an unselected flag. | `primary_starts_unselected` compares the label and flag. |
| Disabled accepts Enter and becomes selected. Every variant refuses focus and invocation. | `disabled_can_turn_on` checks Enter and the option. The two `disabled_variants_reject_*` tests check all 19 controls. |
| Loading, Selected and Compact each accept Enter and become selected in that order. | `loading_can_turn_on_while_disabled`, `selected_can_turn_on_while_disabled_and_loading` and `compact_preserves_selected_disabled_variants` check each change. |
| With all four options on, every variant still refuses focus and invocation. Each variant is selected. | The two `disabled_variants_with_other_options_reject_*` tests check rejection. The Compact case checks all 19 selected flags. |
| Compact Primary is shorter than normal Primary. | `compact_height_busy_indicators_and_reset_follow_option_changes` compares the two heights. |
| Disabled accepts Enter again. Loading stays on. Each variant refuses focus and invocation and shows a busy indicator. | `clearing_disabled_keeps_loading` checks Enter and Loading. The two `loading_variants_reject_*_after_disabled_clears` tests check rejection. The renderer checks all 19 indicators. |
| Loading accepts Enter again. Selected and Compact stay on. | `clearing_loading_keeps_selected_and_compact` checks Enter and both remaining flags. |
| Primary accepts Enter and the example count becomes one. | `enter_works_after_clearing_disabled_and_loading` compares the result and the full count. |
| Reset accepts Enter, restores Primary's height, clears its selected flag and returns the count to zero. | `reset_clears_selection_and_count` checks Enter, selection and count. The renderer compares the reset height with the initial height. |

## Reference sections

The [original reference test][reference] checks the sections and their examples at 640.

| Original assertion or setup | Replacement |
| --- | --- |
| Find all 12 sections in the specified top-to-bottom order. | `reference_sections_rings_custom_size_and_group_joins_are_visible` measures each section and checks its order. |
| Four progress examples show 25%, 35%, 68% and 85%. They refuse invocation and show rings. | `progress_shows_each_percentage` and `progress_rejects_invoke` check each result. The renderer locates all four rings. |
| The disabled Info icon refuses focus. The primary icon shows `Search`. | `disabled_info_icon_rejects_focus` and `search_icon_shows_its_name` check these results. |
| Favorite measures 24 by 24. The first two horizontal and vertical segments align and touch. | The renderer compares Favorite's size, both shared axes and both pairs of touching edges. |
| Vertical One accepts focus. Two Tab presses focus Two and then Three. Shift+Tab returns focus to Two. | `first_tab_moves_to_vertical_two`, `second_tab_moves_to_vertical_three` and `shift_tab_moves_back_to_vertical_two` each check one key. Earlier keys are setup. |
| Shadow starts selected, accepts Enter and becomes unselected. | `shadow_starts_selected_and_can_clear` checks the initial flag, Enter and the updated flag. |
| All 29 additional named actions accept direct invocation. The count reaches 29. | `reference_examples_accept_invoke` checks each action in the original order. Its final parameter checks the count of 29. |
| Scroll the final example into view with the pointer. | `final_reference_example_scrolls_into_the_pointer_region` checks that the last example's center is inside the scroll region after native scroll events. |
| Press and release the pointer at the last example's center. The count rises from 29 to 30. | `pointer_activates_final_example_after_scrolling` checks the exact count before the pointer click and after it. |

## Selection and size groups

The [original group test][selection] checks exclusive selection, multiple selection and size changes.

| Original assertion or setup | Replacement |
| --- | --- |
| Disabled accepts Enter and becomes selected. Selected accepts Enter, replaces Disabled and becomes selected. | `single_choice_selects_disabled` and `single_choice_replaces_disabled_with_selected` check the separate actions and flags. |
| Multiple accepts Enter. Compact accepts Enter and becomes selected while Selected stays on. | `multiple_choices_keep_selected_when_adding_compact` checks Enter and both flags. The setup checks the result of Enter on Multiple. |
| A second Enter on Compact clears only Compact. Medium remains selected. | `multiple_choices_keep_selected_when_clearing_compact` checks Enter, both choice flags and the Medium flag. |
| Each of the four sizes accepts Enter at 1320 and 640. Each selected size clears the other three. | `each_size_choice_selects_only_its_size_at_both_widths` checks Enter and all four flags for each size and width. The narrow examples start from Large. |
| Primary meets the minimum height for each size and grows with each choice. | `primary_height_increases_with_each_size_at_both_review_widths` keeps the minima of 24, 30, 38 and 46 and compares consecutive heights at each width. |

## Verification

The desktop target registers 32 acceptance tests in each mode.
Five renderer tests exercise both modes. Each mode opens 236 fresh acceptance fixtures.
The source audit matches the four original tests. It checks example order, named targets, native inputs and size limits.
The option cases use the original 1320 by 900 window. Review cases use the original widths and 760-pixel height.

The Cargo test build uses the default profile and the assigned Mac Cargo storage.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
cargo test --locked -j 2 -p component_explorer --test desktop_headless --features desktop-headless-acceptance --no-run
```

The combined run checks both migrations. The table shows elapsed test time in seconds, without build time.

| Run | Result | Seconds |
| --- | --- | --- |
| Before retirement | All six originals, 94 replacements and 34 existing Button Save tests pass. Discovery lists 2,721 tests. | 922.49 |
| Controlled changes | All 200 runs fail at the expected assertion. | 306.95 |
| After retirement | All 94 replacements and 34 existing Button Save tests pass. Discovery removes exactly six originals and lists 2,715 tests. | 761.99 |

Each temporary edit changes a captured observation after a real simulated desktop input or view read.
The runner restores the edited files byte for byte before retirement and the final build.
Scoped Rust formatting and Git whitespace checks pass. The coverage check passes for all 118 workbench stories.

The Button cases detect 132 changed outcomes across all 64 registrations.
The renderer tests detect 30 changed measurements. Each probe runs separately in Local and in-process Server modes.

| Observation | Controlled change | Expected failure |
| --- | --- | --- |
| Variant label or receipt | Return a different variant label or action receipt. | The label case or keyboard receipt case fails in each mode. |
| Example and Save counts | Return the previous example count or replace zero in the Save count after the action. | The keyboard count check fails for the affected control in both modes. |
| Rejected focus and direct invocation | Report an accepted result for the blocked target after the native operation. | The applicable Disabled or Loading check fails in both modes. |
| Compact, reset and size height | Return normal height for Compact, change the reset height, or substitute a size below its minimum or equal to the previous size. | The strict comparison in the affected renderer check fails. |
| Selected flags | Report that Selected clears after adding Compact, or invert a size selection flag. | The relevant group selection check fails in both modes. |
| Progress and native focus | Return a different percentage or report that the expected vertical segment lacks focus. | The affected percentage or Tab check fails in both modes. |
| Direct and pointer activation | Drop one receipt count update from the observed result or return 29 after the pointer click. | The invoke count or final pointer count check fails. |
| Containment, busy indicator, rings and joins | Move a variant edge past the panel, remove one indicator or ring, or move a joined edge. | The affected renderer measurement fails. |
| Scroll region | Report a final center beyond the detail scroll region. | The renderer containment check fails. |

Live signed Server, live desktop, browser, Apple mobile, Android and Kit visual comparisons require separate evidence.
Existing story records retain appearance checks for pressed style, rounded group edges, icon placement and custom colors.

[issue]: https://github.com/ewe-studios/ewe_platform/issues/2510
[button]: ../../stories/02-button/features/03-story.md
[group]: ../../stories/03-button-group/features/03-story.md
[spec]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/button/variants/spec.rs
[driver]: ../../../../backends/foundation_ui/examples/component_explorer/tests/infra/simulated_button_variants.rs
[renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/button_variants_simulated_desktop.rs
[save]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/button/spec.rs
[actions]: https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/button_variants.rs#L43-L74
[options]: https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/button_variants.rs#L77-L141
[reference]: https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/button_variants.rs#L144-L283
[selection]: https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/button_variants.rs#L286-L330
