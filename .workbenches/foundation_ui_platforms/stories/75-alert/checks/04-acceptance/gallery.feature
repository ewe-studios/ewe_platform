Feature: Alert in the component gallery

  Scenario: Open Alert
    Given I have the component gallery open
    When I open Alert
    Then the Default message reads Workspace settings saved
    And its details say the workspace is ready for the team and 12 members have access
    And billing remains with the workspace owner
    And Variants shows maintenance, a transfer, a recovery code warning and a payment error in that order

  Scenario: Read the four alerts
    Given Variants is visible
    When I read the four alerts
    Then Scheduled maintenance gives Friday at 22:00 UTC
    And Transfer submitted describes settlement within one business day
    And the warning identifies two teammates with recovery codes older than one year
    And it asks them to generate a fresh set in Security settings
    And the error lists card details, funds and billing address checks

  Scenario: Close Scheduled maintenance
    Given the maintenance alert is visible and I have already dismissed reporting
    When I close Scheduled maintenance
    Then the maintenance message stays visible without a new on-screen message
    And the other variants keep their texts
    And reporting stays absent and the four remaining banners keep their order

  Scenario: Scroll to Banner
    Given the initial alerts are visible
    When I scroll to Banner
    Then five wide strips show reporting, a desktop update, 1,284 imported records, key expiry and disconnected live updates
    And the key expires in 6 days
    And the expiry banner names August 19
    And only the first banner has Close
    And the ordered symbols and messages are
      | Symbol | Message |
      | Info | Reporting is read-only while the nightly ledger closes. |
      | Info | A new desktop update will install after you restart. |
      | CircleCheck | All 1,284 records finished importing. |
      | TriangleAlert | Your API key expires in 6 days. Rotate it before August 19. |
      | CircleX | Live updates are disconnected. Changes may be delayed. |

  Scenario: Dismiss the reporting banner
    Given the first banner has a close control
    When I dismiss the reporting banner
    Then the desktop update takes the first position and reporting has no remaining close control
    And the four remaining banners retain their order and the payment error stays visible

  Scenario: Scroll to Custom icon
    Given Banner is visible
    When I scroll to Custom icon
    Then the neutral calendar notice says Two events overlap by 30 minutes
    And its longer details wrap without covering the icon

  Scenario: Read the workspace details
    Given Default is visible
    When I read the workspace details
    Then an information icon precedes Workspace settings saved
    And “Your workspace is ready for the team.” precedes two bullets
    And the first emphasizes “12 members” before “have access”
    And the second says “Billing remains with the workspace owner”

  Scenario: Compare the leading symbols
    Given Variants is visible
    When I compare the leading symbols
    Then information, circled check, warning triangle and circled cross appear in order
    And only Scheduled maintenance offers Close

  Scenario: Read the payment instructions
    Given the payment error is visible
    When I read the payment instructions
    Then “Unable to process your payment.” precedes “Please verify your billing information and try again.”
    And the bullets read Check your card details, Ensure sufficient funds and Verify billing address in order

  Scenario: Read the scheduling conflict
    Given the neutral calendar notice is visible
    When I read the scheduling conflict
    Then the quarterly planning review overlaps with the APAC operations call
    And the advice reads “Move one event or invite another owner before sending the agenda.”

  Scenario Outline: Change Size from <start> to <choice>
    Given the gallery initially shows eleven alerts with Medium checked
    And I have recorded the original distance between the update and import messages
    And the Size menu lists XSmall, Small, Medium and Large in order
    And only <start> is checked
    When I choose <choice>
    Then the toolbar reads “Size: <choice>”
    And only <choice> is checked in the Size menu
    And all eleven alerts use <choice> and retain their text, icons and order
    And the distance between the update and import messages <change>
    And the icon positions <offset> compared with the original Medium positions

    Examples:
      | start  | choice | change                                             | offset                 |
      | Medium | Small  | decreases                                          | move four pixels left  |
      | Small  | XSmall | decreases                                          | move four pixels left  |
      | XSmall | Large  | increases                                          | move four pixels right |
      | Large  | Medium | decreases and returns to the original Medium value | remain unchanged       |

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Communicate important status changes without interrupting the user's workflow. |
      | Default | Title, icon, and rich text content. |
      | Variants | Info, success, warning, and error states. |
      | Banner | Full-width and closable alerts. |
      | Custom icon | Custom icon and long content. |
