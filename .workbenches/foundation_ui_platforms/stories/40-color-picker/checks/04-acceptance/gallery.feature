Feature: ColorPicker in the component gallery

  Background:
    Given a fresh English gallery in Local or signed Server mode

  Scenario: Open ColorPicker
    Given I am in Components
    When I open ColorPicker
    Then Size: Medium precedes Theme Color and Color Select
    And the 440-pixel card shows Accent color above “Used for primary actions and highlights.”
    And the 32-pixel square and 96-pixel sample match Selected color “#6366F1”
    And the sample has two rounded upper corners clipped inside the result border
    And the first field shows “#6366F1” and the second reads “Pick a color”

  Scenario: Choose a different swatch
    Given the accent picker previews red-500
    When I click that swatch
    Then the popup closes and the accent, sample and value change to "#EF4444"
    And the red sample keeps both rounded upper corners and a straight lower edge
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

  Scenario Outline: Change the size from <start> to <choice>
    Given the current size is <start>
    And the accent and fields hold "#6366F1", "#22C55E" and "#FF0000" respectively
    When I choose <choice>
    Then the toolbar reads "Size: <choice>"
    And the accent square measures <side> pixels on each side
    And both fields measure 440 pixels wide and <height> pixels high
    And each field swatch measures <swatch> pixels on each side
    And the accent square stays centered beside the combined label and help lines
    And the accent and fields retain "#6366F1", "#22C55E" and "#FF0000" respectively

    Examples:
      | start  | choice | side | height | swatch |
      | Medium | Large  | 44   | 44     | 20     |
      | Large  | Small  | 20   | 24     | 14     |
      | Small  | XSmall | 16   | 20     | 12     |
      | XSmall | Medium | 32   | 32     | 16     |

  Scenario: Read the page description
    Given ColorPicker is open
    When I read the page description
    Then it says “Choose and preview a color value.”

  Scenario: Compare the visible headings and section descriptions
    Given ColorPicker is open
    When I read the headings
    Then the page title reads “ColorPicker”
    And each section has this text
      | Heading      | Description |
      | Theme Color  | Select a color and preview the resulting value. |
      | Color Select | A framed field for forms: the whole field opens the picker, like a Select. |

  Scenario: Check the reading order
    Given ColorPicker is open
    When I follow the page from top to bottom
    Then the title precedes the page description and size control
    And Theme Color follows the size control and precedes Color Select
    And each heading precedes its description and frame without overlap

  Scenario: Measure the section frames
    Given ColorPicker is open
    When I compare the two outlined section frames
    Then both frames share a left edge and width
    And the size control aligns with the upper frame's right edge
    And Color Select starts 48 pixels below the upper frame
    And each frame aligns with its heading and description
    And each frame centers its content horizontally with a 17-pixel top inset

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
    And the trigger and large sample stay "#6366F1" during hover

  Scenario: Leave the red swatch
    Given the accent popup previews red-500 over committed indigo
    When I move the pointer to the Palette tab
    Then the trigger and large sample still show "#6366F1"

  Scenario: Dismiss the preview with Escape
    Given the accent popup previews "#EF4444"
    When I press Escape
    Then the popup closes and the accent and first field remain "#6366F1"
    And the second field stays empty

  Scenario: Edit the red preview
    Given red-500 reveals the hexadecimal input in the blank picker
    When I replace the preview with "#FF0000"
    Then the active input reads "#FF0000"

  Scenario: Commit #FF0000
    Given the blank picker's active input reads "#FF0000"
    When I press Enter
    Then the popup closes and only the previously empty field receives "#FF0000"

  Scenario: Attempt an invalid hexadecimal edit
    Given the reopened second field contains "#FF0000"
    When I try to replace FF with GG
    Then the input retains "#FF0000" if it filters invalid characters
    And an input that defers validation shows the complete draft "#GG0000"

  Scenario: Submit #GG0000
    Given I attempted to replace FF with GG in the second field after committing "#FF0000"
    When I press Enter
    Then the second field retains "#FF0000" and both other colors retain "#6366F1"
