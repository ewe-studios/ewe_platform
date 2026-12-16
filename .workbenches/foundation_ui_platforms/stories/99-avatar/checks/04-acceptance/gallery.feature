Feature: Avatar in the component gallery

  Scenario: Open Avatar
    Given I have the component gallery open
    When I open Avatar
    Then Image shows circular portraits 5518 and 28998859 in order with a 16 pixel gap
    And Fallback shows JL for Jason Lee, User and Building2 in order with 16 pixel gaps
    And Group shows overlapping portraits and a separate limited group

  Scenario: Read the limited group
    Given the group has eleven portraits with a limit of five
    When I read the limited group
    Then I see 5518, 28998859, 20092316, 22312482 and 150917089 in order and the final circle shows an ellipsis

  Scenario: Choose a smaller size
    Given the adjustable portraits use Medium
    When I choose Small
    Then image, fallback and grouped portraits shrink from 48 to 24 pixels
    And the fixed custom shape keeps its rounded square and the styled portrait retains its border and shadow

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
    And Image, Fallback and Group measure <pixels> pixels across and both custom portraits retain their fixed dimensions

    Examples:
      | size | pixels |
      | XSmall | 16 |
      | Small | 24 |
      | Medium | 48 |
      | Large | 80 |

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Avatar | Represent a person or organization with an image or fallback. |
      | Image | Use an image when one is available. |
      | Fallback | Show initials or an icon when no image is available. |
      | Group | Groups can limit visible avatars and show overflow. |
      | Custom shape | Set an explicit size and corner radius. |
      | Custom style | Add borders and shadows to the image. |

  Scenario: Compare the overlap at the starting edge
    Given both groups are visible
    When I compare the overlap at the starting edge
    Then the first portrait overlaps the next portrait at the same edge in both groups

  Scenario: Compare the complete Group block at Medium
    Given Avatar shows the original Kit portraits at Medium
    When I read both centered rows in Group
    Then the upper row has just the first three of six portraits and no overflow symbol
    And the lower row repeats them before the yellow portrait, the blue portrait and a separate circle containing ⋯
    And the portraits overlap their neighbors by three tenths of their diameter
    And each earlier portrait covers the leading edge of the following portrait
    And the ellipsis circle has a four pixel gap after the fifth portrait
    And the two rows have a 20 pixel gap
    And no initials row, numeric overflow or Toggle overflow button appears inside Group

  Scenario: Inspect the first settled Avatar view
    Given I start a fresh gallery at Medium with the light theme
    When I open Avatar without changing the theme or resizing the window
    Then the first settled view shows the two Image portraits and both custom portraits
    And all three upper and five lower Group positions show the original pictures
    And no portrait position shows a blank circle, a loading fill or replacement text

  Scenario: Compare the shadows on the two custom portraits
    Given both custom portraits appear at Medium in the light theme
    When I compare their lower edges
    Then only Custom style has a soft shadow below the continuous three-pixel border
    And the shadow fades to the white background without a hard second edge
