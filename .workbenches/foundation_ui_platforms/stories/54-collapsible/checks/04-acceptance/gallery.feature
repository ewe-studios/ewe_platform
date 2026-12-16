Feature: Collapsible in the component gallery

  Scenario: Open Collapsible
    Given I have the component gallery open
    When I open Collapsible
    Then Basic shows Order #4189 with Status, Shipped and a Toggle details tooltip
    And Row trigger, Bottom trigger, Settings, Row actions, Nested and Profile follow in order

  Scenario: Read the page description in both themes
    Given Collapsible shows "An interactive element that expands/collapses." above Basic in English
    When I change the theme
    Then "An interactive element that expands/collapses." stays above Basic

  Scenario: Compare the initial frame geometry
    Given I open Collapsible at the Kit reference width
    When I measure the first five frames relative to Basic
    Then their dimensions and offsets match the light image
    And the status row, usage card, progress track, round trigger, settings and key groups match the recorded bounds

  Scenario: Choose Toggle details
    Given the order is closed
    When I choose Toggle details
    Then Shipping address shows 100 Market St, San Francisco and Items shows 2x Studio Headphones
    And the order number and Shipped status remain visible

  Scenario: Collapse its details
    Given the order is open
    When I collapse its details
    Then only the details disappear and the status stays visible

  Scenario: Click the question row away from its arrow
    Given the password question is closed
    When I click the question row away from its arrow
    Then the reset instructions expand beneath How do I reset my password?
    And the right chevron points down until I click it to close the answer

  Scenario: Choose the bottom trigger
    Given Billing is closed
    When I choose the bottom trigger
    Then Requests shows $210.84, Active CPU $21.95, Events $21.20 and Storage $20.45
    And the cycle summary still shows 3 days remaining in cycle
    And the bottom chevron points up until I close the details

  Scenario: Expand Notification settings
    Given I closed the initially open Notification settings
    When I expand Notification settings
    Then Push notifications, Email notifications and SMS notifications appear in order

  Scenario: Toggle Email notifications
    Given the notification controls are visible
    When I toggle Email notifications
    Then only Email becomes checked and the settings panel stays open

  Scenario: Expand API Keys
    Given I closed API Keys and Add key did not reopen it
    When I expand API Keys
    Then Production, Development and Staging each have their own masked key and More action
    And Add key stays in the header

  Scenario: Choose More for Development
    Given the key rows are visible
    When I choose More for Development
    Then all three masks stay unchanged and no menu opens
    And More for Production and Staging has the same result

  Scenario: Collapse ui
    Given components and ui are open
    When I collapse ui
    Then button.rs, card.rs and dialog.rs disappear while login_form.rs and main.rs remain reachable

  Scenario: Expand Profile
    Given I closed Profile and JL and @huacnlee remain visible
    When I expand Profile
    Then Last activity shows 2 hours ago, Online since shows Today, 9:00 AM and Location shows Hong Kong

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Basic | A trigger beside the title, with a summary that stays visible. |
      | Row trigger | The whole row is the trigger, as used by FAQ entries. |
      | Bottom trigger | The trigger sits on the bottom edge of the card it opens. |
      | Settings | Holds optional controls, keeping the default view short. |
      | Row actions | Actions live beside the trigger, in the header and in every row. |
      | Nested | Panels nest to any depth, here as a file tree. |
      | Profile | Shows who someone is, and their details only on request. |

  Scenario: Check all disclosure states
    Given the page has just opened
    When I check all disclosure states
    Then Order, the password question, usage and ui are closed
    And Notification settings, API Keys, components and Profile are open
    And Push notifications is on while Email notifications and SMS notifications are off

  Scenario: Turn off Push notifications
    Given Push is on and Email and SMS are off
    When I turn off Push notifications
    Then all three checkboxes are clear

  Scenario: Turn on SMS notifications
    Given Push is on and Email and SMS are off
    When I turn on SMS notifications
    Then Push and SMS are on while Email stays off

  Scenario: Reopen Notification settings
    Given I collapsed Notification settings after enabling Email
    When I reopen Notification settings
    Then Push and Email are on and SMS is off

  Scenario: Read the displayed masks
    Given the three key rows are open
    When I read the displayed masks
    Then each row ends with its own More action
      | Key | Mask |
      | Production | PRDK230454*242SDIFPPL |
      | Development | DUILO30454*242SDIFUIP |
      | Staging | IPPODAS230454*242SDI |

  Scenario: Choose Add key
    Given API Keys is open
    When I choose Add key
    Then the same three masks remain without a new row or menu

  Scenario: Click Billing
    Given the billing summary shows 3 days remaining in cycle
    When I click Billing
    Then the summary still shows $18.08 / $20 without expanding the details

  Scenario: Expand ui
    Given I closed and reopened components with ui closed
    When I expand ui
    Then button.rs, card.rs and dialog.rs appear indented under ui above login_form.rs

  Scenario: Hover each nested row in both themes
    Given components and ui are open in the light and dark examples
    When I sweep the pointer across all seven rows to the Nested heading
    Then only the row under the pointer has a rounded accent background
    And the accent is #F5F5F5 in light mode and #262626 in dark mode
    And each level indents the row, symbol and label by 12 pixels
    And no row stays highlighted at the heading
    And all seven rows retain their order and state

  Scenario: Collapse components
    Given components contains an expanded ui folder
    When I collapse components
    Then the nested folder and its files disappear while main.rs remains visible

  Scenario: Reopen components
    Given I collapsed components with ui open
    When I reopen components
    Then ui returns expanded with the same three filenames in order

  Scenario: Open How do I reset my password?
    Given the password question is closed
    When I open How do I reset my password?
    Then the answer reads exactly
      | Click the Forgot Password link on the sign in page, and we will send you an email with instructions to create a new one. |

  Scenario: Inspect the billing summary
    Given the usage card is closed
    When I inspect the billing summary
    Then $18.08 / $20 and $200 stay visible beside the 90% bar

  Scenario: Collapse Jason Lee’s profile
    Given Profile is expanded
    When I collapse Jason Lee’s profile
    Then JL and @huacnlee stay visible while the three detail rows disappear

  Scenario: Restore the profile details in order
    Given Profile is closed and ui is open
    When I choose the @huacnlee row
    Then the avatar and handle stay above these rows with each value after its label
      | Symbol   | Label         | Value          |
      | Inbox    | Last activity | 2 hours ago    |
      | Calendar | Online since  | Today, 9:00 AM |
      | Globe    | Location      | Hong Kong      |
    And ui still shows button.rs, card.rs and dialog.rs in order
