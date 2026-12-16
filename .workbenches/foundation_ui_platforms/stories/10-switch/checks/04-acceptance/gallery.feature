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

  Scenario: Choose Small from Medium
    Given the open size menu marks only Medium
    And all nine tracks measure 36 by 20 pixels with 16 pixel thumbs
    And Destructive is on after one accepted change
    And the other eight switches have their opening values and availability
    When I choose Small
    Then the menu closes and the caption reads "Size: Small"
    And only Small has the selection mark
    And all nine tracks measure 28 by 16 pixels with 12 pixel thumbs
    And all nine values and availability states stay unchanged
    And the accepted change count stays at one

  Scenario: Choose XSmall from Small
    Given the open size menu marks only Small
    And all nine tracks measure 28 by 16 pixels with 12 pixel thumbs
    And Destructive is on after one accepted change
    And the other eight switches have their opening values and availability
    When I choose XSmall
    Then the menu closes and the caption reads "Size: XSmall"
    And only XSmall has the selection mark
    And all nine tracks measure 28 by 16 pixels with 12 pixel thumbs
    And all nine values and availability states stay unchanged
    And the accepted change count stays at one

  Scenario: Choose Large from XSmall
    Given the open size menu marks only XSmall
    And all nine tracks measure 28 by 16 pixels with 12 pixel thumbs
    And Destructive is on after one accepted change
    And the other eight switches have their opening values and availability
    When I choose Large
    Then the menu closes and the caption reads "Size: Large"
    And only Large has the selection mark
    And all nine tracks measure 44 by 24 pixels with 20 pixel thumbs
    And all nine values and availability states stay unchanged
    And the accepted change count stays at one

  Scenario: Choose Medium from Large
    Given the open size menu marks only Large
    And all nine tracks measure 44 by 24 pixels with 20 pixel thumbs
    And Destructive is on after one accepted change
    And the other eight switches have their opening values and availability
    When I choose Medium
    Then the menu closes and the caption reads "Size: Medium"
    And only Medium has the selection mark
    And all nine tracks measure 36 by 20 pixels with 16 pixel thumbs
    And all nine values and availability states stay unchanged
    And the accepted change count stays at one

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

  Scenario: Reject focus on Airplane mode
    Given Switch opens with Airplane mode on and unavailable
    And the accepted change count is zero
    When I request keyboard focus on Airplane mode
    Then the focus request fails
    And Airplane mode has no focus ring
    And it stays on and unavailable with zero accepted changes

  Scenario: Reject Enter on Airplane mode
    Given Airplane mode is on and unavailable without keyboard focus
    And the accepted change count is zero
    When I send Enter to Airplane mode
    Then the control rejects activation
    And its thumb stays on the right without a focus ring
    And it stays on and unavailable with zero accepted changes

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
