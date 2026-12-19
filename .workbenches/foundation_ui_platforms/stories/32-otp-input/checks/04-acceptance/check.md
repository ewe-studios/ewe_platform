# OtpInput gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/50-otpinput.jpg)

Use the [section measurements and manual checks](visuals.md) for all four sections.
Run each of the 21 scenarios in Local and signed Server modes.

**Pending local test mapping.** The paths and case names below refer to the local worktree. This documentation update excludes the revised tests.

The desktop examples (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/otp_input/spec.rs`) cover the scenarios as mapped below.
The driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_otp_input.rs`) reads named bounds, text and image sources.
It uses proposed targets with the otp-input- prefix. Row names are code, single, pairs, custom and locked.
Cell numbers start at one. For example, otp-input-pairs-cell-3-mask identifies the second pair's first mask.
Missing targets fail the check. The current two-input gallery lacks these observations.
Keep product verification open until both runs and the manual comparisons pass.

The desktop harness opens Local and in-process Server through `crate::explorer(false)` and `crate::explorer(true)`.
These runs cannot establish external signed Server delivery. Repeat the scenarios on that host and record independent evidence.

## Map gallery scenarios to desktop cases

Count scenarios from one in file order. Each row names the existing desktop case for each scenario in order.

| Scenarios | Desktop cases |
| --- | --- |
| 1–6 | `opening`, `leading_zero`, `backspace`, `mask`, `reveal`, `grouping` |
| 7–10 | `disabled` covers reveal, click, Backspace and 9 in sequence |
| 11–17 | `descriptions`, `initial_values`, `completion`, `seventh`, `full_width`, `paste`, `letter` |
| 18–21 | `large` covers Large, XSmall, Small and Medium in sequence |

The disabled case checks 123456 after reveal, Backspace and digit entry.
Pause immediately after the click for a manual check before Backspace.
Confirm 123456, no active ring and no caret. Check empty Default and no report after each trigger.
Use the [resize steps](visuals.md#resize-with-a-completed-code) to verify the original digits after each masked size selection.
