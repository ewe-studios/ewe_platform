Feature: Switch in the component gallery

  Scenario: Open Switch
    Given I have the component gallery open
    When I open Switch
    Then Product updates starts on with New features and release notes.
    And Security alerts starts off with Important activity on your account.
    And Long labels, Disabled and Color follow

  Scenario: Turn Product updates off
    Given Product updates is on
    When I turn Product updates off
    Then the thumb moves to off and Security alerts stays off

  Scenario: Press Space on Security alerts
    Given Security alerts is off
    When I press Space on Security alerts
    Then Security alerts becomes on without changing Product updates

  Scenario: Activate Automatically transcribe downloaded episodes
    Given the long labels wrap
    When I activate Automatically transcribe downloaded episodes
    Then only its switch changes and both tracks retain their size

  Scenario: Try to toggle Airplane mode
    Given Airplane mode is disabled
    When I try to toggle Airplane mode
    Then it stays on and unavailable

  Scenario: Turn Destructive on
    Given Success is on and Destructive is off
    When I turn Destructive on
    Then its track shows the destructive color while Success keeps its own color

  Scenario: Change size
    Given the settings have different values
    When I change size
    Then the tracks resize consistently and all values and disabled states remain intact

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Turn a setting on or off. |
      | Default | Switches work well in a compact settings list. |
      | Long labels | Long setting names wrap while the track keeps its size. |
      | Disabled | Unavailable switches preserve their current value. |
      | Color | Semantic colors can reinforce the setting state. |

  Scenario: Try to turn off Airplane mode
    Given Airplane mode starts enabled in the unavailable example
    When I try to turn off Airplane mode
    Then its switch remains on and unavailable to the keyboard

  Scenario: Read both long labels
    Given Long labels has just opened
    When I compare the two rows
    Then Automatically transcribe downloaded episodes is off and available
    And Automatically download new episodes is on and unavailable

  Scenario: Try the second long label
    Given Automatically download new episodes is checked
    When I press Automatically download new episodes
    Then the unavailable switch stays on

  Scenario: Separate the two green switches
    Given Success and Disabled are both on in Color
    When I turn off Success
    Then Success turns off while Disabled stays on with a faded green track
