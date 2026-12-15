# Radio Group gallery example

## Context

The [RadioStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L121) panel contains the shared RadioGroup example. RadioGroup has no dedicated Kit panel.

[Source evidence](../research/01-source.md)

[Kit capture, light 55-radio](../../../design/explorer-review/reference/light/55-radio.jpg)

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
