Feature: Separator in the component gallery

  Scenario: Open Separator
    Given I have the component gallery open
    When I open Separator
    Then Horizontal shows plain and labeled solid and dashed rules
    And With Label and Dashed With Label interrupt their own lines at the center

  Scenario: Read the action row
    Given Vertical is visible
    When I read the action row
    Then the solid and dashed lines stand vertically between the values without covering the text

  Scenario: Read the compact example
    Given In Context is visible
    When I read the compact example
    Then Hello GPUI Component sits above the horizontal rule
    And Docs, GitHub and Source appear beneath it with vertical separation

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A separator that can be either vertical or horizontal. |
      | Horizontal | Separates stacked content, with optional labels and dashed rules. |
      | Vertical | Separates actions or values arranged in a row. |
      | In Context | Horizontal and vertical rules can structure compact content. |

  Scenario: Read the four rules in each example
    Given Horizontal and Vertical are open
    When I compare their rules in display order
    Then each example starts with an unlabeled solid rule and a labeled solid rule
    And an unlabeled dashed rule and a labeled dashed rule follow
    And Vertical labels read Solid and Dashed

  Scenario: Read the supporting sentence
    Given In Context is visible
    When I read the muted text above the horizontal rule
    Then the sentence matches this text
      | Description |
      | GPUI Component is a Rust GUI components for building fantastic cross-platform desktop application by using GPUI. |
