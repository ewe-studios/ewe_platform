# Switch test migration

[Story 10](../../stories/10-switch/STORY.md) describes how a person turns a setting on or off.
The [shared specification](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/switch/spec.rs) uses a fresh fixture for each case.
The [renderer tests](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/switch_simulated_desktop.rs) retain the desktop geometry and paint observations.

| Original test in `switch_review.rs` | Acceptance evidence | Renderer evidence |
| --- | --- | --- |
| `each_setting_changes_once_and_keeps_keyboard_focus` | Click each enabled switch and compare every value. Press Space to restore each original value and keep focus. Check the cumulative count from one to ten. Read the accessible role, unique label, value and enabled state. | The update keeps the bounds of each switch. |
| `locked_on_and_off_switches_ignore_pointer_and_keyboard` | Try each locked example with pointer and keyboard in separate cases. Keep the initial value, accessible role, unique label and disabled state. Keep the accepted count at zero. | |
| `size_changes_keep_long_tracks_and_semantic_colors` | Start at Medium. Choose Small, Extra Small, Large and Medium. Check the selected size, the Destructive value and the accepted count. | Measure the four tracks at each size. Compare the Success and Destructive colors. Check horizontal containment at both window sizes. |
| `preview_changes_reach_detail_and_reset_restores_defaults` | Press Space on the preview. Open the detail and check its status and count. Go back and check the preview value and card focus. Reopen and check the size and count. Reset the values, size and count. | |

## Setup and scope

The simulated desktop runs the real Explorer with Local and in-process Server delivery.
The two registration modules report cases separately.
The scoped test executor keeps the simulated window on the thread that creates it.
The renderer proof uses the existing Explorer paint values and bounds.
Live signed delivery, live device results and comparison with Kit reference images remain separate.

## Mac verification

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance 'switch::'
cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance 'switch_integration::'
```

The clean binary passes all 65 cases on the Mac.
The run includes 31 Local cases, 31 in-process Server cases and three renderer cases.
Full discovery lists each delivery mode separately and shows no case under the former `switch_review` module.

The controlled binary rejects a wrong observation in each of the 65 cases.
The acceptance assertions reject wrong setting values, counts, size selections, keyboard results, status and focus.
The renderer assertions reject a shifted row, a shifted switch and a wrong track width.
Each test fails at its intended assertion.
The test sources match their clean copies after restoration.
