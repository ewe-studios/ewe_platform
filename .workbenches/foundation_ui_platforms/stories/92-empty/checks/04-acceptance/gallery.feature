Feature: Empty in the component gallery

  Scenario: Open Empty
    Given I have the component gallery open
    When I open Empty
    Then Default shows No projects yet with Create project, Import sample and Learn more
    And Outline, Background, Avatar, Avatar group, Search, Custom content, Constrained layout and Minimal follow

  Scenario: Choose Create project
    Given no projects exist
    When I choose Create project
    Then Untitled project replaces the empty message

  Scenario: Choose Reset example
    Given a project exists
    When I choose Reset example
    Then No projects yet, Create project, Import sample and Learn more replace the project and Reset example

  Scenario: Choose Import sample
    Given no projects exist
    When I choose Import sample
    Then Starter project replaces the empty message

  Scenario: Choose Upload files…
    Given the outlined cloud storage example is empty
    When I choose Upload files…
    Then Upload files says "Connect your file picker to this action to choose files for upload."

  Scenario: Choose Refresh
    Given No notifications is visible
    When I choose Refresh
    Then a notification reads No new notifications and the panel still says No notifications

  Scenario: Choose Leave a message…
    Given Alex is offline
    When I choose Leave a message…
    Then Message Alex says "Your message composer can open here while the empty state stays in the background."

  Scenario: Choose Invite members…
    Given the avatar group shows no team members
    When I choose Invite members…
    Then Invite members says "Your invitation form can compose the existing Input and Button components here."

  Scenario: Search for Archive
    Given I cleared Archive and see Design system, Website and Mobile app
    When I search for Archive
    Then No projects found replaces the three projects and offers Clear search

  Scenario: Choose Clear search
    Given I created Untitled project and Archive has no results
    When I choose Clear search
    Then the query clears and focus returns to Search projects…
    And Design system, Website and Mobile app return in order while Untitled project stays in Default

  Scenario: Type guide in Search pages…
    Given the empty Search pages… field has focus in Custom content
    And Search projects… contains Archive
    When I type guide
    Then Search pages… contains guide
    And Search projects… still contains Archive
    And Need help? and Read the documentation remain below the page field

  Scenario: Choose Read the documentation
    Given Search pages… contains guide and Search projects… contains Archive
    And Read the documentation follows Need help? below the page field
    And no link request is pending
    When I choose Read the documentation
    Then the application requests https://gpui-kit.com/docs/getting-started exactly once

  Scenario: Read the constrained message
    Given the narrow panel is visible
    When I read the constrained message
    Then 还没有共享文件 appears above "将文件添加到此项目后，团队成员就能在这里查看、讨论和继续编辑。较长的说明也应该完整显示。"
    And the description wraps above 添加文件… inside the left-aligned panel at most 20 root font sizes wide

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Compose empty states with icons, avatars, actions, and custom content. |
      | Default | A named header, multiple actions, and an extra child below the content. Actions update this example. |
      | Outline | Add a border through Styled; the component already supplies the dashed treatment. |
      | Background | A semantic background can blend an empty state into its surrounding surface. |
      | Avatar | Default media keeps the Avatar component's own size and appearance. |
      | Avatar group | Compose AvatarGroup inside the same media slot; no new Empty variant is needed. |
      | Search | The parent owns search state. Clear the query or search for Design, Website, or Mobile to show results. |
      | Custom content | An existing Input can live in EmptyContent, with rich supporting content beneath it. |
      | Constrained layout | Refine each named slot independently. Long text wraps in this compact, leading-aligned panel. |
      | Minimal | Media and content slots are optional. |

  Scenario: Read the Search sample
    Given the page has just opened
    When I read the Search sample
    Then the field contains Archive and No projects found offers Clear search independently of No projects yet

  Scenario: Clear the project search field
    Given the search contains Archive
    When I clear the project search field
    Then Search projects… appears above Design system, Website and Mobile app
    And the field keeps focus and there is no Next action

  Scenario: Search for wEb
    Given the project search is empty
    When I search for wEb
    Then only Website remains with a Folder icon and no Clear search action

  Scenario: Choose 添加文件…
    Given the shared files example is visible
    When I choose 添加文件…
    Then the dialog title reads 添加文件 and the message reads 选择要与团队共享的文件。

  Scenario: Dismiss 添加文件
    Given the 添加文件 dialog is open
    When I dismiss 添加文件
    Then the example still says 还没有共享文件

  Scenario: Inspect the invitation group
    Given Avatar group follows the single avatar
    When I scroll the group into view
    Then Alex Morgan, Taylor Lee and Sam Chen appear together in that order
    And “No team members” appears above “Invite your team to collaborate on this project.”
    And the small Invite members… button has a leading plus

  Scenario: Keep the trailing space in the project query
    Given wEb shows only Website and Search pages… contains guide
    When I type one space after wEb
    Then No projects found replaces Website and Clear search appears
    And Search pages… still contains guide

  Scenario: Read Minimal
    Given Constrained layout is visible
    When I scroll to Minimal
    Then “No recent activity” appears above “New activity will appear here.”
    And this example has no media, input, link or button
