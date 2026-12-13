# Dismiss a dialog

```gherkin
Feature: Dismiss a dialog

  Scenario: my draft stays unchanged
    Given I type a draft and open a dialog
    When I cancel the dialog
    Then my draft stays unchanged
    And focus returns to the command that opened the dialog

  Scenario: I hear the cancellation once and can continue
    Given I cancel a task in progress
    When the cancellation completes
    Then I hear the cancellation once and can continue

  Scenario: Keep my place during an announcement
    Given I open a dialog while a task runs
    When the task finishes and I dismiss the dialog
    Then I return to the command that opened it
    And my draft stays unchanged
```

Run [these examples](../STORY.md) with each host and both delivery modes.
[Technical checks](../plans/01-outcome.md)
