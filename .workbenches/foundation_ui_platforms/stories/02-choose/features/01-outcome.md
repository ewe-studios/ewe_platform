# Change a setting

```gherkin
Feature: Change a setting

  Scenario: Product updates is on
    Given Product updates is off
    When I turn on Product updates
    Then Product updates is on
    And I hear its new state once

  Scenario: Product updates stays off
    Given Product updates is locked and off
    When I try to turn it on
    Then Product updates stays off

  Scenario: Turn on updates with assistive input
    Given Product updates is off
    When I activate the switch with my screen reader
    Then the switch announces the on state once
    And I can still reach the switch
```

Run [these examples](../STORY.md) with each host and both delivery modes.
[Technical checks](../plans/01-outcome.md)
