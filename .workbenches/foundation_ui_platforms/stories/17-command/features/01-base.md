# Command behavior

## Context

The base control specifies the Command result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

## Scenarios

```gherkin
Feature: Command behavior

  Rule: The application receives no command action

    Scenario: Try to confirm Calculator
      Given the query calc matches disabled Calculator
      When I attempt to confirm Calculator
      Then the application receives no command action
```

## Verbs (actions)

I attempt to confirm Calculator.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I attempt to confirm Calculator, the application receives no command action.

## Invariants

Disabled rows emit no command action.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).

## Further examples

```gherkin
Feature: Keep the original command index
  Rule: Only enabled commands can replace the last result
    Scenario: Match an alternate name
      Given Suggestions contains Calendar, Search Emoji and disabled Calculator
      When I filter by smile and confirm Search Emoji
      Then the application receives section 0, row 1

    Scenario: Reject a disabled match
      Given the previous result is section 0, row 1
      When I filter by calc and press Enter
      Then the result stays section 0, row 1
```
