# Stop at the upper limit

The [catalog example](../../../../checks/explorer-coverage/03-forms.md#numberinput) defines this outcome.

```gherkin
Feature: Keep a number within its range
  Scenario: The value stays at the upper limit
    Given the value reaches the upper limit
    When I try to increase it again
    Then the value stays at the upper limit
```

[NumberInput story](../STORY.md)
