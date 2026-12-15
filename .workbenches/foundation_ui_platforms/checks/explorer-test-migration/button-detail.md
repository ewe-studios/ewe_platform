# Button detail test migration

[Button](../../stories/02-button/STORY.md) describes saving a change once.
The [base example](../../stories/02-button/features/01-base.md) and [gallery example](../../stories/02-button/features/03-story.md) cover repeated Save activation.
The [shared specification](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/button/spec.rs) checks the detail panel.
The [renderer test](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/button_simulated_desktop.rs) checks the painted button faces.

| Original assertion or action in `desktop_review_disabled_button_paint_matches_its_activation_state` | Replacement |
| --- | --- |
| Locked rejects Enter. | `locked_rejects_enter` checks rejection and a displayed count of zero. |
| Finish rejects Enter before Save starts. | `finish_rejects_enter_before_save` checks rejection and a displayed count of zero. |
| Clicking Locked and idle Finish after rejected Enter input leaves the displayed count at zero. | `locked_rejects_click` checks Locked in isolation. `finish_rejects_click_before_save` checks zero after the two Enter attempts and Locked click. It checks zero again after clicking Finish. |
| Locked, idle Finish, ready Save and active Finish have painted quads at their named bounds multiplied by the desktop scale. | The renderer test finds each quad at its scaled bounds. |
| Locked and idle Finish have the same background. | The renderer test compares those backgrounds after the rejected Enter and pointer attempts. |
| Enter activates Save. | `save_accepts_enter_once` checks acceptance, a displayed count of one, and the pending status. |
| A second Enter on pending Save fails. | `busy_save_rejects_a_second_enter` checks rejection, a displayed count of one, and the pending status. |
| Active Finish uses the ready Save background. Locked uses a different background from ready Save. | The renderer test keeps both comparisons and samples active Finish after the rejected second Save. |
| A click on active Finish makes the displayed count two. | `finish_completes_pending_save` starts from a rejected second Save. It checks the exact count and the end of the pending status. |
| Finish rejects Enter after completion. | `finish_rejects_enter_after_completion` checks rejection and a displayed count of two. |

The desktop target registers eight cases per width and delivery mode, for 32 acceptance cases.
Each case opens a fresh detail panel at 1320 or 640 pixels in Local or in-process Server mode.
The renderer test checks both widths in both modes and reads the current desktop scale.
The migration scope covers this detail-panel case. The variant gallery and separate integration cases retain their own coverage.

## Verification

The original test passes on the Mac. The first co-run passes all 32 acceptance cases and the renderer test.
The accumulated count case passes at both widths in both modes. All four registrations reject the wrong count after the Finish click.
The controlled runs reject one wrong observation in each of the other 28 acceptance cases and the renderer test.
All 12 pointer registrations reject a changed count at the existing assertion in 29.03 seconds.
All 33 replacements pass after retirement. The scoped Rust formatting and story coverage checks pass.

| Controlled observation | Expected failure |
| --- | --- |
| Reverse the reported Enter result after the action. | The four rejection scenarios and the Save activation scenario fail their Enter checks. |
| Append a digit to the count after each pointer action. | The two idle click scenarios and the Finish completion scenario fail their count checks. |
| Return the Locked face in place of the active Finish face. | The active Finish comparison fails against ready Save. |

Live signed Server, live desktop, browser, Apple mobile, Android, and Kit visual comparisons need separate evidence.
