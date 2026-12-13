# Find a row in a long list

```gherkin
Feature: Find a row in a long list

  Scenario: row 50 is selected
    Given I select row 50 in a long list
    When I scroll to the top and return to the selection
    Then row 50 is selected
    And my next move goes to row 51

  Scenario: I see an empty message and no selection
    Given the collection has no rows
    When I open the collection
    Then I see an empty message and no selection

  Scenario: Find the same item after a list change
    Given I select an item and scroll away
    When another item appears before it and I return to my selection
    Then I find the same selected item
    And I can move to the next item in the new order
```

Run [these examples](../STORY.md) with each host and both delivery modes.
[Technical checks](../plans/01-outcome.md)
