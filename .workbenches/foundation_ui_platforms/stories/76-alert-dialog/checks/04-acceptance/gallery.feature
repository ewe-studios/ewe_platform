Feature: AlertDialog in the component gallery

  Scenario: Open AlertDialog
    Given I have the component gallery open
    When I open AlertDialog
    Then the triggers in order are Discard Draft, Delete File, Request Permission, Delete Account and Continue without Title
    And the lower examples offer Show Session Expiry, Install Update, Review Notice, Open Confirmation and Close During Sync

  Scenario: Choose Discard Draft
    Given Default is visible
    When I choose Discard Draft
    Then the dialog asks “Discard unsaved changes?” above “Your edits since the last save will be permanently lost.”
    And Cancel and Discard are available

  Scenario: Choose Cancel
    Given the discard question is open
    When I choose Cancel
    Then the dialog closes with Continuing to edit

  Scenario: Choose Discard
    Given the discard question is open
    When I choose Discard
    Then the dialog closes with Draft discarded

  Scenario: Confirm Delete
    Given the delete file prompt is open
    When I confirm Delete
    Then the prompt closes with File deleted

  Scenario: Choose Request Permission
    Given the permission example is visible
    When I choose Request Permission
    Then a warning triangle appears above Network Permission Required with Allow and Deny actions

  Scenario: Choose Allow
    Given the permission question is open
    When I choose Allow
    Then the permission dialog closes and the feedback reads “Thank you for allowing network access”

  Scenario: Choose Deny
    Given the permission question is open
    When I choose Deny
    Then the question closes without the permission success message

  Scenario: Confirm account deletion
    Given the destructive prompt is open
    When I confirm account deletion
    Then the account dialog closes and the feedback reads Your account has been deleted

  Scenario: Choose Continue without Title
    Given the untitled example is visible
    When I choose Continue without Title
    Then the dialog asks Continue with this action? without a heading

  Scenario: Choose Sign in
    Given Session Expired is open
    When I choose Sign in
    Then Session Expired closes and the feedback reads Redirecting to login...

  Scenario: Choose Later
    Given Update Available is open
    When I choose Later
    Then the dialog closes with Update postponed

  Scenario: Choose Update
    Given Update Available is open
    When I choose Update
    Then Update Available closes and the feedback reads Starting update...

  Scenario: Press Escape
    Given Important Notice is open
    When I press Escape
    Then the notice stays open with Got It available

  Scenario: Choose Got It
    Given Important Notice is open
    When I choose Got It
    Then the notice closes

  Scenario: Open Confirmation
    Given the confirmation example is visible
    When I open Confirmation
    Then “Are you sure?” appears above “Continue with this action?”
    And Cancel precedes OK in the footer
    And the page behind the dialog cannot receive input

  Scenario: Choose Close
    Given Sync in progress is open
    When I choose Close
    Then “Cannot close: Process still running” appears and the dialog stays open

  Scenario: Choose Wait
    Given Sync in progress is open
    When I choose Wait
    Then the feedback reads Waiting... and the dialog stays open

  Scenario: Choose Delete File
    Given the file action is available
    When I choose Delete File
    Then Delete File asks “Are you sure you want to delete this file? This action cannot be undone.”
    And a red information icon accompanies Delete File with Cancel and Delete

  Scenario: Cancel file deletion
    Given Delete File is open
    When I cancel file deletion
    Then the prompt closes without File deleted

  Scenario: Choose Delete Account
    Given the destructive action is visible
    When I choose Delete Account
    Then Delete Account says “This will permanently delete your account and all associated data. This action cannot be undone.”
    And the warning ends with “This action cannot be undone.” above Cancel and a red Delete button

  Scenario: Cancel account deletion
    Given Delete Account is open
    When I cancel account deletion
    Then the dialog closes without a deletion message

  Scenario: Choose Cancel without a title
    Given the titleless confirmation is open
    When I choose Cancel without a title
    Then the dialog closes without a success message

  Scenario: Choose OK without a title
    Given the titleless confirmation is open
    When I choose OK without a title
    Then the dialog closes without an extra message

  Scenario: Choose Show Session Expiry
    Given Custom footer is visible
    When I choose Show Session Expiry
    Then Session Expired says “Your session has expired due to inactivity.Please log in again to continue.”
    And Sign in spans the footer

  Scenario: Choose Install Update
    Given Custom content is visible
    When I choose Install Update
    Then Update Available says “A new version (v2.0.0) is available.This update includes new features and bug fixes.”
    And Later and Update share the footer

  Scenario: Choose Review Notice
    Given Keyboard is visible
    When I choose Review Notice
    Then Important Notice says “Please read this important notice carefully before proceeding.” above Got It

  Scenario: Choose OK in Confirm mode
    Given Are you sure? asks Continue with this action?
    When I choose OK in Confirm mode
    Then the question closes and the page accepts input

  Scenario: Choose Cancel in Confirm mode
    Given Are you sure? asks Continue with this action?
    When I choose Cancel in Confirm mode
    Then the question closes without a new message

  Scenario: Choose Close During Sync
    Given Prevent close is visible
    When I choose Close During Sync
    Then Sync in progress says “Your changes are still syncing. The dialog remains open until syncing finishes.”
    And the close cross, Wait and Close are available

  Scenario: Tab from Cancel to OK
    Given “Are you sure?” is open with Cancel followed by OK
    And Cancel has keyboard focus
    When I press Tab once
    Then the focus ring moves directly to OK inside the dialog
    And “Continue with this action?” stays visible without a notification
    And the page behind the dialog remains unavailable

  Scenario: Tab wraps from OK to Cancel
    Given “Are you sure?” is open with Cancel followed by OK
    And OK has keyboard focus
    When I press Tab once
    Then the focus ring moves directly to Cancel inside the dialog
    And “Continue with this action?” stays visible without a notification
    And the page behind the dialog remains unavailable

  Scenario: Shift Tab wraps from Cancel to OK
    Given “Are you sure?” is open with Cancel followed by OK
    And Cancel has keyboard focus
    When I press Shift+Tab once
    Then the focus ring moves directly to OK inside the dialog
    And “Continue with this action?” stays visible without a notification
    And the page behind the dialog remains unavailable

  Scenario: Shift Tab from OK to Cancel
    Given “Are you sure?” is open with Cancel followed by OK
    And OK has keyboard focus
    When I press Shift+Tab once
    Then the focus ring moves directly to Cancel inside the dialog
    And “Continue with this action?” stays visible without a notification
    And the page behind the dialog remains unavailable

  Scenario: Read the network instructions
    Given the permission question is open
    When I read the network instructions
    Then the message asks for network permission to provide better services
    And “Please allow network access in your system settings.” precedes full-width Allow and Deny buttons in vertical order

  Scenario: Press Escape while syncing
    Given Sync in progress is open
    When I press Escape while syncing
    Then Waiting... appears and Sync in progress stays open

  Scenario: Click the close cross while syncing
    Given Sync in progress is open
    When I click the close cross while syncing
    Then Waiting... appears and Sync in progress stays open

  Scenario: Click outside the confirmation
    Given “Are you sure?” is open above the Close During Sync trigger
    When I click Close During Sync behind the overlay
    Then “Are you sure?” stays open with Cancel and OK
    And Sync in progress does not open and no notification appears

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Require a response before the user can continue. |
      | Default | Compose the header, message, and footer actions. |
      | Imperative API | Open an alert directly from the window. |
      | Icon | Add a visual cue above the title. |
      | Destructive | Use a destructive action for irreversible choices. |
      | Without title | Render content without a heading. |
      | Custom footer | Replace the default action row. |
      | Custom content | Style header and footer regions independently. |
      | Keyboard | Disable keyboard dismissal when required. |
      | Confirm mode | Provide standard OK and Cancel actions. |
      | Prevent close | Callbacks can keep the dialog open. |

  Scenario: Read the sync warning above the last gallery rows
    Given the window measures 728 by 881 points with the sidebar hidden
    And Review Notice, Open Confirmation and Close During Sync occupy separate centered rows
    When I choose Close During Sync
    Then the white dialog measures about 448 points across
    And its left edge sits about 140 points from the window left
    And the second message line reads “syncing finishes.”
    And the cross sits at the upper right
    And the outlined Wait button precedes the dark Close button at the lower right

  Scenario: Keep the warning available after a blocked close
    Given I see Sync in progress over the dimmed gallery
    When I choose the dark Close button
    Then “Cannot close: Process still running” appears near the upper right
    And the warning stays in place with both actions available
