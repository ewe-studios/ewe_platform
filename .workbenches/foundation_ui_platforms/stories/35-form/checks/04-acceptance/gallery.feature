Feature: Form in the component gallery

  Scenario: Open Form
    Given I have the component gallery open
    When I open Form
    Then Name shows Jason Lee with the separate title selector
    And Email, Bio, birthday, newsletter and Theme color appear with their own labels
    And Bio includes a 100-word instruction and the birthday field explains the gift

  Scenario: Read the titles
    Given the title field is open
    When I read the titles
    Then Mr., Mrs., Ms. and Dr. appear in order

  Scenario: Choose Dr.
    Given the name is Jason Lee
    When I choose Dr.
    Then the title changes and Jason Lee remains intact

  Scenario: Enable Horizontal
    Given Bio contains multilingual text
    When I enable Horizontal
    Then labels move alongside their own fields without changing any values

  Scenario: Enable Multiple columns
    Given Horizontal is enabled
    When I enable Multiple columns
    Then the fields rearrange and the full-width field still spans the form

  Scenario: Toggle Subscribe our newsletter
    Given a birthday is selected
    When I toggle Subscribe our newsletter
    Then Subscribe our newsletter and Use this color for future events both change together
    And the birthday stays selected

  Scenario: Select a color
    Given the color control is open
    When I select a color
    Then Theme color reflects the selected swatch and the future events checkbox keeps its own label

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Form to collect multiple inputs. |

  Scenario: Inspect the original field values
    Given the form is new
    When I inspect the original field values
    Then Mr. precedes Jason Lee and required Email shows Enter text here...
    And Bio reads “Hello 世界，this is GPUI component.” above “Use at most 100 words to describe yourself.”
    And the birthday is empty, Theme color is indigo and the newsletter switch and future events checkbox are off

  Scenario: Clear Use this color for future events
    Given the newsletter switch and future events checkbox are on
    When I clear Use this color for future events
    Then both controls turn off and the selected color stays unchanged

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
