Feature: Slider in the component gallery

  Scenario: Open Slider
    Given I have the component gallery open
    When I open Slider
    Then Output volume starts at 75, Price range at $12 to $45 and Storage remaining at 5 GB
    And Duration starts at 5 months, Color temperature at 3600 K, Speed at 1.00× and Level at 0.0 dB

  Scenario: Increase volume one step
    Given volume is 75
    When I increase volume one step
    Then volume reads 90 and the price limits remain unchanged

  Scenario: Move the lower handle to 20
    Given the price handles are at 12 and 45
    When I move the lower handle to 20
    Then the price display becomes $20 to $45 and only the lower handle moves

  Scenario: Try to move the lower handle beyond it
    Given the upper price limit is 45
    When I try to move the lower handle beyond it
    Then the lower limit never exceeds the upper limit

  Scenario: Increase the remaining value
    Given Storage remaining is 5 GB
    When I increase the remaining value
    Then the reverse fill moves in the opposite direction to the volume fill

  Scenario: Advance one tick
    Given Duration is at 5
    When I advance one tick
    Then the thumb aligns with 6 months and the value reads 6

  Scenario: Increase one step
    Given Color temperature is 3600 K
    When I increase one step
    Then the scale reads 3700 K and the thumb follows the color strip

  Scenario: Change Hue
    Given the color sample is visible
    When I change Hue
    Then the sample and value update together and Saturation, Lightness and Alpha retain their own values

  Scenario: Copy the color
    Given a color is selected
    When I copy the color
    Then the clipboard matches the visible color and the confirmation reads Color copied to clipboard.

  Scenario: Increase speed one step
    Given the speed control is focused
    When I increase speed one step
    Then 1.05× appears

  Scenario: Drag to the minimum
    Given the level is at zero
    When I drag to the minimum
    Then the readout shows -∞ dB

  Scenario: Drag to the maximum
    Given the level is at the minimum
    When I drag to the maximum
    Then the readout reaches 6.0 dB

  Scenario: Try to drag a slider
    Given Disabled is checked
    When I try to drag a slider
    Then none of the values or thumb positions change

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Displays a slider control for selecting a value within a range. |
      | Default | Adjust a single value within a defined range. |
      | Range | Choose minimum and maximum values together. |
      | Reverse | Reverse the fill direction for remaining capacity. |
      | Duration | Compose a slider with a labeled tick scale. |
      | Color temperature | Place a color scale beside a regular slider. |
      | Playback speed | Logarithmic mappings provide finer control near common values. |
      | Output level | A dB fader from silence to +6 dB, with finer travel around 0 dB. |

  Scenario: Copy the hexadecimal readout
    Given the color value is visible
    When I copy the hexadecimal readout
    Then the copy symbol temporarily changes to a check and the clipboard matches the readout

  Scenario: Read the initial color values
    Given Color Picker has just opened
    When I compare the vertical controls from left to right
    Then Hue shows 137, Saturation shows 50, Lightness shows 50 and Alpha shows 50

  Scenario: Read the reverse scale
    Given Storage remaining starts at 5 GB
    When I move the reverse slider to its maximum value of 10
    Then Storage remaining reads 0 GB

  Scenario: Measure the speed minimum
    Given Playback speed is enabled
    When I move the speed handle to the minimum
    Then Speed reads 0.25×

  Scenario: Measure the speed midpoint
    Given Playback speed is enabled
    When I move the speed handle to the midpoint
    Then Speed reads 1.00×

  Scenario: Measure the speed maximum
    Given Playback speed is enabled
    When I move the speed handle to the maximum
    Then Speed reads 4.00×
