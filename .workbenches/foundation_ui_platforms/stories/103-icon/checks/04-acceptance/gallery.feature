Feature: Icon in the component gallery

  Background:
    Given I use a fresh gallery in Local or signed Server mode on a supported host

  Scenario: Open Icon
    Given I have the component gallery open
    When I open Icon
    Then the gallery shows Search, Searching and Actions above Cloning and views, Icons, Color, Icon Buttons and Custom Size
    And the initial result reads “Choose a button or menu item to try the icon slots.”

  Scenario: Reject legacy Icon controls
    Given the Icon gallery is open
    When I read the available controls and result
    Then Replace glyph, Ready and Reset are absent
    And the initial result reads “Choose a button or menu item to try the icon slots.”

  Scenario: Inspect the Search button lens
    Given the first row includes Search
    When I inspect the symbol before Search
    Then a 16 pixel square contains one dark circular lens and a lower right handle
    And the lens has a smooth outline without a blue diamond

  Scenario: Choose Search
    Given the Search action is ready
    When I choose Search
    Then the report reads Search selected from the button.

  Scenario: Choose Search in the menu
    Given Actions is open
    When I choose Search in the menu
    Then the menu closes and the report reads Search selected from the menu.

  Scenario: Compare Clone and Entity
    Given the arrow examples are visible
    When I compare Clone and Entity
    Then Clone and Entity each precede a large right arrow with the same length and stroke

  Scenario: Compare the sizes and colors
    Given the icon samples are visible
    When I compare the sizes and colors
    Then the small and large lenses measure 14 and 24 pixels at the default size
    And the color examples retain distinct foregrounds and the compact buttons keep their icons centered
    And the counter reads 10

  Scenario: Read the six section headings
    Given the Icon page is open
    When I read the six section headings
    Then SVG bytes, Cloning and views, Icons, Color, Icon Buttons and Custom Size appear in order
    And each heading and its description sit above one framed example

  Scenario: Read the samples from left to right
    Given SVG bytes is visible
    When I read the samples from left to right
    Then a small magnifying glass precedes a larger primary-colored magnifying glass
    And each lens forms one continuous circular outline with a single lower right handle
    And Search has a leading magnifying glass and Searching has a rotating open circle
    And Actions follows without a leading icon and the message appears below the row
    And no Replace glyph control appears

  Scenario: Try to activate Searching
    Given the initial message is visible
    When I try to activate Searching
    Then the circle continues to rotate and the initial message remains

  Scenario: Open Actions
    Given the Search button has reported its selection
    When I open Actions
    Then the menu contains only Search with the same magnifying glass
    And the button report remains until I choose the menu command

  Scenario: Press Escape in Actions
    Given Actions is open after a button selection
    When I press Escape in Actions
    Then the menu disappears and “Search selected from the button.” remains

  Scenario: Read the symbols in order
    Given the Icons section is visible
    When I read the symbols in order
    Then one centered row contains seven symbols in this order
      | Position | Symbol |
      | 1 | Info inside a circle |
      | 2 | Folded map |
      | 3 | Robot head |
      | 4 | GitHub mark |
      | 5 | Calendar |
      | 6 | Globe with meridians |
      | 7 | Outline heart |

  Scenario: Compare the two corner symbols
    Given the Color section is visible
    When I compare the two corner symbols
    Then green Maximize has four outward corners and red Minimize has four inward corners
    And the symbols have equal dimensions

  Scenario: Read the three compact controls
    Given the Icon Buttons section is visible
    When I read the three compact controls
    Then a gray outline heart precedes a red crossed-out heart and a green outline heart
    And the buttons have no text or resting fill

  Scenario: Read Custom Size
    Given the compact outlined counter is visible
    When I read Custom Size
    Then 10 sits centered inside a single 20 pixel square border at the default size

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | SVG Icons based on Lucide.dev |
      | SVG bytes | Embedded icons share the same sizing, colors, and loading behavior. |
      | Cloning and views | Both arrows retain their SVG bytes and 90° rotation. |
      | Icons | Common interface symbols from the bundled icon set. |
      | Color | Icons inherit semantic foreground colors. |
      | Icon Buttons | Icons can be used as compact button content. |
      | Custom Size | Explicit dimensions support dense controls and counters. |

  Scenario: Press Enter on the menu action
    Given Actions is open with Search focused
    When I press Enter on the menu action
    Then the menu closes and the report reads Search selected from the menu.

  Scenario Outline: Activate <sample> without a new report
    Given the result reads Search selected from the button.
    When I activate <sample>
    Then the result stays Search selected from the button.
    And <sample> retains its shape and color

    Examples:
      | sample |
      | gray heart |
      | crossed red heart |
      | green heart |
      | outlined 10 |
