Feature: RevealTabFocus in the component gallery

  Scenario: Open Reveal Tab Focus
    Given I have the component gallery open
    When I open Reveal Tab Focus
    Then Fields 1 through 4 precede the inner scrolling form
    And Fields 5 through 10 are inside it and Fields 11 through 14 follow
    And each empty field shows its numbered placeholder from Value 1 through Value 14
    And no extra section, field, reset button or icon appears

  Scenario: Press Tab
    Given Field 4 has focus and the outer viewport clips Field 5
    When I press Tab
    Then Field 5 receives focus and its label and Value 5 placeholder are visible

  Scenario: Press Tab within the form
    Given Field 9 has focus near the bottom of the inner area
    When I press Tab within the form
    Then Field 10 receives focus and comes fully into view with the Value 10 placeholder

  Scenario: Press Tab out of the form
    Given Field 10 has focus
    When I press Tab out of the form
    Then Field 11 receives focus and becomes fully visible in the outer area

  Scenario: Press Shift and Tab
    Given Field 11 has focus and the inner form shows its first row
    When I press Shift and Tab
    Then Field 10 regains focus and the inner area reveals it

  Scenario: Move backward with Shift and Tab
    Given Field 5 has focus
    When I move backward with Shift and Tab
    Then Field 4 receives focus and the first four numbered placeholders stay visible

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Reveal Tab Focus | Scroll areas keep the focused control in view during keyboard navigation. |
      | Nested scroll areas | Click Field 1, then press Tab or Shift+Tab. Fields 5–10 scroll inside the form. |

  Scenario: Type Draft in Field 10
    Given Field 10 shows Value 10
    When I type Draft in Field 10
    Then Draft replaces the placeholder without a Value 10 prefix
    And all other fields remain empty

  Scenario Outline: Return to a draft after scrolling away — Field <current> to Field <next>
    Given only Field 10 contains Draft
    And I previously moved back from Field 10 to Field 4 with Shift+Tab
    And Field <current> now has focus on the return path
    When I press Tab once
    Then Field <next> receives focus
    And both scroll areas fully expose its label and input
    And the input shows <display>
    And only Field 10 contains Draft and all other fields remain empty

    Examples:
      | current | next | display |
      | 4       | 5    | Value 5 |
      | 5       | 6    | Value 6 |
      | 6       | 7    | Value 7 |
      | 7       | 8    | Value 8 |
      | 8       | 9    | Value 9 |
      | 9       | 10   | Draft   |

  Scenario: Inspect the initial scroll position
    Given the gallery uses the reference window size
    When I open Reveal Tab Focus at the initial scroll position
    Then Fields 1 through 4 and the start of the inner form are visible
    And Field 5 starts the 112 pixel high inner window
    And the field labels align in one column beside the inputs

  Scenario: Scroll only the inner form
    Given the whole inner window is visible with Field 5 at its top
    When I scroll the inner form down to Field 10
    Then Field 10 is visible and the inner window stays in the same position on the page
