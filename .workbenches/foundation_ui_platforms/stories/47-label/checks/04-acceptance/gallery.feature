Feature: Label in the component gallery

  Background:
    Given I use the English gallery in Local or signed Server mode

  Scenario: Open Label
    Given I have the component gallery open
    When I open Label
    Then Account details, Company address with Optional and Workspace owner with Administrator show separate text levels
    And Highlighting, Layout and Masked follow in order without extra sections

  Scenario: Search for 中文
    Given the labels are visible
    When I search for 中文
    Then the middle two characters of AAA中文BB receive the highlight and the surrounding letters remain readable

  Scenario: Search for system
    Given Prefix Match is enabled
    When I search for system
    Then the middle word in Design system documentation does not receive a prefix highlight

  Scenario: Compare alignment
    Given the layout samples are visible
    When I compare alignment
    Then Start aligned, Center aligned and End aligned occupy their named positions
    And the 220 pixel label wraps after "Long labels wrap cleanly"
    And the next line reads "inside constrained layouts."

  Scenario: Reveal the balance
    Given Available balance is concealed
    When I press EyeOff beside the balance
    Then the number reads $9,182.10 without moving the label

  Scenario: Mask the balance
    Given the balance is visible
    When I press Eye beside the balance
    Then nine bullets replace the amount and EyeOff replaces Eye
    And the accessible names omit all three private values

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Display concise text with hierarchy, highlighting, and masking. |
      | Default | Present primary text with optional supporting context. |
      | Highlighting | Find matching text across Latin and CJK content. |
      | Layout | Labels support alignment and natural wrapping. |
      | Masked | Reveal or conceal sensitive values in place. |

  Scenario: Read the initial masking and matching controls
    Given the query is empty
    When I open Options above the empty Search labels field
    Then Prefix Match and Mask are clear and Available balance shows $9,182.10

  Scenario: Search for system as a substring
    Given Prefix Match is clear
    When I search for system as a substring
    Then only system in Design system documentation gains emphasis

  Scenario: Enable Prefix Match
    Given the search contains system
    When I enable Prefix Match
    Then the query remains system and the middle match disappears

  Scenario: Search for Design
    Given Prefix Match is enabled
    When I search for Design
    Then the first word of Design system documentation gains emphasis

  Scenario: Choose Mask by the search field
    Given the balance and both labels are visible with 中文 highlighted
    When I choose Mask by the search field
    Then the balance and both examples conceal their values together
    And the eye beside the balance gains a slash
    And the highlighted range disappears while the query stays 中文

  Scenario: Choose the balance eye
    Given both labels and the balance are concealed
    When I choose the balance eye
    Then both labels and $9,182.10 return together
    And the eye beside the balance loses its slash
