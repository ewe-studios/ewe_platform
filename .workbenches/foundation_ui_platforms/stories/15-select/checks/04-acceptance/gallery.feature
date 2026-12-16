Feature: Select in the component gallery

  Scenario: Open Select
    Given I have the component gallery open
    When I open Select
    Then Search and clear, Menu width, Disabled, Title prefix and Menu height precede Search
    And Empty, Custom appearance and Values follow
    And Country, fruit, UI and Language have separate value reports

  Scenario: Search for Japan
    Given the country menu is open
    When I search for Japan
    Then Japan is available with its country code and unrelated countries disappear

  Scenario: Use Clear
    Given Japan is the selected country
    When I use Clear
    Then the country field and country report clear together and the fruit stays unchanged

  Scenario: Read the fruit order
    Given the fruit menu is open
    When I read the fruit order
    Then Apple, Orange, Banana, Grape, Pineapple, the long Watermelon entry and Avocado appear in order

  Scenario: Choose the long Watermelon entry
    Given the fruit field is narrow
    When I choose the long Watermelon entry
    Then its label stays within the trigger and the fruit report retains the full title

  Scenario: Choose Slint
    Given the UI choices are visible
    When I choose Slint
    Then the trigger shows the UI prefix and Slint
    And the UI value report matches without changing Language

  Scenario: Scroll to its final option
    Given the menu has limited height
    When I scroll to its final option
    Then the choices scroll inside the popup while the trigger remains in place

  Scenario: Search for Rust
    Given the language menu is open
    When I search for Rust
    Then Rust remains and Go, C++ and JavaScript disappear

  Scenario: Confirm the language
    Given Rust is the only result
    When I confirm the language
    Then the Language prefix and Rust appear together and the language report agrees

  Scenario: Open Empty
    Given the empty example is closed
    When I open Empty
    Then No Data appears without a selectable result

  Scenario: Choose a dialing region
    Given the phone control is visible
    When I choose a dialing region
    Then the unframed region control changes without replacing the entered phone number or Send

  Scenario: Enable Disabled
    Given a country and fruit are selected
    When I enable Disabled
    Then the country, fruit, prefix, height and search controls reject changes and retain their values

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Displays a list of options for the user to pick from—triggered by a button. |
      | Search and clear | Search options and clear the value. |
      | Menu width | Set trigger and menu widths independently. |
      | Disabled | Keep the selected value visible. |
      | Title prefix | Prefix the selected value. |
      | Menu height | Limit the popup height. |
      | Search | Filter options from the popup. |
      | Empty | Render a custom empty state. |
      | Custom appearance | Compose an appearance-free select with another control. |
      | Values | Read selected values from state. |

  Scenario: Activate its empty trigger
    Given the separate Disabled example is visible
    When I activate its empty trigger
    Then no choices open and the trigger stays empty

  Scenario: Open the region list
    Given the phone field contains a number
    When I open the region list
    Then CN, US, HK, JP and KR appear in order without calling codes
