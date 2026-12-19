# Radio Group gallery example

<!-- shared-kit-start -->
## Kit reference for this shared example

Keep the vertical delivery choices separate from the horizontal billing choices. Store pickup remains unavailable.

[Related Kit page](../../08-radio/features/03-story.md) · [Page measurements](../../08-radio/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![radio group in the Kit gallery, 55-radio with light theme](../../../design/explorer-review/reference/light/55-radio.jpg)

### Independent delivery and billing choices

Both groups span 320 pixels. Delivery stacks the following three choices with 12-pixel gaps.
Put each smaller muted description below its label.

| Choice | Description | Initial state |
| --- | --- | --- |
| Standard delivery | Arrives in 3–5 business days. | Selected |
| Express delivery | Arrives the next business day. | Available |
| Store pickup | Unavailable for this order. | Disabled |

Billing cycle spreads Monthly, Yearly and Lifetime across one row. Yearly starts selected.
In the [Medium example](../../08-radio/features/03-story.md), the delivery circles measure 16 pixels.
Their centers sit at x 546 on y 265, 313 and 361. Billing centers sit at x 546, 674 and 790 on y 518.

[See the scenarios for An unavailable pickup option preserves the delivery choice](#scenario-reference-1).

<!-- shared-kit-end -->

## Context

The [RadioStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L121) panel contains the shared RadioGroup example. RadioGroup has no dedicated Kit panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

See the [related gallery story](../../08-radio/STORY.md).

## Scenarios

```gherkin
Feature: Radio Group gallery example

  Rule: Only the Delivery selection changes

    Scenario: Change the delivery selection
      Given the Delivery and Billing examples have selected options
      When I change the delivery selection
      Then only the Delivery selection changes
```

<a id="scenario-reference-1"></a>

### Kit reference – An unavailable pickup option preserves the delivery choice

```gherkin
Rule: An unavailable pickup option preserves the delivery choice
Scenario: Keep the delivery choice when pickup is unavailable
  Given I choose Express delivery
  And I change billing from Yearly to Lifetime
  When I press Store pickup
  Then Express delivery remains the only selected delivery
  And Lifetime remains the only selected billing choice
```

## Verbs (actions)

I change the delivery selection.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I change the delivery selection, only the Delivery selection changes.

## Invariants

Delivery and Billing retain separate values.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).
