# Radio gallery example

## Context

The Kit gallery registers [RadioStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L121) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Radio gallery example

  Rule: Each group keeps one independent choice at every size

    Scenario: Open Radio
      Given I have the component gallery open
      When I open Radio
      Then one size menu shows "Size: Medium"
      And Delivery shows exactly these choices vertically
        | Choice | Note | State |
        | Standard delivery | Arrives in 3–5 business days. | checked |
        | Express delivery | Arrives the next business day. | clear |
        | Store pickup | Unavailable for this order. | disabled and clear |
      And Billing cycle shows Monthly, Yearly and Lifetime horizontally with Yearly selected

    Scenario: Choose Express delivery
      Given Standard delivery and Yearly are selected
      When I choose Express delivery
      Then Express alone becomes selected and Yearly stays current

    Scenario: Choose Store pickup
      Given Express delivery and Yearly are selected
      When I choose Store pickup
      Then Express delivery and Yearly remain selected and pickup stays disabled and clear

    Scenario: Choose Lifetime
      Given Standard delivery and Yearly are selected
      When I choose Lifetime
      Then Lifetime alone is checked in Billing cycle and Standard delivery stays selected

    Scenario: Choose XSmall from Medium
      Given Express delivery and Monthly are the only checked choices
      And all six circles measure 16 pixels across
      And the open size menu lists XSmall, Small, Medium and Large with only Medium marked
      When I choose XSmall
      Then the menu closes and the button reads "Size: XSmall"
      And all six circles measure 12 pixels across
      And Express delivery and Monthly remain the only checked choices
      And Standard delivery shows “Arrives in 3–5 business days.”
      And Express delivery shows “Arrives the next business day.”
      And Store pickup stays disabled and clear with “Unavailable for this order.”

    Scenario: Choose Small from XSmall
      Given Express delivery and Monthly are the only checked choices
      And all six circles measure 12 pixels across
      And the open size menu lists XSmall, Small, Medium and Large with only XSmall marked
      When I choose Small
      Then the menu closes and the button reads "Size: Small"
      And all six circles measure 14 pixels across
      And Express delivery and Monthly remain the only checked choices
      And Standard delivery shows “Arrives in 3–5 business days.”
      And Express delivery shows “Arrives the next business day.”
      And Store pickup stays disabled and clear with “Unavailable for this order.”

    Scenario: Choose Medium from Small
      Given Express delivery and Monthly are the only checked choices
      And all six circles measure 14 pixels across
      And the open size menu lists XSmall, Small, Medium and Large with only Small marked
      When I choose Medium
      Then the menu closes and the button reads "Size: Medium"
      And all six circles measure 16 pixels across
      And Express delivery and Monthly remain the only checked choices
      And Standard delivery shows “Arrives in 3–5 business days.”
      And Express delivery shows “Arrives the next business day.”
      And Store pickup stays disabled and clear with “Unavailable for this order.”

    Scenario: Choose Large from Medium
      Given Express delivery and Monthly are the only checked choices
      And all six circles measure 16 pixels across
      And the open size menu lists XSmall, Small, Medium and Large with only Medium marked
      When I choose Large
      Then the menu closes and the button reads "Size: Large"
      And all six circles measure 18 pixels across
      And Express delivery and Monthly remain the only checked choices
      And Standard delivery shows “Arrives in 3–5 business days.”
      And Express delivery shows “Arrives the next business day.”
      And Store pickup stays disabled and clear with “Unavailable for this order.”

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Radio | Choose one option from a set. |
        | Delivery | Choose one option from a clearly described set. |
        | Billing cycle | Horizontal groups work for short, related choices. |
```

## Verbs (actions)

I open Radio, read the descriptions, select delivery and billing choices, try Store pickup and change size.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

An enabled choice replaces only its group’s selection. Changing size keeps both selections.

## Invariants

Store pickup cannot replace the current choice while it is disabled.

## Kit sections and images

[Measured section anchors, sizes and negative checks](../checks/04-acceptance/visuals.md)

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
