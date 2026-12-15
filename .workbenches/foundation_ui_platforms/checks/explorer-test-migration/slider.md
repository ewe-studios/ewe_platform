# Slider test migration

[Story 11](../../stories/11-slider/STORY.md) describes how a person sets a value within a range.
The [acceptance specification](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/slider/spec.rs) uses a fresh fixture for each case.
The [desktop integration tests](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/slider_simulated_desktop.rs) inspect rendered bounds and the raw accessibility tree.

| Original test in `slider_review.rs` | Acceptance evidence | Desktop integration evidence |
| --- | --- | --- |
| [`default_and_range_respect_steps_and_coincident_endpoints`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/slider_review.rs#L56) | Volume starts at 75. Right shows 90. Home and Left at the minimum show −255. End shows 255. The midpoint shows 0. Price starts at $12 – $45. Move the lower thumb to the upper thumb. Reject an upper-thumb step below it. Move the upper thumb to $100. Move only the lower thumb to $46. | |
| [`reversed_capacity_duration_and_temperature_keep_separate_values`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/slider_review.rs#L85) | Capacity starts at 5 GB. Right shows 6 GB and the track position shows 2 GB. Read each even month label from 0 to 12. End moves duration from 5 to 12. Temperature moves from 3600 K to 3700 K, 2000 K and 6500 K. Changing temperature leaves duration at 12. | |
| [`speed_and_output_map_track_positions_and_boundaries`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/slider_review.rs#L113) | Speed starts at 1.00×. Right shows 1.05×. Track positions show 0.50×, 1.00× and 2.00×. Home shows 0.25×. End shows 4.00×. Output starts at 0.0 dB. Track positions show −15.0 dB, 0.0 dB and 3.0 dB. Home shows −∞ dB. End shows 6.0 dB. | |
| [`color_channels_are_vertical_and_copy_the_latest_color`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/slider_review.rs#L140) | Check that each color track is vertical and stays inside the panel at both widths. The vertical hue input changes 137 to 90. Set alpha and lightness to their maxima. Read the resulting #FFFFFF. Copy writes #FFFFFF to the clipboard. A separate case reads the exact confirmation. | At 640 and 1320 pixels wide and 760 pixels high, check all four tracks. Each is taller than wide. Both horizontal edges stay within the panel. |
| [`options_lock_all_channels_without_changing_their_values`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/slider_review.rs#L177) | Begin at volume 90. Check that Options opens and closes when Disable runs. Try focus separately on each locked control. After all 12 reject focus, a pointer click leaves volume at 90. Reset restores 75 after the rejected click. | Repeat the original lock, focus, pointer and reset sequence. Find the Slider role with each of the 12 original accessible labels. |
| [`speed_preview_and_detail_share_the_same_value`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/slider_review.rs#L236) | Search for Slider and change preview speed to 1.05×. Open the detail and read 1.05×. Change detail speed and go back. Read 1.10× in the preview. In a separate case, check that focus returns to the Slider card. | |

GB means gigabytes. K means kelvin. dB means decibels.

## Setup and scope

The desktop fixture runs the Explorer in a simulated window. Local and in-process Server cases register separately.
Given checks the route and each required starting value. It also checks the result of any setup input.
Given verifies keyboard focus. When sends one key and retains the displayed result and any surface error.
The driver checks that pointer input can reach the named track.
The acceptance cases preserve the original action results across fresh fixtures.
The lock setup opens Options once. Disable closes Options as part of the original action sequence.
The desktop integration runs both deliveries independently. It keeps the original widths, height and accessibility labels.

The evidence covers the existing Explorer examples. Story 11 separately specifies a base change count and themed range fill.
The migration adds no proof for those requirements. Live signed Server, live desktop, browser and mobile results remain open.
Comparison with the Kit reference images remains open.

## Mac verification

Use the Mac with the configured target and cache.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance 'slider::' 'slider_integration::' -- --list
cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance 'slider::' 'slider_integration::'
```

Discovery lists 53 acceptance cases per delivery and two desktop integration cases per delivery.
On [Dark Tower](linux.md), all 110 revised cases pass and reject their controlled wrong results at the expected assertions.
The revised Mac run remains in progress. The original module stays registered until it passes.

## Controlled wrong observations

Change the retained observation after When in each case. Keep Given and all earlier observations intact.
Use the same wrong observation in the Local and in-process Server registrations.
Check that the failure matches the case assertion. Restore the clean sources and repeat the clean run.

| Cases | Wrong observation to inject |
| --- | --- |
| Thumb and locked pointer cases | Replace only the final returned readout with a sentinel. This includes cases that must keep their previous value. |
| Even month labels | Replace the observed label for month 6 with 7. |
| Duration independence | Keep the temperature result and report duration 11 after the input. |
| White color readout | Keep the lightness result and report #000000 for the color. |
| Copy and copy confirmation | Report #000000 in the clipboard case. Report a missing message in the confirmation case. |
| Locked focus cases | Report that the focus attempt succeeded. |
| Reset volume | Report volume 90 after Reset. |
| Open the changed detail | Report detail speed 1.00× after navigation. |
| Return to the preview | Report preview speed 1.05× after navigation. |
| Restore card focus | Report that the Slider card has no focus. |
| Color track acceptance at each width | Report a nonvertical Hue track in the orientation case. Report that Hue crosses a panel edge in the containment case. |
| Color bounds | Replace one measured height with the measured width. In separate checks, move a bound beyond each panel edge. |
| Slider roles and labels | Change one expected node observation to a different role. In a separate check, remove its label. |
