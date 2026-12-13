# Correct a value

```gherkin
Feature: Correct a value

  Scenario: I see which quantity I can use
    Given I enter my name and a quantity above the allowed range
    When I submit my order
    Then I see which quantity I can use
    And my name stays in the form

  Scenario: my order uses the corrected quantity once
    Given I see the quantity error
    When I enter a valid quantity and submit again
    Then my order uses the corrected quantity once

  Scenario: Correct a number with trailing text
    Given I enter my name and a quantity with extra letters
    When I submit the form
    Then the quantity error identifies the field
    And both entries stay available for correction
```

Run [these examples](../STORY.md) with each host and both delivery modes.
[Technical checks](../plans/01-outcome.md)
