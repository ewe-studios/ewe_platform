# Return to my workspace

```gherkin
Feature: Return to my workspace

  Scenario: I see my notes again
    Given I work in the Notes tab
    When I open Photos and return to Notes
    Then I see my notes again
    And focus returns to the control I used

  Scenario: I see the same Notes tab once
    Given I open more tabs than fit on screen
    When I select Notes from the remaining tabs
    Then I see the same Notes tab once

  Scenario: Keep the selected tab in a narrow window
    Given I select Notes
    When I narrow the window until Notes moves into the tab menu
    Then Notes stays selected
    And I can reach the selected tab from the menu
```

Run [these examples](../STORY.md) with each host and both delivery modes.
[Technical checks](../plans/01-outcome.md)
