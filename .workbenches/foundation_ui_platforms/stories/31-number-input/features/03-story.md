# NumberInput · Gallery story

## Context

The Kit registers [NumberInputStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L115) for NumberInput. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: NumberInput Gallery story

  Rule: The user can exercise the range example

    Scenario: Exercise the range example
      Given the Range field is at its upper bound of 10
      When I click its increment control
      Then the field stays at 10 and emits no value change
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Exercise the range example | The field stays at 10 and emits no value change. |

## Scope

Own the example setup and observation needed to exercise the range example. The base and themed features own reusable behavior.

## Laws

L1. A disabled increment does not make decrement unavailable.

## Invariants

I1. A rejected step emits no value change.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| All number fields | Minus sits to the left and Plus to the right of the centered number. Both fade in Disabled. At 10 in Range only Plus fades. |
| Suffix | An extra-small Info button sits immediately before Plus beside Unsized Integer. |

### Light · Default, Disabled, Suffix, Range, Number format, Custom style

[![Light · Default, Disabled, Suffix, Range, Number format, Custom style](../../../design/explorer-review/reference/light/49-numberinput.jpg)](../../../design/explorer-review/reference/light/49-numberinput.jpg)

<!-- end Kit sections -->

## Verification

Run the cases in the detail view. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Use the [measured visual checks](../checks/04-acceptance/visuals.md) and [15 scenarios](../checks/04-acceptance/gallery.feature).
The independent preview does not add a Quantity section to this story.

- **Default.** Type 8. Check 9 after Plus and 7 after Minus from 8. Keep the last valid integer during incomplete edits.
- **Disabled.** Reject focus, typing 42, invocation and both clicks. Keep 100.
- **Suffix.** Show Unsized Integer. Reject letters. Keep 25 after Info with no popup. Stop at zero.
- **Range.** At 10 reject Plus. At 9 enable both. From 1 reach zero and reject Minus.
- **Number format.** Expose 1,234.56 to assistive technology. After Plus expose 1,334.56. Preserve two decimal places.
- **Custom style.** Step from 0.9 through 1.0 to 1.5 and back. Check both step sizes.

All comparisons remain open during the product pause.
