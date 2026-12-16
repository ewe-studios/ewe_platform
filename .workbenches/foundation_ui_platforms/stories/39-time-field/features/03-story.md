# TimeField · Gallery story

## Context

The Kit registers [TimeFieldStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L146) for TimeField. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: TimeField Gallery story

  Rule: The user can compare seconds and disabled input

    Scenario: Compare seconds and disabled input
      Given With seconds shows 09:30:00 and Disabled is visible
      When I increment the seconds segment
      Then With seconds shows 09:30:01 and Disabled stays at 09:30
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare seconds and disabled input | With seconds shows 09:30:01 and Disabled stays at 09:30. |

## Scope

Own the example setup and observation needed to compare seconds and disabled input. The base and themed features own reusable behavior.

## Laws

L1. The disabled example keeps its own value.

## Invariants

I1. A focus move preserves the time value.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Time fields | Colons separate segments. The 12-hour clock ends in AM in the capture. Disabled fades and Invalid has a red border. No clock or calendar symbol appears in the fields. |

### Light · Default, With seconds, 12-hour clock, Disabled, Invalid

[![Light · Default, With seconds, 12-hour clock, Disabled, Invalid](../../../design/explorer-review/reference/light/79-timefield.jpg)](../../../design/explorer-review/reference/light/79-timefield.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Use the [section measurements and image links](../checks/04-acceptance/visuals.md) for each row.
Run the [19 gallery examples](../checks/04-acceptance/gallery.feature) in both modes.

- **Default.** Edit minutes with Up and Down. Type 14 in hours. Only this field updates the report.
- **With seconds.** Type 45 or step from 00 to 01. Preserve the other four times.
- **12-hour clock.** Type p then a in the period. Keep 09:30 throughout.
- **Disabled.** Reject focus and a pointer attempt followed by Up. Keep 09:30 and emit no change.
- **Invalid.** Start with a red border. Keep the border when minutes change to 31.
- **Panel controls.** Apply XSmall, Small, Medium and Large to all fields. Retain each edit.

## Glossary

AM means before noon. PM means after noon. XSmall means extra small.
