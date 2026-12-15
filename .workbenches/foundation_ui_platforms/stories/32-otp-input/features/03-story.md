# OtpInput · Gallery story

## Context

The Kit registers [OtpInputStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L116) for OtpInput. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: OtpInput Gallery story

  Rule: The user can compare editable and disabled codes

    Scenario: Compare editable and disabled codes
      Given the cursor is at the first group boundary and the disabled code holds a value
      When I type one digit into the grouped code
      Then the next group gains the digit and the disabled value stays fixed
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare editable and disabled codes | The next group gains the digit and the disabled value stays fixed. |

## Scope

Own the example setup and observation needed to compare editable and disabled codes. The base and themed features own reusable behavior.

## Laws

L1. The disabled example retains its initial digits.

## Invariants

I1. Group gaps never enter the code buffer.

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Default.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [otp_input_story.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L147-L153)
- **Grouping.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [otp_input_story.rs:156](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L156-L169)
- **Custom size.** Open. Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [otp_input_story.rs:172](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L172-L178)
- **Disabled.** Open. Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [otp_input_story.rs:181](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L181-L187)
- **Panel controls.** Open. Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L125)
