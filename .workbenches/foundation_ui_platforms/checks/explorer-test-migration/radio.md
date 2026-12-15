# Radio and Radio Group test migration

[Story 08](../../stories/08-radio/STORY.md) defines the Radio choice and disabled pickup outcomes.
[Story 09](../../stories/09-radio-group/STORY.md) defines single selection, group independence and orientation.
The [shared scenarios](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/radio/spec.rs) read the rendered choices.
The [desktop integration tests](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/radio_simulated_desktop.rs) check layout, paint and child validation.

| Original `radio_review.rs` test | Shared acceptance replacement | Desktop integration evidence |
| --- | --- | --- |
| [`pickup_keeps_express_and_billing_changes_independently`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/radio_review.rs#L62) | Start at Standard and Yearly. Read the three exact descriptions and verify that each has visible area. Click Express. Click disabled Store pickup and try Enter in separate cases. Select Monthly, Lifetime and Yearly separately. Select Standard again. Check the unchanged group's choice after each action. | The shared driver reads named bounds for description visibility. |
| [`tab_returns_to_the_selected_option_and_arrows_skip_pickup`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/radio_review.rs#L96) | Start with focus on Standard. Check Down to Express, Tab to Yearly, Right to Lifetime, Shift-Tab to Express, Down to Standard and Up to Express. Each case checks the focus after one key press. The last case checks Express and Lifetime. | The shared driver maps keys and focus to desktop input and named controls. |
| [`sizes_apply_to_both_groups_and_keep_their_selections`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/radio_review.rs#L117) | Verify the default Medium size. Use Enter to select Express and Monthly before the viewport changes in Given. Verify both selections after the change. Check the selected size and both choices after each size change. Compare the visible group orientations and verify that the billing options fit in both viewports. | Check the vertical delivery order, horizontal billing order, equal billing top edges and panel containment. Measure all six indicator diameters at all four sizes and both original viewports. |
| [`preview_and_detail_share_choices_until_reset`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/radio_review.rs#L176) | Filter the gallery for Radio and select Express in the preview. Open detail and check Express and Yearly. Select Monthly, go back and check Express and focus on the Radio card. Reopen and check Express and Monthly. Reset and check Standard and Yearly. | The shared driver reads the named focus target and preview state. |
| [`desktop_accepts_only_one_optional_radio_description`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/radio_review.rs#L235) | The description scenario checks what the person reads in the Explorer. | Accept a checked Radio with zero children or one named description. Keep the root identifier and exact description text. Reject a second text child and a nested control. |

Each group check verifies that the host reports no surface error.
It reads the checked and disabled states of all six options.
Each option has one accessibility node with the Radio role, exact name and expected checked state.

## Desktop setup and scope

The shared scenarios use a fresh simulated desktop with the real Explorer application.
The fixtures register 30 cases for Local delivery and 30 for in-process Server delivery.
The viewport cases use 640 by 760 and 1320 by 1000 pixels.
The desktop renderer checks use both delivery paths. Child validation uses a direct Local desktop view.
The test harness uses the scoped Valtron boundary to keep the window on its owning thread.

Live signed Server, live desktop, browser, Apple mobile and Android evidence remain pending.
The migration checks named activation and selection state. It adds no Base action count or renderer-free evidence.
The paint check preserves the existing diameter contract for every option.
It does not establish the checked dot and visible focus indicator together, or compare against the Kit references.
Light and dark visual comparison remains open.

## Mac verification

The coordinator registers these files with the simulated desktop test target.
After registration, use the configured `foundation_ui` Cargo target and cache.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance 'radio::' 'radio_integration::' -- --list
cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance 'radio::' 'radio_integration::'
```

Discovery lists 30 Local cases, 30 in-process Server cases and two desktop integration cases.
On the Mac, all 62 revised cases pass in 611.27 seconds.
On [Dark Tower](linux.md#controlled-checks), all 62 cases reject their controlled wrong results at the expected assertions.

## Controlled wrong observations

Change each observation after When returns and before Then checks it.
Keep the setup and the product behavior the same during the failure run.
Run each change for Local and in-process Server cases.

| Migrated cases | Wrong observation | Expected failure |
| --- | --- | --- |
| Read the delivery descriptions | Remove the first description's visible area. On a separate run, replace its text. | The description visibility and exact text checks fail. |
| Choose Express, click disabled pickup, change billing and choose Standard | Replace the Standard option's observed checked state with a missing value. | The checked-state check fails. |
| Try pickup with Enter | Report that the keyboard activation succeeded. | The disabled activation check fails. |
| Move focus with the six keyboard steps | Remove the focus observation after each trigger key. | The focus target check fails. |
| Choose each size in the narrow and wide views | Replace the selected-size flag with false. | The selected-size check fails. |
| Compare orientations in the narrow and wide views | Remove the reported delivery orientation. | The visible delivery orientation check fails. |
| Check billing fit in the narrow and wide views | Report that billing does not fit the panel. | The billing fit check fails. |
| Open, reopen and reset detail | Remove an accessible Radio name from the returned groups. | The accessibility name check fails. |
| Go back after changing billing | Remove the preview's focused target. | The card focus check fails. |
| Check renderer bounds and paint | Reverse the billing order comparison. On a separate run, use an incorrect indicator diameter. | The order and paint checks fail. |
| Validate child contents | Treat the duplicate text child as an allowed result. | View creation rejects the duplicate. |

For additional checks, duplicate one accessible Radio node or clear its checked state.
The unique-name or accessible checked-state check must fail.
Restore the clean sources and confirm that the test run passes again.
