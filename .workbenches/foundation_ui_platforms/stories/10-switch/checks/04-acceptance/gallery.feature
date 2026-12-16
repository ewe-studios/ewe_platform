Feature: Switch in the component gallery

  Scenario: Open Switch
    Given I have the component gallery open
    When I open Switch
    Then Product updates starts on with New features and release notes.
    And Security alerts starts off with Important activity on your account.
    And the single size menu reads "Size: Medium"
    And the sections contain exactly these switches in order
      | Section | Label | On | Available |
      | Default | Product updates | yes | yes |
      | Default | Security alerts | no | yes |
      | Long labels | Automatically transcribe downloaded episodes | no | yes |
      | Long labels | Automatically download new episodes | yes | no |
      | Disabled | | yes | no |
      | Disabled | Airplane mode | yes | no |
      | Color | Success | yes | yes |
      | Color | Destructive | no | yes |
      | Color | Disabled | yes | no |
    And no switch has an icon

  Scenario: Turn Product updates off
    Given Product updates is on
    When I turn Product updates off
    Then the thumb moves left once and Security alerts stays off

  Scenario: Press Space on Security alerts
    Given Security alerts is off
    When I press Space on Security alerts
    Then Security alerts becomes on once and keeps focus while Product updates stays on

  Scenario: Activate Automatically transcribe downloaded episodes
    Given the long labels wrap
    When I activate Automatically transcribe downloaded episodes
    Then only its switch changes and both tracks stay 36 by 20 pixels at Medium

  Scenario: Try to toggle Airplane mode
    Given Airplane mode is disabled
    When I click the Airplane mode label
    Then it stays on and unavailable without a change event

  Scenario: Turn Destructive on
    Given Success is on and Destructive is off
    When I turn Destructive on
    Then its track turns red while Success stays green and Disabled stays faded green

  Scenario: Change size
    Given I turn Destructive on
    When I choose each size from the menu
    Then only the current choice has a check mark
    And all nine values and disabled states remain intact
    And the tracks and thumbs have these dimensions in pixels
      | Size | Width | Height | Diameter |
      | XSmall | 28 | 16 | 12 |
      | Small | 28 | 16 | 12 |
      | Medium | 36 | 20 | 16 |
      | Large | 44 | 24 | 20 |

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
    Given Airplane mode starts on and unavailable
    When I try to focus and activate Airplane mode with the keyboard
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
