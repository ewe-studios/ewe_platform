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

Use the [visual checks for each section](../checks/04-acceptance/visuals.md) with the [21 scenarios](../checks/04-acceptance/gallery.feature).

- Default starts empty in two triples. Complete 012345 and check “Value: 012345”. Backspace preserves this report.
- Grouping shows 123456 in one row and 012345 in three pairs. Edit only the second row.
- Custom size shows 6543 in four 55-pixel cells. Keep their size when Medium changes to Large.
- Disabled shows 123456 in two triples. Check 123456 separately after reveal, first-cell click, Backspace and digit entry.
- Options toggles Masked across all rows. Size changes the four standard rows together.
