Feature: Select in the component gallery

  Scenario: Open Select
    Given I have the component gallery open
    When I open Select
    Then Search and clear, Menu width, Disabled, Title prefix and Menu height precede Search
    And Empty, Custom appearance and Values follow
    And Country, fruit, UI and Language have separate value reports

  Scenario: Search for Japan
    Given the country menu is open
    And the empty query shows “Search…” before I type
    When I search for Japan
    Then only Japan appears under J and the trigger still reads Argentina (AR)
    And Values still shows Country: Some("AR")

  Scenario: Use Clear
    Given Japan and Orange are selected
    When I use Clear
    Then Please select and ChevronDown replace Japan (JP) and Close
    And Values shows Country: None and fruit: Some("Orange")

  Scenario: Read the fruit order
    Given the fruit menu is open
    When I read the fruit order
    Then Apple, Orange, Banana, Grape, Pineapple, the long Watermelon entry and Avocado appear in order

  Scenario: Choose the long Watermelon entry
    Given the fruit trigger is 280 logical pixels wide and its menu is 400 logical pixels wide
    When I choose the long Watermelon entry
    Then its label stays within the trigger and the fruit report retains the full title
    And the title reads “Watermelon & This is a long long long long long long long long long title”

  Scenario: Choose Slint
    Given the UI choices are visible
    When I choose Slint
    Then the trigger reads UI: Slint and Values shows UI: Some("Slint")
    And the UI value report matches without changing Language

  Scenario: Scroll to its final option
    Given the menu has limited height
    When I scroll to its final option
    Then the choices scroll inside the popup while the trigger remains in place

  Scenario: Search for Rust
    Given the language menu is open
    When I search for Rust
    Then Rust remains and Go, C++ and JavaScript disappear
    And Language: None stays in Values until confirmation

  Scenario: Confirm the language
    Given Rust is the only result
    When I confirm the language
    Then the closed trigger reads Language: Rust and Values shows Language: Some("Rust")

  Scenario: Open Empty
    Given the empty example is closed
    When I open Empty
    Then No Data appears without a selectable result

  Scenario: Choose a dialing region
    Given the phone control shows CN and contains 123456
    When I change CN to JP
    Then the unframed region shows JP beside 123456 and Send

  Scenario: Enable Disabled
    Given Argentina and Orange are selected
    When I enable Disabled
    Then the country, fruit, prefix, height, search and Empty controls reject changes and retain their values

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

  Scenario: Inspect Values before choosing a new option
    Given Select has just opened
    When I read Values from top to bottom
    Then Country: Some("AR") precedes fruit: None
    And UI: Some("GPUI") precedes Language: None
    And the final line reads “This is other text.”
    And the empty phone input uses the prompt “Your phone number” within its available width

  Scenario: Read the Title prefix choices
    Given Title prefix shows UI: GPUI
    When I open Title prefix
    Then GPUI, Iced, egui, Makepad, Slint, QT, ImGui, Cocoa and WinUI appear in order

  Scenario: Read the limited menu
    Given Menu height shows UI: GPUI
    When I open Menu height
    Then the scrollable menu contains GPUI, Iced, egui, Makepad, Slint, QT, ImGui, Cocoa and WinUI in order
    And the menu height limit is six times the root font size

  Scenario: Change the limited menu independently
    Given Title prefix and Menu height both show UI: GPUI
    When I choose Cocoa in Menu height
    Then Menu height reads UI: Cocoa while Title prefix still reads UI: GPUI
    And Values still shows UI: Some("GPUI")

  Scenario: Confirm the country search result
    Given Japan is the only matching row
    When I choose Japan
    Then the trigger reads Japan (JP) and Values shows Country: Some("JP")
