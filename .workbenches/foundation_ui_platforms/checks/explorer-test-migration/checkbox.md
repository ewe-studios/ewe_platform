# Checkbox test migration

[Story 07](../../stories/07-checkbox/STORY.md) defines Checkbox base behavior, the styled control and the gallery example.
The [shared specification](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/checkbox/spec.rs) gives each case fresh data.
The [desktop tests](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/checkbox_simulated_desktop.rs) retain geometry and link dispatch checks.
The [shared desktop input](../../../../backends/foundation_ui/examples/component_explorer/tests/infra/simulated_checkbox.rs) retains the original pointer reach checks.

| Original `checkbox_review.rs` test | Acceptance replacement | Desktop integration evidence |
| --- | --- | --- |
| [`independent_options_accept_one_action_per_input`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L96) | Six pointer cases verify each starting value and visible label. Select item has no visible label. Each click preserves the five other values. Read the accessible name, state and enabled flag. Check counts 1, 3, 5, 7, 9 and 11. Six Space cases verify focus setup, restored values and counts 2, 4, 6, 8, 10 and 12. Separate cases read the exact download help and all three terms text parts. At each window size, all six options fit after scrolling. Each option is reachable and accepts one pointer action. | Check all six option bounds against the panel at 640 × 760 and 1320 × 1000. |
| [`project_files_and_workflow_keep_independent_mixed_states`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L169) | Select Notes in the filtered gallery. Open the detail and read All files as mixed and enabled. Keep all five project transitions. The parent states are checked, clear, mixed, mixed and checked. Check each file value and counts 2 through 6. Back keeps Notes selected and Photos clear. Reopen and reset. Verify count zero, only README selected, mixed project state and Notes clear. | The desktop driver reads the macOS mixed state from numeric value 2. It reads the toggled state on other desktop systems. |
| [`disabled_choices_preserve_both_values_without_actions`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L228) | Click Checked, Unchecked and Locked file separately. Check the original values, accessible names, states, disabled flags and zero count. In separate cases, click each disabled checkbox in Given and check that Enter is rejected in When. | The pointer helper keeps the label hit, scroll movement, visible bounds and reachable point checks. |
| [`size_options_resize_the_indicator_without_toggling_it`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L254) | Select Small, Medium, Large and Extra Small separately. Each case verifies the selected size, the checked indicator and count one. Reset restores Medium, the clear value and count zero. | Compare width and height to the initial Medium bounds. Preserve the original differences of −4, 0, +4 and −8 desktop units. Reset restores both initial dimensions. |
| [`terms_link_is_independent_of_acceptance`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L287) | Verify one accessible Link named “terms of service” and an empty initial request queue. Click with terms clear. Press Enter after the prior click and checking the terms. Each input requests exactly `https://github.com`. The clear state keeps count zero. The checked state keeps count one. | The desktop driver reads Link roles and labels from the accessibility tree. |
| [`links_require_registration_and_a_successful_action`](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/checkbox_review.rs#L350) | The Explorer acceptance cases use the registered Terms link above. | Keep the host fixture. The disabled link rejects pointer and Enter requests. The unknown key and unregistered control send no request and expose no error. The rejected action sends no request and exposes an error. |

## Desktop verification

The target runs on the Mac with the configured `foundation_ui` Cargo cache.
The two acceptance modes each create a simulated window and an independent Explorer fixture.
The desktop link dispatch integration test uses a local host fixture, as the original does.
Discovery lists 47 Local cases, 47 in-process Server cases and three desktop integration tests.
On the Mac, all 97 revised cases pass in 882.46 seconds.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance 'checkbox::' 'checkbox_integration::'
```

### Controlled wrong observations

Change the captured observation between When and Then for each selected acceptance case.
This keeps Given on the original data. Run each change in both delivery modes and confirm the named assertion fails.

| Case group | Candidate change | Expected failure |
| --- | --- | --- |
| Six option clicks | Restore the clicked option in the captured values or replace its captured accessible state. | The clicked option value or accessible state differs. |
| Six option Space cases | Keep the captured value from after the click. | The value fails to return to its initial state. |
| Six narrow window options | Mark each captured option as outside the visible area. | The option visibility check fails. |
| Six wide window options | Mark each captured option as unreachable. | The pointer reach check fails. |
| Mixed Notes preview | Change the captured All files state from mixed to checked. | The All files accessibility state differs. |
| Five project transitions | Reverse one file value in the captured array. | The file selection differs. |
| Gallery return | Replace the captured Notes value with clear. | The preview Notes value differs. |
| Project reset | Replace the captured count with one or keep Notes checked. | The reset count or Notes value differs. |
| Three disabled pointer cases | Replace the captured count with one or mark the captured option enabled. | A disabled action changes the count or enabled state. |
| Three disabled Enter cases | Return true for the captured Enter result. | The keyboard rejection check fails. |
| Four size cases | Change the captured selected flag to false. | The size selection check fails. |
| Size reset | Keep the captured indicator checked. | The reset value differs. |
| Download help and terms text | Remove one word from the captured help or one part of the captured terms text. | The expected copy differs. |
| Two link activation cases | Remove the captured request or substitute a different destination. | The link destination check fails. |
| Panel bounds | Substitute one captured option bound that crosses the panel edge. | The viewport containment check fails. |
| Indicator dimensions | Add one unit to a captured indicator dimension. | The size or reset measurement differs. |
| Link dispatch | Add a captured destination for the rejected action. | The host dispatch check sees an unexpected request. |

Restore the clean sources after these checks. Compare each restored file to its clean copy.
On [Dark Tower](linux.md#controlled-checks), all 97 cases reject their controlled wrong results at the expected assertions.

## Scope still pending

Live desktop, browser, Apple mobile, Android and live signed Server cases need separate evidence.
The migrated review checks a mixed accessibility state. Feature 02 still requires a comparison of the mixed mark with the checked mark.
Feature 01 still needs separate evidence for its standalone two-file case.
Feature 03 calls for Space to select initially clear Product updates. The original Space checks restore each option after a pointer change.
The original gallery return checks preserve the preview values. Story coverage for restored search and card focus needs separate evidence.
