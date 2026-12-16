Feature: Kbd in the component gallery

  Scenario: Open Kbd
    Given I have the component gallery open
    When I open Kbd
    Then Default shows individual keys and combinations including Command plus, Escape, Backspace, slash and Enter
    And Outlined adds borders around the shortcut keys
    And Label shows Esc, ⌘1–9, ↑↓ and Enter / Tab exactly

  Scenario: Compare Outlined and Label
    Given the shortcut examples are visible
    When I compare Outlined and Label
    Then only the first two chords and Enter repeat in Outlined
    And only Enter / Tab has an outline in Label and no size selector appears

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A tag style to display keyboard shortcuts |
      | Default | Displays single keys and multi-key shortcuts. |
      | Outlined | An outlined treatment adds emphasis on dense surfaces. |
      | Label | Shows text that is not a single keystroke, such as a range or a choice of keys. |

  Scenario: Read the eight key hints in order
    Given Default is visible on a Mac
    When I read the eight key hints in order
    Then Command Shift P, Command Control T, Command minus and Command plus appear first
    And Escape, Backspace, slash and Enter follow
