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
    Given I read the calendar month and year before selecting day 15
    When I toggle Subscribe our newsletter
    Then Subscribe our newsletter and Use this color for future events both change together
    And the birthday matches the recorded year, two-digit month and day 15

  Scenario: Select a color
    Given the color control is open
    When I select the red #EF4444 swatch
    Then the swatch and code both show #EF4444 and both choices stay off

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
