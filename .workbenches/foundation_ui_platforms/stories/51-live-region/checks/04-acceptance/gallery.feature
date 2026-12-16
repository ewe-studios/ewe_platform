Feature: LiveRegion in the component gallery

  Scenario: Open LiveRegion
    Given I have the component gallery open
    When I open LiveRegion
    Then Polite and Assertive appear in order with Save and Fail Save
    And the initial status reads Not saved
    And each outlined frame centers one text button and its region
    And neither icons nor Reset appear

  Scenario: Activate Save
    Given a screen reader is speaking and Save has focus
    When I activate Save
    Then the status reads Saved 1 time and focus stays on Save
    And the announcement waits for the current speech to finish

  Scenario: Activate Save a second time
    Given Save has succeeded once
    When I activate Save a second time
    Then the status and spoken message both read Saved 2 times without a duplicate announcement

  Scenario: Activate Fail Save
    Given the reader is speaking and Fail Save has focus
    When I activate Fail Save
    Then Could not save: disk full interrupts current speech without moving focus
    And the count stays unchanged and the reader announces the error only once

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Announce status changes to screen readers without moving focus. |
      | Polite | Focus stays on the button; the status is announced after current speech. |
      | Assertive | Interrupts current speech. Reserve for errors that block the task. |

  Scenario: Read the initial error region
    Given both regions have just opened
    When I read the initial error region
    Then no disk error appears before a failure

  Scenario: Activate Fail Save with the keyboard
    Given the polite region shows Saved 2 times
    When I activate Fail Save with the keyboard
    Then the error reads Could not save: disk full and focus stays on Fail Save
    And the polite region still shows Saved 2 times
    And I hear the disk error once without another count announcement

  Scenario: Activate Save with the pointer
    Given an error is visible and the save count is one
    When I activate Save with the pointer
    Then Saved 2 times appears and the disk error clears

  Scenario: Recover from a failure before the first save
    Given the status reads Not saved and the error reads Could not save: disk full
    When I activate Save
    Then the status reads Saved 1 time and the error disappears
