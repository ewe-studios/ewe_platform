Feature: ColorPicker in the component gallery

  Background:
    Given a fresh English gallery in Local or signed Server mode

  Scenario: Open ColorPicker
    Given I am in Components
    When I open ColorPicker
    Then Size: Medium precedes Theme Color and Color Select
    And the 440-pixel card shows Accent color above “Used for primary actions and highlights.”
    And the 32-pixel square and 96-pixel sample match Selected color “#6366F1”
    And the first field shows “#6366F1” and the second reads “Pick a color”

  Scenario: Choose a different swatch
    Given the accent picker previews red-500
    When I click that swatch
    Then the popup closes and the accent, sample and value change to "#EF4444"
    And the fields keep "#6366F1" and “Pick a color”

  Scenario: Click the text area of Color Select
    Given the first field contains "#6366F1"
    When I click its text
    Then Palette and HSLA open with "#6366F1" in the input

  Scenario: Reopen the first field from its caret
    Given I dismissed the first field's picker with Escape
    When I click that field's caret
    Then the same picker opens with "#6366F1"

  Scenario: Choose a different form color
    Given the first form picker is open
    When I choose green-500
    Then the popup closes and only the first field changes to "#22C55E"

  Scenario: Change the size
    Given the accent and fields hold "#6366F1", "#22C55E" and "#FF0000" respectively
    When I choose Large, Small, XSmall and Medium in sequence
    Then the square sides measure 44, 20, 16 and 32 pixels respectively
    And both field heights measure 44, 24, 20 and 32 pixels respectively
    And both field swatches measure 20, 14, 12 and 16 pixels respectively
    And all three values survive each change

  Scenario: Compare the visible headings and descriptions
    Given I open ColorPicker
    When I read the page and two sections from top to bottom
    Then each heading has this text
      | Heading      | Description |
      | ColorPicker  | Choose and preview a color value. |
      | Theme Color  | Select a color and preview the resulting value. |
      | Color Select | A framed field for forms: the whole field opens the picker, like a Select. |

  Scenario: Inspect the second Color Select
    Given both fields measure 440 by 32 pixels
    When I compare their contents
    Then the second field starts 12 pixels below the first and has no assigned color
    And its outlined square precedes “Pick a color”
    And both fields end with one muted ChevronDown each

  Scenario: Open the blank Color Select
    Given the second field is empty
    When I click its placeholder
    Then Palette precedes HSLA with twelve featured colors above nine rows of eleven shades
    And the squares measure 20 by 20 pixels
    And no preview or hexadecimal input appears yet

  Scenario: Switch the blank picker to HSLA
    Given the blank picker shows Palette without a selected color
    When I choose HSLA
    Then Hue, Saturation, Lightness and Alpha replace the palette without committing a color

  Scenario: Hover over a red swatch
    Given the open accent picker shows "#6366F1"
    When I hover over red-500
    Then the popup preview and hexadecimal input show "#EF4444"
    And the trigger and large sample stay "#6366F1" during hover and after pointer exit

  Scenario: Dismiss the preview with Escape
    Given the accent popup previews "#EF4444"
    When I press Escape
    Then the popup closes and the accent and first field remain "#6366F1"
    And the second field stays empty

  Scenario: Commit #FF0000
    Given I hover over red-500 in the blank picker to reveal the hexadecimal input
    When I replace the preview with "#FF0000" and press Enter
    Then the popup closes and only the previously empty field receives "#FF0000"

  Scenario: Submit #GG0000
    Given I reopen the second field after committing "#FF0000"
    When I try to replace FF with GG and press Enter
    Then the second field retains "#FF0000" and both other colors retain "#6366F1"
