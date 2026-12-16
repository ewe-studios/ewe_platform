Feature: Clipboard in the component gallery

  Scenario: Open Clipboard
    Given I have the component gallery open
    When I open Clipboard
    Then Default offers Copy value and With Input shows https://github.com in an editable field
    And Default precedes With Input with a centered Copy value action and a centered 480 by 32 pixel field
    And both actions show Copy without a notification or a reset action

  Scenario: Choose Copy value
    Given the clipboard contains previous text
    When I choose Copy value
    Then pasting gives exactly “masked :false” and the notification reads “Copied value: masked :false”

  Scenario: Copy With Input
    Given the field contains https://github.com
    When I copy With Input
    Then pasting gives exactly https://github.com and the notification reads “Copied value: https://github.com”

  Scenario: Copy the edited value
    Given the field now contains “Résumé 42”
    When I copy the edited value
    Then pasting gives exactly Résumé 42 without the earlier address
    And the notification reads “Copied value: Résumé 42”

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Copy text or generated values to the clipboard. |
      | Default | Copies a value supplied by the application. |
      | With Input | Copies the field's current value. |

  Scenario: Activate Copy value with the keyboard
    Given the default and input buttons show copy symbols
    When I activate Copy value with the keyboard
    Then only the default copy symbol becomes a check for two seconds

  Scenario: Activate the Copy suffix
    Given the input holds Résumé 42
    When I activate the Copy suffix
    Then the clipboard reads Résumé 42 and only the suffix becomes a check

  Scenario: Activate Copy again immediately
    Given the input check still shows after copying Résumé 42 and the field now reads Revised
    When I activate Copy again immediately
    Then the clipboard retains Résumé 42 without a second notification

  Scenario: Copy Revised after the check disappears
    Given the copy symbol returns two seconds after the first copy
    When I copy Revised after the check disappears
    Then the clipboard now reads Revised and the check returns

  Scenario: Copy the empty field
    Given the field is empty and ready to copy
    When I copy the empty field
    Then pasting produces no characters and the default value stays unchanged

  Scenario: Copy the padded text
    Given the input contains two spaces before and after Résumé 42
    When I copy the padded text
    Then the clipboard retains both leading and trailing spaces
