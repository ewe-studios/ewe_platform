# Radio gallery example

## Context

The Kit gallery registers [RadioStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L121) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Radio gallery example

  Rule: The current delivery selection stays selected

    Scenario: Activate Store pickup
      Given the delivery sample is open
      When I activate Store pickup
      Then the current delivery selection stays selected
```

## Verbs (actions)

I activate Store pickup.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I activate Store pickup, the current delivery selection stays selected.

## Invariants

Store pickup cannot replace the current choice while it is disabled.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Delivery and Billing cycle | A contrasting Check appears inside the filled primary circle before Standard delivery and Yearly. Selecting another enabled label moves only that group’s Check. Store pickup stays faint. |

### Light · Delivery, Billing cycle

[![Light · Delivery, Billing cycle](../../../design/explorer-review/reference/light/55-radio.jpg)](../../../design/explorer-review/reference/light/55-radio.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Delivery.** uses three vertical choices. The descriptions explain delivery times and pickup availability. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L68-L118)
- **Billing cycle.** uses three horizontal choices. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L121-L141)
