Feature: Settings in the component gallery

  Scenario: Open Settings
    Given I have the component gallery open
    When I open Settings
    Then Preferences contains General and Application contains Software Update and About
    And Outline is the initial group style
    And Open General › Font, Reveal Line Height, Reveal Auto Update and Search "update" appear above the settings

  Scenario: Read Appearance
    Given General is visible
    When I read Appearance
    Then Dark Mode is off in light mode, Auto Switch Theme is unchecked and resettable is on
    And Group Variant offers Normal, Outline and Fill and Group Size offers Medium, Small and XSmall

  Scenario: Choose Open General › Font
    Given another group is open
    When I choose Open General › Font
    Then Font appears with Font Family, Font Size and Line Height
    And the footer reads "Font preferences apply to this story only."

  Scenario: Choose Reveal Line Height
    Given Font is offscreen
    When I choose Reveal Line Height
    Then General becomes current and Line Height scrolls into view with a tint
    And the keyboard focus stays on the initiating control

  Scenario: Choose Reveal Auto Update
    Given General is open
    When I choose Reveal Auto Update
    Then Software Update becomes current and Auto Update scrolls into view inside Updates
    And the row gains a tint without taking the keyboard focus

  Scenario: Search for update
    Given General is visible
    When I search for update
    Then only Application and Software Update remain with Updates, Enable Notifications and Auto Update
    And the search field reads update and both switches stay on

  Scenario: Clear the search
    Given the update results are visible
    When I clear the search
    Then the full settings navigation returns without resetting any values

  Scenario: Choose Courier New
    Given the font starts at Arial
    When I choose Courier New
    Then the setting reports Courier New without changing the surrounding application font

  Scenario: Try to increase Font Size
    Given Font Size is 72
    When I try to increase Font Size
    Then the value stays at 72 and Line Height stays unchanged

  Scenario: Try to decrease Line Height
    Given Line Height is 8
    When I try to decrease Line Height
    Then the value stays at 8 and Font Size stays unchanged

  Scenario: Choose Outline
    Given Group Variant is Normal
    When I choose Outline
    Then each group gains an outline while its values stay intact

  Scenario: Choose Compact
    Given Density is Comfortable
    When I choose Compact
    Then the custom field reports Compact and offers reset when reset is enabled

  Scenario: Reset the changed setting on General
    Given only Density has changed to Compact on General
    When I choose Reset All on General
    Then the field reads Comfortable again

  Scenario: Enable Disable Settings
    Given the other controls are editable
    When I enable Disable Settings
    Then Font Size and Line Height stop accepting edits while Foo and Disable Settings remain available

  Scenario: Release Disable Settings
    Given the settings are locked
    When I release Disable Settings
    Then Foo turns off and Font Size accepts an increase from 14 to 15

  Scenario: Toggle Auto Update
    Given Updates is visible
    When I toggle Auto Update
    Then Auto Update turns off and Enable Notifications stays on
    And Reset All restores both switches to on

  Scenario: Read Links
    Given About is open
    When I read Links
    Then GitHub Repository, Documentation and Website appear in that order below the centered GalleryVerticalEnd, GPUI Component and its description

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A collection of settings groups and items for the application. |

  Scenario: Inspect Foo
    Given Disable Settings is on
    When I inspect Foo
    Then Foo reflects the same lock state

  Scenario: Search for Bar
    Given the settings search is empty
    When I search for Bar
    Then only Foo appears in General under Other and the lock stays off

  Scenario: Choose Fill
    Given the font group uses Outline
    When I choose Fill
    Then a filled surface replaces the outline without changing the font settings

  Scenario: Choose Normal
    Given Fill is selected
    When I choose Normal
    Then the group returns to the plain layout with its values intact

  Scenario: Read Font and Other before editing
    Given General opens with its original values
    When I inspect Font and Other
    Then Font Family shows Arial, Font Size shows 14 and Line Height shows 12
    And CLI Path appears above its description and the full-width input reads /usr/local/bin/bash

  Scenario: Edit the command path
    Given Disable Settings is off
    When I replace the CLI Path value with /bin/sh
    Then CLI Path reads /bin/sh

  Scenario: Lock the command path
    Given Disable Settings is on and CLI Path reads /bin/sh
    When I try to type in CLI Path
    Then the unavailable field keeps /bin/sh

  Scenario: Reset the command path
    Given CLI Path is the only changed value on General and resets are enabled
    When I choose Reset All on General
    Then CLI Path returns to /usr/local/bin/bash

  Scenario: Open Repository...
    Given About shows the Links group
    When I choose Repository...
    Then the requested destination is https://github.com/longbridge/gpui-kit

  Scenario: Open Rust Docs...
    Given About shows the Links group
    When I choose Rust Docs...
    Then the requested destination is https://docs.rs/gpui-component

  Scenario: Open Website...
    Given About shows the Links group
    When I choose Website...
    Then the requested destination is https://gpui-kit.com/
