Feature: Separator in the component gallery
  Rule: Each delivery mode shows the same static examples in English
    Scenario: Open Separator
      Given Components is open locally or through the in-process server
      And the search field contains "separator"
      And the filtered list shows Separator with its detail closed
      When I open the Separator result
      Then the detail title reads Separator
      And I see exactly Horizontal, Vertical and In Context in that order
      And the examples have no icons, buttons or result messages

    Scenario: Read the vertical row
      Given the Separator detail is open
      When I inspect Vertical from left to right
      Then four rules share a height of 100 logical pixels
      And Solid and Dashed read horizontally at the centers of the second and fourth rules

    Scenario: Read the compact example
      Given the Separator detail is open
      When I read In Context
      Then Hello GPUI Component and its sentence precede a solid horizontal rule
      And two dashed vertical rules divide Docs, GitHub and Source in that order
      And none of these values takes focus or opens a link
      And the compact rules use the same pale border color in the light theme

    Scenario: Compare the visible headings and descriptions
      Given the Separator detail is open
      When I read each heading and the line below it
      Then I see these pairs in order
        | Heading | Description |
        | Separator | A separator that can be either vertical or horizontal. |
        | Horizontal | Separates stacked content, with optional labels and dashed rules. |
        | Vertical | Separates actions or values arranged in a row. |
        | In Context | Horizontal and vertical rules can structure compact content. |

    Scenario: Read the four rules in each example
      Given the Separator detail is open
      When I compare Horizontal from top to bottom and Vertical from left to right
      Then each group shows a plain solid, labeled solid, plain dashed and labeled dashed rule
      And the horizontal rules span 520 logical pixels
      And With Label and Dashed With Label interrupt only the second and fourth horizontal rules
      And each dash spans four logical pixels before a gap of two
      And solid lines and dashes appear pale gray against the white surface in the light theme

    Scenario: Read the supporting sentence
      Given the Separator detail is open
      When I read the smaller muted line under Hello GPUI Component
      Then I see this complete sentence
        | Description |
        | GPUI Component is a Rust GUI components for building fantastic cross-platform desktop application by using GPUI. |
