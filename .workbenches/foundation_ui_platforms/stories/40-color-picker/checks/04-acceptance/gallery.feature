Feature: ColorPicker in the component gallery

  Scenario: Open ColorPicker
    Given I have the component gallery open
    When I open ColorPicker
    Then Theme Color shows Accent color above “Used for primary actions and highlights.”
    And the Selected color sample matches the accent
    And Color Select shows a separate framed field with the same initial indigo

  Scenario: Choose a different swatch
    Given the theme picker is open
    When I choose a different swatch
    Then the accent preview and printed color agree with that swatch
    And the separate form field retains indigo

  Scenario: Click the text area of Color Select
    Given the form field is closed
    When I click the text area of Color Select
    Then the picker opens from the whole field

  Scenario: Choose a different form color
    Given the form picker is open
    When I choose a different form color
    Then the field reflects that color and the theme sample retains its prior value

  Scenario: Change the size
    Given a new color is selected
    When I change the size
    Then all three controls change size and keep their independent colors

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Choose and preview a color value. |
      | Theme Color | Select a color and preview the resulting value. |
      | Color Select | A framed field for forms: the whole field opens the picker, like a Select. |

  Scenario: Inspect the second Color Select
    Given Theme Color and the first Color Select show indigo
    When I inspect the second Color Select
    Then the second framed field reads Pick a color without an assigned color

  Scenario: Open the blank Color Select
    Given the picker is closed
    When I open the blank Color Select
    Then Palette and HSLA are available with twelve featured colors and nine shade rows in Palette

  Scenario: Hover over a red swatch
    Given Theme Color is indigo
    When I hover over a red swatch
    Then the popup preview and hexadecimal field show red
    And the large Selected color sample stays indigo until I commit a choice

  Scenario: Dismiss the preview with Escape
    Given a red swatch is under the pointer
    When I dismiss the preview with Escape
    Then the original indigo returns and the second field stays empty

  Scenario: Commit #FF0000
    Given the empty picker is open
    When I commit #FF0000
    Then only the previously empty field receives a red swatch

  Scenario: Submit #GG0000
    Given a field contains #FF0000
    When I submit #GG0000
    Then the last valid red value remains committed
