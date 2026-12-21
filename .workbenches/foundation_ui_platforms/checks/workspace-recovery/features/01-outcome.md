# Return to my workspace

[Story](../STORY.md) · [Retired examples](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/features/01-outcome.md) · [Technical plan](../plans/01-outcome.md)

The three examples below preserve the retired wording. The registration map separates existing checks from missing proof.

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

## Scenario 1

![Return to Notes](../assets/corrections-2026-12-15-640x760-light-workspace-return.png)

## Scenario 2

![Open an overflow tab](../assets/foundation-1320x1000-light-workspace-overflow.png)

## Scenario 3

![Wide workspace](../assets/foundation-1320x1000-light-workspace-narrow.png)
![Narrow workspace](../assets/foundation-640x760-light-workspace-narrow.png)

The old feature covers each host in both delivery modes.
[Mapped desktop checks](../registrations.tsv) cover Local and in-process Server registrations only.
