Feature: Tabs in the component gallery

  Scenario: Open Tabs
    Given I have the component gallery open
    When I open Tabs
    Then Tabs, Underline, Pill, Outline and Folder start on Account
    And Profile is disabled only in Tabs, Pill and Outline
    And Segmented Tabs starts on Bot and Dynamic Tabs starts on Tab 0
    And the eight strips contain 8, 8, 8, 8, 7, 8, 3 and 2 tabs respectively
    And the toolbar reads "Size: Medium", "Max width: Unlimited" and "Options" in order
    And Underline Tabs, Pill Tabs, Outline Tabs, Segmented Tabs, Folder Tabs, Dynamic Tabs and Filling Space appear in order
    And the dynamic strip starts with Tab 0, Tab 1 and Tab 2 in order
    And Filling Space shows About selected before Profile

  Scenario: Choose Mail
    Given Account is current in Underline Tabs
    When I choose Mail
    Then Mail becomes active in Tabs, Underline, Pill, Outline and Folder
    And Appearance becomes current in Segmented Tabs and neither Filling Space item is active
    And the dynamic tab stays unchanged

  Scenario: Choose Profile
    Given Mail is current in a strip with Profile disabled
    When I choose Profile
    Then Mail remains active and Profile stays unavailable

  Scenario: Read the choices
    Given the maximum width menu is open
    When I read the choices
    Then Unlimited, 60px, 90px, 120px and 160px appear in order with one check

  Scenario: Choose 60px
    Given long captions are visible
    When I choose 60px
    Then Documents & Files ends in an ellipsis inside Pill and Outline with no close action
    And the current selection stays unchanged

  Scenario: Choose Unlimited
    Given width is limited to 60px
    When I choose Unlimited
    Then both Documents & Files captions grow beyond 60px and retain the full label

  Scenario: Choose Add Tab
    Given there are three dynamic tabs
    When I choose Add Tab
    Then Tab 3 appears after Tab 2, becomes active and scrolls into view

  Scenario: Choose Remove Last
    Given Tab 3 is active
    When I choose Remove Last
    Then Tab 3 disappears and Tab 2 becomes current

  Scenario: Add another tab
    Given Tab 3 has been removed
    When I add another tab
    Then Tab 4 becomes current without reusing Tab 3

  Scenario: Close Tab 0
    Given Tab 2 is current
    When I choose Close from the context menu of Tab 0
    Then Tab 1 precedes Tab 2 and Tab 2 stays current

  Scenario: Choose Close Others on Tab 1
    Given the strip contains Tab 0, Tab 1 and Tab 2
    When I choose Close Others on Tab 1
    Then only Tab 1 remains and it is active

  Scenario: Choose Close to the Right on Tab 1
    Given Tab 2 is active after Tab 0 and Tab 1
    When I choose Close to the Right on Tab 1
    Then only Tab 0 and Tab 1 remain in order and Tab 1 is active

  Scenario: Drag Tab 1 before Tab 0
    Given Tab 1 is active
    When I drag Tab 1 before Tab 0
    Then the new order is Tab 1, Tab 0, Tab 2 and the selected identity stays Tab 1

  Scenario: Choose an overflowed tab from More
    Given the window is narrow and More menu is on
    When I choose an overflowed tab from More
    Then the selected tab becomes visible and the previous tab loses its active mark

  Scenario: Widen the window
    Given the filling example has spare space
    When I widen the window
    Then the segments grow equally and their labels stay centered

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A set of layered sections of content—known as tab panels—that are displayed one at a time. |
      | Dynamic Tabs | Tabs can be added, removed, and composed with prefix and suffix content. Right-click a tab to close it, the others, or those to its right. Drag a tab onto another to move it before or after that tab. |
      | Filling Space | Segmented tabs can share the available width equally. |

  Scenario: Compare all Profile actions
    Given the shared selection starts at Account
    When I compare all Profile actions
    Then Profile is unavailable in Tabs, Pill and Outline and available in Underline, Folder and Filling Space
    And Bot is active before Calendar, Map, Appearance, Settings, About and License in Segmented Tabs

  Scenario: Choose Profile in Underline Tabs
    Given Account is active
    When I choose Profile in Underline Tabs
    Then Folder and Filling Space select Profile and Segmented Tabs selects Calendar

  Scenario: Press the close cross on the Profile folder
    Given Profile is active in Folder Tabs
    When I press the close cross on the Profile folder
    Then Profile stays in the strip and the tab count stays unchanged

  Scenario: Click the plus next to Folder Tabs
    Given the original eight folders are visible
    When I click the plus next to Folder Tabs
    Then no new folder appears and Dynamic Tabs retains its three tabs

  Scenario: Check the original overflow option
    Given Tabs has just opened
    When I open Options
    Then More menu is unchecked and the first strip still ends with Inbox and Ellipsis

  Scenario: Enable the overflow menu
    Given Options shows More menu unchecked and the first strip overflows
    When I choose More menu
    Then each of the first six strips has a More menu
    And the caret precedes Inbox and Ellipsis in Tabs
    And Dynamic Tabs and Filling Space have no More menu

  Scenario: Disable the overflow menu
    Given Options shows More menu checked and the first strip overflows
    When I choose More menu
    Then the overflow menu disappears and Inbox and Ellipsis remain

  Scenario: Use the first position in Filling Space
    Given Filling Space shows About before Profile with Profile selected
    When I choose About in Filling Space
    Then About becomes active there and Account becomes active in Tabs
    And Bot becomes active and Tab 0 remains active
