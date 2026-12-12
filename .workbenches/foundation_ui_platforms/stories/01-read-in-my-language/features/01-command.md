# Change the language of a command

```gherkin
Feature: Read commands in my language

  Scenario: Change language while working
    Given I see the File command and a file named File
    And the File command has focus
    When I change the language to French
    Then I see Fichier on the command
    And my screen reader names the command Fichier
    And the command keeps focus
    And my file name stays File
    When I activate Fichier
    Then the file menu opens once

  Scenario: Read a command without a translation
    Given the File command has no French translation
    When I choose French
    Then I can read and use the File command

  Scenario: Continue after an update
    Given I use French and see Fichier in the menu
    When the application updates my file list
    Then the command still reads Fichier
    And my file name stays File

  Scenario: Keep my place when the language changes
    Given I see a file list and the File command
    When I change to French while my file list changes
    Then I see Fichier even outside the file list
    And the file named File keeps its name
```
