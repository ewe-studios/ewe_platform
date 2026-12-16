Feature: Progress in the component gallery

  Scenario: Open Progress
    Given I have the component gallery open
    When I open Progress
    Then Value starts at 25%
    And Upload shows Uploading design-assets.zip, 24.8 MB of 96 MB and About 1 min left
    And Circular shows Analyzing project and Scanning components and dependencies.

  Scenario: Choose 0%
    Given the value menu is open
    When I choose 0%
    Then both determinate indicators empty and the value reads 0%

  Scenario: Choose 75%
    Given the value menu is open
    When I choose 75%
    Then the bar and circle each cover three quarters and the menu reflects 75%

  Scenario: Choose 100%
    Given the value menu is open
    When I choose 100%
    Then the bar and ring fill without extending past the end

  Scenario: Enable Loading
    Given a determinate value is visible
    When I enable Loading
    Then both indicators animate and the descriptions show Calculating… and Preparing analysis…
    And Upload keeps its percentage and 24.8 MB of 96 MB while Circular hides its center percentage

  Scenario: Disable Loading
    Given Loading is on
    When I disable Loading
    Then the determinate values and upload and analysis descriptions return

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Show task completion with determinate or loading indicators. |
      | Upload | Pair progress with a clear label, value, and status. |
      | Circular | Use a compact radial indicator for focused tasks. |

  Scenario: Choose 25%
    Given Value reads 75%
    When I choose 25%
    Then both shapes show one quarter and the Upload heading and circle read 25%

  Scenario: Read the preset values
    Given the value menu is open
    When I read the preset values
    Then 0%, 25%, 75% and 100% appear in order

  Scenario: Press Play
    Given Loading is clear and Value reads 75%
    When I press Play
    Then both indicators restart at zero and advance together in two point steps to 100%
    And the final value remains 100% until the next action
