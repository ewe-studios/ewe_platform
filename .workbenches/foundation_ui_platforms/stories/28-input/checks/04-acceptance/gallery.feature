Feature: Input in the component gallery

  Background:
    Given I use English in Local or signed Server mode

  Scenario: Open Input
    Given I have the component gallery open
    When I open Input
    Then the first field reads “Hello 世界，this is GPUI component, this is a long text.”
    And its clear control appears before the editable email field with the placeholder “Enter text here...”
    And States separates disabled, read-only and masked fields
    And Alignment shows Centered Text centered and Right Aligned Text at the end

  Scenario: Reveal the password
    Given the password is masked
    When I reveal the password
    Then the field reads this-is-password-中文🚀🎉 and the same value remains after hiding

  Scenario: Try to replace its text
    Given the read-only input contains This is read-only input
    When I try to replace its text
    Then its full text stays unchanged

  Scenario: Try to edit the account
    Given the disabled account field is visible
    When I try to edit the account
    Then disabled.account@example.com remains visible

  Scenario: Read their values
    Given the content examples are open
    When I read their values
    Then Jane Doe, jane.doe, 123456, jane.doe@example.com and +1 415 555 0198 belong to their respective fields
    And the payment examples show 4242 4242 4242 4242, 12/28, a masked three-digit code and 94107

  Scenario: Enter 4155550198
    Given Phone mask is empty
    When I enter 4155550198
    Then the visible value is (415)-555-0198 and the unmasked report is 4155550198

  Scenario: Enter ABC123XYZ
    Given the pattern field is empty
    When I enter ABC123XYZ
    Then the field displays ABC-123-XYZ

  Scenario: Type punctuation
    Given the alphanumeric input contains A9
    When I type punctuation
    Then the value stays A9

  Scenario: Press Escape
    Given the clearable example has text
    When I press Escape
    Then only the active example clears

  Scenario: Enter a different value
    Given Clear on Escape has focus and contains no text
    When I enter A9
    Then Focused value shows the active value A9
    And the other fields keep their values

  Scenario: Read the value without a focused input
    Given no input has focus
    When I inspect Focused value
    Then the readout says “Value: None”

  Scenario: Compare the three field decorations
    Given the three Prefix and suffix fields are empty
    When I read the fields from top to bottom
    Then the first has Search on the left only
    And the second has Search on the left and Info on the right
    And the third has Info on the right only

  Scenario: Open its context menu
    Given the custom field is visible
    When I open its context menu
    Then Custom Action, Copy and Paste appear together

  Scenario: Type cpu
    Given the List field is empty
    When I type cpu
    Then the query stays cpu with no result rows through 149 milliseconds
    And at 150 milliseconds the rows are cpu.load, cpu.temperature and disk.cpu_wait in order
    And a newer query cancels the pending search

  Scenario: Press Backspace after the token
    Given the text is “Ask @alice to review [Image 1] 🙂” with the caret immediately after [Image 1]
    When I press Backspace after the token
    Then the text is “Ask @alice to review  🙂” and the report reads “person:alice 4..10”
    And the caret stays between the two spaces

  Scenario: Insert text at the deleted token position
    Given I just removed [Image 1] from “Ask @alice to review [Image 1] 🙂” with Backspace
    When I type x
    Then the text reads “Ask @alice to review x 🙂” and the report stays “person:alice 4..10”

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Capture and validate short-form text, credentials, identifiers, and formatted values. |
      | Default | Text, email, and clearable inputs. |
      | States | Disabled, read-only and revealable password inputs. |
      | Content type | Content types adapt input behavior. |
      | Alignment | Align text to the center or end. |
      | Prefix and suffix | Add icons or actions inside the field. |
      | Composed states | Composed inputs support disabled state. |
      | Currency | Format currency while retaining its value. |
      | Phone mask | Expose formatted and raw phone values. |
      | Mask pattern | Combine letter and number placeholders. |
      | Validation | Validate values while the user types. |
      | Clear on Escape | Clear a value with its action or Escape. |
      | Focused value | Read the value of the focused input. |
      | Custom appearance | Remove the default field appearance. |
      | Context menu | Add actions to the editing menu. |
      | Text color | Apply a semantic text color. |
      | Atomic inline tokens | References keep their identity through selection, deletion and undo. Copy returns the underlying text. |
      | List | A list under the field helps type a value without limiting it: any text is accepted. The list searches as you type, here with a simulated remote search. Down and Up highlight a row, Enter accepts it, and Enter with none highlighted submits the text. |
      | Completion | The application owns the candidates, the menu and the keys it captures; type $ to complete a variable. |

  Scenario: Read the twelve field values
    Given Content type is visible
    When I read the twelve field values
    Then the fields have these values and only the two passwords and security code conceal them
      | Label | Value |
      | Name | Jane Doe |
      | Username | jane.doe |
      | Password | current-password |
      | New password | new-password |
      | One-time code | 123456 |
      | Email | jane.doe@example.com |
      | Telephone | +1 415 555 0198 |
      | URL | https://example.com |
      | Credit card number | 4242 4242 4242 4242 |
      | Credit card expiration | 12/28 |
      | Credit card security code | 123 |
      | Postal code | 94107 |

  Scenario: Move down to cpu.temperature
    Given the List field shows cpu matches
    When I move down to cpu.temperature
    Then the active row changes without replacing the query

  Scenario: Move up to cpu.load
    Given cpu.temperature is highlighted
    When I move up to cpu.load
    Then cpu.load becomes active and the query stays cpu

  Scenario: Confirm the metric with Enter
    Given cpu.load is highlighted
    When I confirm the metric with Enter
    Then the List field reads cpu.load and the suggestions close

  Scenario: Enter an unlisted value
    Given the focused List field contains xz
    And the 150 millisecond search has finished with no matches or highlighted row
    When I press Enter
    Then the submitted List value is xz
    And the List field still reads xz with no suggestion rows

  Scenario: Type $ in Completion
    Given Completion is empty
    When I type $ in Completion
    Then I see EDITOR, HOME, LANG, PATH, PWD, SHELL, TERM and USER in order
    And List keeps its value

  Scenario: Paste punctuation into the alphanumeric suffix field
    Given the alphanumeric suffix field contains A9
    When I paste punctuation into the alphanumeric suffix field
    Then A9 remains unchanged

  Scenario: Choose Custom Action
    Given the custom action menu is open over text
    When I choose Custom Action
    Then the complete text becomes selected

  Scenario: Read the empty Escape field
    Given Clear on Escape contains no text
    When I inspect its placeholder
    Then it reads “Enter text and clear it by pressing ESC”
