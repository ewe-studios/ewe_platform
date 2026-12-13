# Browse visual information

```gherkin
Feature: Browse visual information

  Scenario: I see the second image
    Given I view the first of three images
    When I choose Next
    Then I see the second image
    And I can return to the first image

  Scenario: I can read a description and continue browsing
    Given the next picture cannot load
    When I move to that picture
    Then I can read a description and continue browsing

  Scenario: Continue after an image fails
    Given I select the second image and it fails to load
    When I read its description and choose Next
    Then I see the third image
    And I can return to the first image
```

Run [these examples](../STORY.md) with each host and both delivery modes.
[Technical checks](../plans/01-outcome.md)
