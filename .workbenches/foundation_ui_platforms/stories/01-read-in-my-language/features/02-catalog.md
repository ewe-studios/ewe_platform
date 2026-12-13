# Read a translated message

```gherkin
Feature: Read the right words in my language

  Scenario: Read a count in its natural order
    Given I view the second of five photos
    When I choose Japanese
    Then the photo counter reads "5枚中2枚目"
    And the second photo stays selected

  Scenario: Keep a personal name intact
    Given my file name contains braces
    When I change the language
    Then the message uses the new language
    And my file name keeps every character

  Scenario: Continue when a translation is unavailable
    Given the File command has a French translation
    And the photo counter has no French translation
    When I choose French
    Then I see Fichier
    And I see the original photo counter with the correct numbers
```

[Technical plan](../plans/02-catalog.md)
