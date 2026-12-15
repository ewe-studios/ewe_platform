# Stepper test migration

[Story 13](../../stories/13-stepper/STORY.md) describes how a person tracks progress through ordered steps.
The [shared specification](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/stepper/spec.rs) exercises the four Explorer examples.
The [renderer tests](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/stepper_simulated_desktop.rs) check placement and paint.

The original file registers two tests. The table maps their individual observations.

- [`stepper_groups_keep_independent_choices_across_orientation_and_disabled_input`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/stepper_review.rs#L62)
- [`stepper_sizes_keep_the_current_step_at_both_widths`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/stepper_review.rs#L120)

| Original `stepper_review.rs` evidence | Acceptance replacement | Renderer evidence |
| --- | --- | --- |
| All four groups start at the expected current and enabled steps. | Given checks all fourteen current flags and accessible disabled flags against the initial choices. | |
| The vertical and centered groups show each description. | Read all four vertical descriptions and all three centered descriptions. | |
| The first group starts horizontal. Click Step 3, return to Step 2, and switch to vertical. | Click Step 3, return to Step 2 with keyboard activation, and change direction in separate scenarios. Check that each action keeps the other choices. | Compare the right and left bounds before the change. Compare the bottom and top bounds after it. |
| Activate Step 1 while vertical, then return to horizontal. | Activate Step 1 vertically and change direction in separate scenarios. Check the direction and retain the choices after the change. | |
| Click Shipping, Check and the third centered step. | Check each pointer choice separately. Compare all four current choices after each click. | |
| Disable the panel, then try the second, Order, Folder and first centered steps with both input methods. | Check the accessible disabled flags after the toggle. Run a pointer case and a keyboard case for each disabled step. Given replays the earlier attempts in order and checks their results. Give each Enter case the prior pointer attempt on the same step. Check that the choices persist and that each Enter attempt is rejected. | |
| Enable the panel again, then activate Preview, Finish, Building, Asterisk and the second centered step. | Given completes all four pairs of rejected inputs. Check the enabled flags and retained choices after the toggle. Check each keyboard choice separately. | |
| Reset after changing the choices. | Check all four default choices and enabled flags after Reset. | |
| Medium starts selected. Each size stays selected and keeps the current step at both widths. | Given verifies Medium. Select Extra Small, Small, Medium and Large in separate scenarios. Given replays and checks each previous size. Check the size and all four choices after each selection. | At widths 640 and 1320, check each size selection and every current and accessible disabled flag. |
| Every step stays inside the panel. The first marker uses the expected size. | | Compare all fourteen step bounds with the panel at both widths and every size. Check the painted marker diameters of 12, 14, 16 and 18 after scaling. |
| Route and action helpers check activation success and surface errors. | The fixture checks route activations and surface errors. The scenario steps check the result of each direct activation and the surface error after each accepted action or click. | The measurement driver checks each toolbar activation and surface error. |

## Setup and scope

Each acceptance scenario opens a fresh simulated desktop fixture.
Local and in-process Server fixtures register the same 29 scenarios independently.
Given performs and verifies any prior choices. When performs one action and stores its observation.
Then checks that stored observation. The steps supply the expected choices, descriptions and size state.
The renderer checks use both delivery modes and preserve the original viewport dimensions and paint measurements.

The Server fixture negotiates with the in-process service.
Live signed Server delivery, live desktop, browser, Apple mobile and Android evidence remain pending.
The migration carries over the two Explorer tests.
The Step 3 check observes the current flag. The completion state of prior steps needs separate evidence.
The base step index and visual comparison with Kit also need separate evidence.

## Mac verification

Use the Mac with an Apple Silicon processor and the configured shared target and registry.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance 'stepper::' 'stepper_integration::'
```

Discovery lists 58 acceptance cases and two renderer tests.
The Stepper story coverage check reports zero problems.
On [Dark Tower](linux.md), all 60 revised cases pass and reject their controlled wrong results at the expected assertions.
The revised Mac run remains in progress. The original module stays registered until it passes.

Rerun the clean Stepper acceptance and renderer filters in both delivery modes.
Rerun the controlled wrong observations after the active When in each case.
The disabled pointer recipe removes the observed disabled flag. The Enter recipe reports an accepted activation.
The size recipe clears the selected flag. The enabling recipe removes the observed enabled state.
