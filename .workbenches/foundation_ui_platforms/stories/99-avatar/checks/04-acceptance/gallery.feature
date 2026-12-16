Feature: Avatar in the component gallery

  Scenario: Open Avatar
    Given I have the component gallery open
    When I open Avatar
    Then Image shows two distinct circular portraits in order
    And Fallback shows JL for Jason Lee, a person icon and a building icon
    And Group shows overlapping portraits and a separate limited group

  Scenario: Read the limited group
    Given the group has eleven portraits with a limit of five
    When I read the limited group
    Then the first five portraits keep their order and the final circle shows an ellipsis

  Scenario: Choose a smaller size
    Given the adjustable portraits use Medium
    When I choose a smaller size
    Then image, fallback and grouped portraits shrink consistently
    And the fixed custom shape keeps its rounded square and the styled portrait retains its border and shadow

  Scenario: Compare both portrait groups
    Given the first group is visible
    When I compare both portrait groups
    Then the upper row displays only the first three of its six portraits
    And the lower row repeats those three portraits followed by portraits four and five and one ellipsis

  Scenario: Inspect Custom shape
    Given the size menu is set to Large
    When I inspect Custom shape
    Then the first Image portrait inside Custom shape occupies a 100 pixel square with a 20 pixel corner radius

  Scenario: Inspect Custom style
    Given the size menu is set to XSmall
    When I inspect Custom style
    Then Custom style keeps the third portrait 100 pixels across with a three-pixel border and a small shadow

  Scenario Outline: Set the sample size to <size>
    Given Size offers XSmall, Small, Medium and Large in order with Medium initially checked
    When I choose <size>
    Then the toolbar reads Size: <size> and only that size is checked
    And Image, Fallback and Group use that size and both custom portraits retain their fixed dimensions

    Examples:
      | size |
      | XSmall |
      | Small |
      | Medium |
      | Large |

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Represent a person or organization with an image or fallback. |
      | Image | Use an image when one is available. |
      | Fallback | Show initials or an icon when no image is available. |
      | Group | Groups can limit visible avatars and show overflow. |
      | Custom shape | Set an explicit size and corner radius. |
      | Custom style | Add borders and shadows to the image. |

  Scenario: Compare the overlap at the starting edge
    Given both groups are visible
    When I compare the overlap at the starting edge
    Then the first portrait overlaps the next portrait at the same edge in both groups

  Scenario Outline: Measure <size> portraits
    Given the three adjustable sections are visible
    When I choose <size> in the size menu
    Then the adjustable portrait diameter is <pixels> pixels
    And both custom examples remain 100 pixels across

    Examples:
      | size | pixels |
      | XSmall | 16 |
      | Small | 24 |
      | Medium | 48 |
      | Large | 80 |

  Scenario: Compare the complete Group block at Medium
    Given Avatar shows the original Kit portraits at Medium
    When I read both centered rows in Group
    Then the upper row has just the first three portraits and no overflow symbol
    And the lower row repeats them before the yellow portrait, the blue portrait and a separate circle containing ⋯
    And the portraits overlap their neighbors by three tenths of their diameter
    And each earlier portrait covers the leading edge of the following portrait
    And the ellipsis circle has a small gap after the fifth portrait
    And no initials row, numeric overflow or Toggle overflow button appears inside Group
