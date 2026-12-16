Feature: Spinner in the component gallery

  Scenario: Open Spinner
    Given I have the component gallery open
    When I open Spinner
    Then Default, Color, Custom size, Icon and Easing appear in order
    And the default indicator rotates without displaying a completion percentage

  Scenario: Compare one rotation
    Given all spinner examples are visible
    When I compare one rotation
    Then Color shows a blue Loader followed by a green Loader
    And the 64 pixel Loader in Custom size rotates around its center
    And Easing shows three Loaders with linear, bouncing ease-in-out and quintic ease-out motion in order

  Scenario: Change the page size
    Given the fixed-size example is visible
    When I change the page size
    Then the adjustable spinners resize and Custom size remains 64 pixels across

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Displays an spinner showing the completion progress of a task. |
      | Default | An indeterminate loading indicator. |
      | Color | Use a color that suits the surrounding status. |
      | Custom size | A fixed pixel size is also supported. |
      | Icon | Replace the default spinner glyph. |
      | Easing | Customize the rotation timing curve. |

  Scenario: Compare both rotating shapes
    Given the Icon row is visible
    When I compare both rotating shapes
    Then both show LoaderCircle, first in the foreground color and then in cyan
    And the Default Loader has a different shape
