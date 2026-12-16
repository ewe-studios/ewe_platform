# OtpInput gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/50-otpinput.jpg)

Use the [section measurements and manual checks](visuals.md) for all four sections.
Run each of the 15 scenarios in Local and signed Server modes.
The desktop examples (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/otp_input/spec.rs`) follow the scenario order.
The driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_otp_input.rs`) reads named bounds, text and image sources.
It uses proposed targets with the otp-input- prefix. Row names are code, single, pairs, custom and locked.
Cell numbers start at one. For example, otp-input-pairs-cell-3-mask identifies the second pair's first mask.
Missing targets fail the check. The current two-input gallery lacks these observations.
Keep product verification open until both runs and the manual comparisons pass.

The desktop harness opens Local and in-process Server through `crate::explorer(false)` and `crate::explorer(true)`.
These runs cannot establish external signed Server delivery. Repeat the scenarios on that host and record independent evidence.
