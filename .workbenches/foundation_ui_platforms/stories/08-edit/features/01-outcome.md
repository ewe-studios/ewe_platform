# Recover a message

```gherkin
Feature: Recover a message

  Scenario: I see one attached file
    Given I write a message and its attachment fails
    When I retry the attachment
    Then I see one attached file
    And my draft remains unchanged

  Scenario: the removed file stays absent
    Given I remove the attachment after a failure
    When I continue editing
    Then the removed file stays absent

  Scenario: Remove a file during a retry
    Given I retry a failed attachment
    When I remove it before the retry finishes
    Then the file stays absent when the retry finishes
    And I can still edit my draft
```

Run [these examples](../STORY.md) with each host and both delivery modes.
[Technical checks](../plans/01-outcome.md)
