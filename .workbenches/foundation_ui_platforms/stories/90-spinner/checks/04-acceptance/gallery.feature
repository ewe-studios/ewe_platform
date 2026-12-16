Feature: Spinner in the component gallery

  Rule: Each mode shows the same nine indeterminate symbols

  Scenario: Open Spinner
    Given I have the component gallery open
    When I open Spinner
    Then Default, Color, Custom size, Icon and Easing appear in order
    And the rows contain exactly 1, 2, 1, 2 and 3 symbols respectively
    And Size: Medium is selected without Start, Finish or Reset controls
    And the default indicator rotates without displaying a completion percentage

  Scenario: Compare one rotation
    Given all spinner examples are visible
    When I observe one 800 millisecond cycle
    Then Color shows a blue Loader followed by a green Loader
    And the 64 pixel Loader in Custom size rotates around its center
    And Easing shows three Loaders with linear, bouncing ease-in-out and quintic ease-out motion in order

  Scenario: Observe the next cycle
    Given the nine symbols have completed one 800 millisecond cycle
    When I observe the next 100 milliseconds
    Then each symbol repeats its position from 100 milliseconds into the first cycle
    And all nine centers and colors stay unchanged

  Scenario Outline: Change the page size from <start> to <choice>
    Given the open size menu shows only <start> checked
    And the fixed Loader measures 64 pixels across
    When I select <choice>
    Then the menu closes
    And the toolbar reads "Size: <choice>"
    And each of the eight adjustable symbols measures <side> pixels across
    And Custom size remains 64 pixels across
    And all nine symbols retain their shapes and colors

    Examples:
      | start  | choice | side |
      | Medium | XSmall | 12   |
      | XSmall | Small  | 14   |
      | Small  | Large  | 24   |
      | Large  | Medium | 16   |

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
    And the Default Loader has eight spokes instead of a ring

  Scenario: Compare shapes with reduced motion
    Given Spinner is open with reduced motion enabled
    When I observe the symbols for 900 milliseconds
    Then all nine symbols retain their shapes and colors without rotation
