Feature: Form in the component gallery

  Background:
    Given I use a fresh English gallery in Local or signed Server mode

  Scenario: Open Form
    Given I have the component gallery open
    When I open Form
    Then Size: Medium and Options share the right edge above a separator
    And Mr. and Jason Lee share one Name frame with a down chevron after Mr.
    And Email, Bio, birthday, newsletter and Theme color appear with their own labels
    And the order is Name, Email, Bio, full width line, birthday, newsletter, Theme color and future events
    And Name and Email have 32-pixel frames with top edges 67 pixels apart
    And changing theme changes their fills and borders without changing the text
    And only Email has a red asterisk and no error appears
    And the calendar ends the birthday field and a swatch precedes the color code and down chevron

  Scenario: Read the titles
    Given the title field is open
    When I read the titles
    Then Mr., Mrs., Ms. and Dr. appear in order

  Scenario: Choose Dr.
    Given the name is Jason Lee
    When I choose Dr.
    Then the title changes and Jason Lee remains intact

  Scenario: Enable Horizontal
    Given I select day 15, enter pat@example.test and append Pat to the multilingual Bio
    When I enable Horizontal
    Then labels reserve 140 pixels beside their fields and the edited Email and Bio stay unchanged

  Scenario: Enable Multiple columns
    Given Horizontal is enabled after editing Email and Bio
    When I enable Multiple columns
    Then Name and Email share one row with 100-pixel labels and a 24-pixel column gap
    And the plain line spans both columns and the edited drafts stay unchanged

  Scenario: Toggle Subscribe our newsletter
    Given both choices are off and the birthday shows Select date
    And I record the calendar month and year and select day 15
    When I toggle Subscribe our newsletter
    Then Subscribe our newsletter and Use this color for future events both turn on
    And the birthday matches the recorded year, two-digit month and day 15

  Scenario: Select a color
    Given both choices are off and the birthday shows Select date
    And the color control is open
    When I select the red #EF4444 swatch
    Then the closed field displays #EF4444 and its swatch interior is red
    And both choices stay off and the birthday still shows Select date

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Form | Form to collect multiple inputs. |

  Scenario: Inspect the original field values
    Given the form is new
    When I inspect the original field values
    Then Mr. precedes Jason Lee and required Email shows Enter text here...
    And Bio reads “Hello 世界，this is GPUI component.” above “Use at most 100 words to describe yourself.”
    And the birthday shows Select date, Theme color shows #6366F1 and the newsletter switch and future events checkbox are off

  Scenario: Clear Use this color for future events
    Given I select day 15 and #EF4444 and turn on the newsletter switch
    When I clear Use this color for future events
    Then both controls turn off and the selected color and birthday stay unchanged

  Scenario: Disable Horizontal
    Given the form has two columns with horizontal labels
    When I disable Horizontal
    Then each label moves above its own field with the two columns intact

  Scenario: Disable Multiple columns
    Given the labels are above their fields in two columns
    When I disable Multiple columns
    Then the form returns to one column without losing the name, email or bio

  Scenario: Read the full-width line and birthday field
    Given the form has two columns
    When I inspect the fields below Bio
    Then “This is a full width form field.” spans both columns
    And the date label reads “Please select your birthday”
    And its hint reads “Select your birthday, we will send you a gift.”

  Scenario: Select red with a birthday
    Given I select day 15 in the displayed month and open Theme color
    When I select the red #EF4444 swatch
    Then the palette closes and the field displays #EF4444 with a red swatch interior
    And both choices stay off and the complete selected date stays unchanged

  Scenario: Enable future events
    Given day 15 is selected and both choices are off
    When I check Use this color for future events
    Then both choices turn on and the complete date and #6366F1 stay unchanged

  Scenario: Disable newsletter
    Given I select day 15 and turn on Subscribe our newsletter
    When I turn off Subscribe our newsletter
    Then both choices turn off and the complete date and #6366F1 stay unchanged

  Scenario: Resize to XSmall
    Given I select day 15, enter pat@example.test and append Pat to Bio
    And the form uses Medium controls
    When I choose XSmall from Size
    Then Size shows XSmall and Email measures 20 logical pixels high
    And the title, name, Email, Bio, birthday, color and linked choices retain their values

  Scenario: Resize to Small
    Given I select day 15, enter pat@example.test and append Pat to Bio
    And the form uses Medium controls
    When I choose Small from Size
    Then Size shows Small and Email measures 24 logical pixels high
    And the title, name, Email, Bio, birthday, color and linked choices retain their values

  Scenario: Restore Medium
    Given I select day 15, enter pat@example.test and append Pat to Bio
    And the form uses Small controls
    When I choose Medium from Size
    Then Size shows Medium and Email measures 32 logical pixels high
    And the title, name, Email, Bio, birthday, color and linked choices retain their values

  Scenario: Resize to Large
    Given I select day 15, enter pat@example.test and append Pat to Bio
    And the form uses Medium controls
    When I choose Large from Size
    Then Size shows Large and Email measures 44 logical pixels high
    And the title, name, Email, Bio, birthday, color and linked choices retain their values
