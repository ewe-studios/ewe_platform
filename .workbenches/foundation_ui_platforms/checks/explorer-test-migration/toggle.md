# Toggle and Toggle Group test migration

[Story 05](../../stories/05-toggle/STORY.md) defines how Preview and Favorite keep their own pressed values.
[Story 06](../../stories/06-toggle-group/STORY.md) defines how a person chooses a period or several formats.
The [shared scenarios](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/toggle/spec.rs) check the visible and accessible states.
The [renderer test](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/toggle_simulated_desktop.rs) checks the measured Preview height.

| Original test in `toggle_review.rs` | Acceptance evidence | Renderer evidence |
| --- | --- | --- |
| [`single_choices_replace_and_clear_within_their_group`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/toggle_review.rs#L69) | Check Week as a pressed button. Click Week and read None. Click Day, Week, Month, Compact, Comfortable and Spacious in separate cases. Check the pressed state of all three choices in each group. Press Space on Spacious and check its clear state and the pressed Month state. Press Space on Month after clearing Spacious. Check that both groups are clear. Check the accessible Button role, label and pressed state for Week, Spacious and Month. | The shared pointer and keyboard setup checks vertical containment after it reveals a detail control. |
| [`formatting_and_icon_groups_keep_independent_pressed_values`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/toggle_review.rs#L102) | Click Bold, Italic, Code, the three Ghost icons, the three Outline icons and Favorite at the original narrow size. Check all ten values after each click. Read Bold, Italic, Code when all formats are pressed. Press Space once in a fresh case for each choice. Check that its value clears. Check Italic remains a pressed button after clearing Bold. Check Preview remains a pressed button. | Use the same detail viewport and reveal check for the narrow window. |
| [`preview_and_size_changes_survive_navigation_until_reset`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/toggle_review.rs#L146) | Filter the gallery and clear Preview with Space. Open the detail and check Preview is clear and Medium is selected. Select Extra Small, Small, Medium and Large in separate cases. Check each size selection and that Preview remains clear. Press Favorite in detail, return and check it stays pressed. Reopen and check Large stays selected. Reset and check Preview is pressed, Favorite is clear and Medium is selected. Check the accessible Preview Button role, label and pressed state in detail. | Start above zero and check that each successive Preview height increases through all four sizes. |

A separate Month case keeps Spacious pressed during setup and verifies that the density choice survives the period change.
Each case creates a fresh Explorer. Given replays the actions needed for its starting state and verifies that state.
When sends one action and captures its result. Then checks the captured observations.

## Mac verification

The simulated desktop uses the real Explorer. It registers Local and in-process Server acceptance cases separately.
The renderer case measures both delivery modes.

Run the two filters after the coordinator registers the replacements.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance 'toggle::'
cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance 'toggle_integration::'
```

Discovery lists 39 acceptance cases per delivery mode and one renderer case.
The first Mac run passes 77 migrated cases and three original cases in 1,303.55 seconds.
This elapsed time includes a pause while other suites run.
The two added Month cases pass in 15.09 seconds.
The two existing Month cases pass again in 13.83 seconds.
On [Dark Tower](linux.md#controlled-checks), all 79 cases reject their controlled wrong results at the expected assertions.

| Case family | Controlled wrong result to inject after When |
| --- | --- |
| Clear the current period | Replace the captured period summary with Week. For the separate setup check, change the observed Week button role or pressed state. |
| Select a period or density | Invert the newly selected choice in the captured values. Keep the other group observation intact. |
| Clear Spacious or Month | Replace the cleared choice with a pressed choice in the captured state. Separately change the accessible pressed state for that choice. |
| Clear Month after clearing Spacious | Report Spacious as pressed after clearing Month. |
| Click or clear an independent choice | Invert the changed choice in the captured values. Separately replace the formatting summary or change the accessible Italic or Preview pressed state. |
| Clear Preview in the gallery | Report Gallery Preview as pressed after Space. |
| Open detail after clearing Preview | Report Preview as pressed in the detail result. |
| Select a size or reopen detail | Report the expected size as unselected. |
| Return to the gallery | Report Gallery Favorite as clear after returning. |
| Reset the example | Report Preview as clear or Favorite as pressed in the captured reset result. |
| Measure Preview height | Report the previous height after a size change. |

Change the captured results in the individual scenario or renderer case to preserve Given.
Check that each failure reaches its intended assertion. Restore the clean sources and repeat the clean runs.

Live signed Server delivery and live desktop, browser, Apple mobile and Android results remain pending.
Comparison with the Kit reference images remains separate.
