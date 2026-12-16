Feature: InputGroup in the component gallery

  Scenario: Open Input Group
    Given I have the component gallery open
    When I open Input Group
    Then Search components appears with its search symbol and “12 results”
    And Alignment and Icons precede Text and Buttons

  Scenario: Search for button
    Given the component search is empty
    When I search for button
    Then the count reads “1 results” without a separate Button row

  Scenario: Read the text additions
    Given the website field contains gpui-kit.com
    When I read the text additions
    Then https:// precedes the site and the amount sits between $ and USD
    And the domain ends in .com and the work username ends in @company.com

  Scenario: Choose Copy URL
    Given the documentation address reads https://gpui-kit.com
    When I choose Copy URL
    Then the clipboard contains only https://gpui-kit.com
    And Check replaces Copy before Select all

  Scenario: Choose Select all
    Given the documentation field is visible
    When I choose Select all
    Then the read-only field gains focus and copying its selection gives https://gpui-kit.com

  Scenario: Toggle password visibility
    Given the password contains a secret
    When I toggle password visibility
    Then the same secret becomes readable and Eye changes to EyeOff
    And the Alignment password stays masked with its crossed eye

  Scenario: Hide the password again
    Given the Buttons password shows its text and EyeOff
    When I toggle password visibility
    Then the same password becomes masked and Eye returns

  Scenario: Compare the two search states
    Given both search fields have empty values
    When I read Keyboard shortcut and loading
    Then Search… sits between a magnifier and the Enter key
    And a small spinner precedes Searching… with Please wait… on the right

  Scenario: Press Enter
    Given the Keyboard shortcut and loading search field contains Calendar
    When I press Enter
    Then Submitted search: Calendar appears once

  Scenario: Enter you@example.com
    Given an invalid email is present
    When I enter you@example.com
    Then the email error clears while the disabled invalid example retains its error

  Scenario: Choose Copy script
    Given the script contains console.log('Hello, GPUI Kit!');
    When I choose Copy script
    Then the clipboard contains exactly the current script

  Scenario: Choose Run
    Given Run count is zero
    When I choose Run
    Then Run count becomes one with script.js unchanged

  Scenario: Type Hello
    Given the chat field is empty
    When I type Hello
    Then the count becomes 5/280 and Send remains below the message

  Scenario: Toggle sample attachment
    Given Hello is ready
    When I toggle sample attachment
    Then notes.txt appears and the message and count stay intact

  Scenario: Choose Send
    Given a message contains Hello
    When I choose Send
    Then the result reads Sent: Hello
    And Message regains focus with 0/280, no attachment and disabled Send

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Compose inputs and textareas with icons, text, actions, and toolbars in one frame. |
      | Text | Leading and trailing text share the input frame. |
      | Buttons | Multiple native actions retain their own behavior and focus. |
      | Chat textarea | The retained textarea grows with the message; its actions remain below it. |

  Scenario: Choose Reset in the filename menu
    Given the filename menu is open over a changed filename
    When I choose Reset filename in the filename menu
    Then the field returns to notes.txt

  Scenario: Choose Clear in the filename menu
    Given the filename menu is open over notes.txt
    When I choose Clear filename in the filename menu
    Then the filename clears and the other groups retain their values

  Scenario: Choose Copy in the filename menu
    Given the filename is notes.txt
    When I choose Copy filename in the filename menu
    Then the clipboard contains only notes.txt

  Scenario: Open the scope menu
    Given the search group is visible
    When I open the scope menu
    Then Documentation, Blog posts and Changelog appear in order

  Scenario: Open the country code menu
    Given the phone number field is visible
    When I open the country code menu
    Then +1, +44 and +46 appear in order

  Scenario: Read Contact details
    Given the contact group is visible
    When I read Contact details
    Then Display name and Email precede Save contact and Email has the description Shown in this example only.

  Scenario: Save edited contact details
    Given Display name contains Ada and Email contains ada@example.com
    When I choose Save contact
    Then the line below Contact details reads "Saved: Ada — ada@example.com"

  Scenario: Check the order of the lower examples
    Given I can see Textarea toolbars
    When I read the following examples in order
    Then Comment composer precedes Auto-growing textarea
    And Form composition follows with Save contact on the right
    And Chat textarea precedes the four Sizes fields

  Scenario: Enter only spaces in Chat textarea
    Given Chat textarea is empty
    When I type three spaces
    Then the counter reads 3/280 and Send stays disabled
    And clicking Send retains the spaces without a receipt

  Scenario: Reach the chat limit
    Given Chat textarea contains 279 letters
    When I type one more letter
    Then the counter reads 280/280 and Send remains available

  Scenario: Exceed the chat limit
    Given Chat textarea contains 280 letters
    When I type one more letter
    Then the counter reads 281/280 and Send becomes disabled
    And the message field shows its invalid state
    And clicking Send leaves all 281 letters without a receipt
