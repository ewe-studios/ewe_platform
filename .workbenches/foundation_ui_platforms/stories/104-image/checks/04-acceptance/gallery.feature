Feature: Image in the component gallery

  Background:
    Given I filter the English component gallery for image

  Scenario: Open Image
    When I click Image
    Then I read "Image" and "Image and SVG image supported."
    And the only image uses "https://pub.lbkrs.com/files/202503/vEnnmgUM6bo362ya/sdk.svg"
    And no search icon, fallback, chart or chart controls appear
    And the image label names Python and Rust once each in visual order

  Scenario: Narrow the Image window
    Given the Image window measures 1141 by 1399
    And the complete Python and Rust artwork sits centered in a 480 by 180 frame
    When I resize the window to 640 by 760
    Then the same artwork stays centered in the 480 by 180 frame without a fallback
    And all four edges stay inside the frame and the frame stays inside the viewport
    And the picture keeps its 397 to 242 proportions at 96 pixels high

  Scenario: Widen the narrow Image window
    Given the Image window measures 640 by 760
    And the complete Python and Rust artwork sits centered in a 480 by 180 frame
    When I resize the window to 1320 by 1000
    Then the same artwork stays centered in the 480 by 180 frame without a fallback
    And all four edges stay inside the frame and the frame stays inside the viewport
    And the picture keeps its 397 to 242 proportions at 96 pixels high

  Scenario: Compare the visible headings and descriptions
    Given I open Image with Enter
    When I read the page and its only section from top to bottom
    Then each heading precedes its description in the same left column
      | Heading    | Description                                |
      | Image      | Image and SVG image supported.             |
      | Remote SVG | Loads and renders an SVG from a remote URL. |
    And the example follows the section description without overlap

  Scenario: Compare the complete artwork
    Given I open Image with Enter
    When I inspect the Remote SVG example
    Then a blue Python square sits left of a gold Rust circle with construction lines visible
    And the centered picture measures 96 pixels high inside a 480 by 180 frame
    And all four corners are rounded and all four borders measure one pixel
