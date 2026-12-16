# OtpInput · Gallery story

## Context

The Kit registers [OtpInputStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L116) for OtpInput. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: OtpInput Gallery story

  Rule: The user can compare editable and disabled codes

    Scenario: Compare editable and disabled codes
      Given Masked is off and only 01 remains in the three-pair example
      When I type 2 in the grouped code
      Then the second pair starts with 2 and the disabled code stays 123456
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare editable and disabled codes | The second pair starts with 2 and the disabled code stays 123456. |

## Scope

Own the example setup and observation needed to compare editable and disabled codes. The base and themed features own reusable behavior.

## Laws

L1. The disabled example retains its initial digits.

## Invariants

I1. Group gaps never enter the code buffer.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Options and masked cells | Check marks Masked in Options. Each populated masked cell centers one Asterisk. The four custom cells show larger marks. Disabled uses faint marks. Unmasking reveals digits in place. |

### Light · Default, Grouping, Custom size, Disabled

[![Light · Default, Grouping, Custom size, Disabled](../../../design/explorer-review/reference/light/50-otpinput.jpg)](../../../design/explorer-review/reference/light/50-otpinput.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Default.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [otp_input_story.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L147-L153)
- **Grouping.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [otp_input_story.rs:156](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L156-L169)
- **Custom size.** Open. Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [otp_input_story.rs:172](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L172-L178)
- **Disabled.** Open. Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [otp_input_story.rs:181](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L181-L187)
- **Panel controls.** Use the [detailed examples](../checks/04-acceptance/gallery.feature) for control states, order and outcomes. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L125)
