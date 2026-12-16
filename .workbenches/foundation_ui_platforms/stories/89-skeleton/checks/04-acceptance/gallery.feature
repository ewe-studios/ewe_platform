Feature: Skeleton in the component gallery

  Scenario: Open Skeleton
    Given I have the component gallery open
    When I open Skeleton
    Then Text shows a circular avatar placeholder next to text bars of different widths
    And Card shows a larger media rectangle with text placeholders below
    And each example measures 360 pixels wide when space permits
    And the first text bar fills its column and the next spans two thirds

  Scenario: Observe one animation cycle
    Given the examples are loading
    When I observe one animation cycle
    Then the placeholder shapes keep their sizes and positions as the loading treatment changes

  Scenario: Read Card
    Given the window is narrow
    When I read Card
    Then the media and text bars stay within the card without covering Text

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Use to show a placeholder while content is loading. |
      | Text | Represents an avatar and text while profile content loads. |
      | Card | Combines media and text placeholders in a content card. |

  Scenario: Compare its three shapes
    Given the Card section is visible
    When I compare its three shapes
    Then a full-width image block measures 180 pixels high
    And a full-width bar appears above a 200-pixel bar below the image
    And the card remains a loading example without changing into a profile
