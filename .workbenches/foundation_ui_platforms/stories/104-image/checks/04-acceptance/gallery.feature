Feature: Image in the component gallery

  Scenario: Open Image
    Given I have the component gallery open
    When I open Image
    Then the description explains image and SVG support
    And Remote SVG shows the multicolored artwork inside its example without a missing-image marker

  Scenario: Resize the window
    Given the remote artwork is visible
    When I resize the window
    Then the artwork retains its proportions and its visible edges stay inside the example

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Image and SVG image supported. |
      | Remote SVG | Loads and renders an SVG from a remote URL. |

  Scenario: Compare the complete artwork
    Given Remote SVG is visible
    When I compare the complete artwork
    Then a blue Python square sits left of a gold Rust circle with the construction lines visible
    And the image is 96 pixels tall and centered inside a rounded frame 480 pixels wide and 180 pixels high
