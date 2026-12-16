Feature: Spinner in the component gallery

  Scenario: Open Spinner
    Given I have the component gallery open
    When I open Spinner
    Then Default, Color, Custom size, Icon and Easing appear in order
    And the default indicator rotates without displaying a completion percentage

  Scenario: Compare one rotation
    Given all spinner examples are visible
    When I compare one rotation
    Then the colored spinners keep distinct colors, the custom glyph rotates around its center and the easing examples vary their speed

  Scenario: Change the page size
    Given the fixed-size example is visible
    When I change the page size
    Then the adjustable spinners resize and the fixed example keeps its dimensions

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
    Then both show LoaderCircle with different colors
    And the Default Loader has a different shape
