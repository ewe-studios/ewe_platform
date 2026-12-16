Feature: Kbd in the component gallery
  Background:
    Given I browse the English light gallery in Local or signed Server mode

  Scenario: Open Kbd
    When I open Kbd
    Then Default, Outlined and Label show exactly eight, three and four hints respectively
    And each centered group follows its description and precedes the next heading
    And no separate icon, toolbar, size selector or command appears

  Scenario: Compare Outlined and Label
    Given I open Kbd on a Mac
    When I compare Outlined and Label
    Then Outlined shows only ⇧⌘P, ⌃⌘T and ⏎ in that order with borders
    And Label shows Esc, ⌘1–9, ↑↓ and Enter / Tab in that order
    And only Enter / Tab has an outline in Label

  Scenario: Compare the visible headings and descriptions
    Given I open Kbd
    When I read down the left edge of the page
    Then each heading precedes this description
      | Heading | Description |
      | Kbd | A tag style to display keyboard shortcuts |
      | Default | Displays single keys and multi-key shortcuts. |
      | Outlined | An outlined treatment adds emphasis on dense surfaces. |
      | Label | Shows text that is not a single keystroke, such as a range or a choice of keys. |

  Scenario: Read the eight key hints in order
    Given I open Kbd on a Mac
    When I read Default from left to right
    Then ⇧⌘P, ⌃⌘T, ⌘- and ⌘+ appear first
    And ⎋, ⌫, / and ⏎ follow
    And none has a border
