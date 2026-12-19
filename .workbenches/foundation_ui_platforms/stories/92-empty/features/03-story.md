# Empty — Gallery acceptance

## Context

Kit registers EmptyStory. Compare all nine sections in Local and signed Server modes.

## Actions

Choose Clear search. Choose Import sample.

## Scope

Use the [19 gallery cases](#scenarios) for exact text and actions.

## Laws

- L1. Default, Search and Custom content keep separate values.

## Invariants

- I1. A search never changes the project in Default.

<!-- kit-reference-start -->
## Kit reference for Empty

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/empty_story.rs`.

Page title — **Empty**

Page description — “Compose empty states with icons, avatars, actions, and custom content.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | A named header, multiple actions, and an extra child below the content. Actions update this example. |
| Outline | Add a border through Styled; the component already supplies the dashed treatment. |
| Background | A semantic background can blend an empty state into its surrounding surface. |
| Avatar | Default media keeps the Avatar component's own size and appearance. |
| Avatar group | Compose AvatarGroup inside the same media slot; no new Empty variant is needed. |
| Search | The parent owns search state. Clear the query or search for Design, Website, or Mobile to show results. |
| Custom content | An existing Input can live in EmptyContent, with rich supporting content beneath it. |
| Constrained layout | Refine each named slot independently. Long text wraps in this compact, leading-aligned panel. |
| Minimal | Media and content slots are optional. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Folder](../../../design/kit-icons/folder.svg) · [HardDrive](../../../design/kit-icons/hard-drive.svg) · [Bell](../../../design/kit-icons/bell.svg) · [RotateCw](../../../design/kit-icons/rotate-cw.svg) · [Plus](../../../design/kit-icons/plus.svg) · [Search](../../../design/kit-icons/search.svg) · [Inbox](../../../design/kit-icons/inbox.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/folder.svg" width="24" height="24" alt="Folder"> | Folder | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/hard-drive.svg" width="24" height="24" alt="HardDrive"> | HardDrive | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/bell.svg" width="24" height="24" alt="Bell"> | Bell | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/rotate-cw.svg" width="24" height="24" alt="RotateCw"> | RotateCw | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/plus.svg" width="24" height="24" alt="Plus"> | Plus | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/search.svg" width="24" height="24" alt="Search"> | Search | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/inbox.svg" width="24" height="24" alt="Inbox"> | Inbox | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/29-empty.jpg](../../../design/explorer-review/reference/light/29-empty.jpg) | 1141 × 1399 | 203, 524, 616, 864, 956, 1245, 1337 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 29-empty](../../../design/explorer-review/reference/light/29-empty.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Empty | 272 | 62 | 69 | 21 |
| Compose empty states with icons, avatars, actions, and custom content. | 272 | 100 | 523 | 15 |
| Default | 272 | 156 | 51 | 12 |
| No projects yet | 649 | 312 | 97 | 14 |
| You haven't created any projects yet. Get started by | 529 | 343 | 334 | 14 |
| creating your first project. | 615 | 366 | 166 | 14 |
| Create project | 591 | 409 | 91 | 14 |
| Import sample | 714 | 409 | 92 | 14 |
| Learn more | 662 | 454 | 72 | 10 |
| Outline | 272 | 568 | 50 | 13 |
| Cloud storage is empty | 624 | 712 | 149 | 14 |
| Upload files to your cloud storage to access them | 537 | 743 | 318 | 14 |
| anywhere. | 666 | 767 | 64 | 13 |
| Upload files... | 655 | 805 | 86 | 14 |
| Background | 272 | 909 | 85 | 15 |
| No notifications | 648 | 1080 | 100 | 11 |
| You're all caught up. New notifications will appear here. | 520 | 1111 | 352 | 14 |
| Avatar | 272 | 1290 | 45 | 12 |

</details>

### Create a project from the empty state

The default panel offers Create project and Import sample. Import sample adds Starter project. Learn more opens https://gpui-kit.com/docs/getting-started.

[See the scenarios for The empty project state offers a create action](#scenario-reference-1).

### Open Empty from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/29-empty.jpg)

The desktop sidebar places **Empty** at position 29, counting Introduction as the first page.
Searching for `empty` leaves only **Empty**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

The search field for projects initially contains Archive. It exposes Clear and Clear search. The separate page search starts empty. The last button reads 添加文件….

### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Custom content, empty page query | Search pages… |
| Default, description | You haven't created any projects yet. Get started by creating your first project. |
| Outline, description | Upload files to your cloud storage to access them anywhere. |
| Outline, action | Upload files… |
| Upload files dialog | Connect your file picker to this action to choose files for upload. |
| Avatar, heading | Alex is offline |
| Avatar, description | You can leave a message for Alex to read when they're back. |
| Avatar, action | Leave a message… |
| Message Alex dialog | Your message composer can open here while the empty state stays in the background. |
| Avatar group, heading | No team members |
| Avatar group, description | Invite your team to collaborate on this project. |
| Avatar group, action | Invite members… |
| Invite members dialog | Your invitation form can compose the existing Input and Button components here. |
| Search, no result | No projects found |
| Search, recovery | Try a different search or clear the query to see all projects. |
| Custom content, heading | Looking for a project? |
| Custom content, description | The page you're looking for doesn't exist. Try searching for another page. |
| Custom content, help | Need help? |
| Custom content, link | Read the documentation |
| Constrained layout, heading | 还没有共享文件 |
| Constrained layout, description | 将文件添加到此项目后，团队成员就能在这里查看、讨论和继续编辑。较长的说明也应该完整显示。 |
| 添加文件 dialog | 选择要与团队共享的文件。 |
| Minimal, heading | No recent activity |
| Minimal, description | New activity will appear here. |

The action in Outline opens Upload files. The individual avatar opens Message Alex through Leave a message….
The group opens Invite members through Invite members…. Keep each dialog message with its own action.
Keep the entire Chinese description visible in the constrained example. Let it wrap within the frame.


### Refresh the empty notification list

[See the scenarios for Refreshing an empty list preserves the empty state](#scenario-reference-2).


### Distinguish the single and grouped portraits

Kit `empty_story.rs` uses Alex Morgan from portrait 5518 for Alex is offline.
The Avatar group repeats Alex Morgan first, then Taylor Lee from 28998859 and Sam Chen from 20092316.
Keep that order and the three identities when the portraits overlap.

### Compare the lower examples at 1600 × 1200

Center three overlapping circular portraits above No team members. Keep the invitation action below the description.
The Archive field spans x 288–1566. Put the search symbol on the left and the clear symbol on the right.
Center No projects found, the explanation and Clear search below that field.
In Custom content, center the narrower Search pages… field at x 735–1118.
Place Need help? beside the underlined Read the documentation link below it.
The constrained card centers on the page. Align its Inbox symbol, Chinese text and button to the left inside the card.
Minimal centers two lines without any symbol or action.

### Kit window at 1600 × 1200

![Avatar group precedes the Search example with Archive in its field.](../../../design/explorer-review/reference/states/kit-empty-mid.png)

![Custom content, Constrained layout and Minimal end the page.](../../../design/explorer-review/reference/states/kit-empty-end.png)

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Empty in the component gallery

  Rule: Default shows No projects yet with Create project, Import sample and Learn more

    Scenario: Open Empty
      Given I have the component gallery open
      When I open Empty
      Then Default shows No projects yet with Create project, Import sample and Learn more
      And Outline, Background, Avatar, Avatar group, Search, Custom content, Constrained layout and Minimal follow

  Rule: Untitled project replaces the empty message

    Scenario: Choose Create project
      Given no projects exist
      When I choose Create project
      Then Untitled project replaces the empty message

  Rule: No projects yet, Create project, Import sample and Learn more replace the project and Reset example

    Scenario: Choose Reset example
      Given a project exists
      When I choose Reset example
      Then No projects yet, Create project, Import sample and Learn more replace the project and Reset example

  Rule: Starter project replaces the empty message

    Scenario: Choose Import sample
      Given no projects exist
      When I choose Import sample
      Then Starter project replaces the empty message

  Rule: Upload files says "Connect your file picker to this action to choose files for upload."

    Scenario: Choose Upload files…
      Given the outlined cloud storage example is empty
      When I choose Upload files…
      Then Upload files says "Connect your file picker to this action to choose files for upload."

  Rule: A notification reads No new notifications and the panel still says No notifications

    Scenario: Choose Refresh
      Given No notifications is visible
      When I choose Refresh
      Then a notification reads No new notifications and the panel still says No notifications

  Rule: Message Alex says "Your message composer can open here while the empty state stays in the background."

    Scenario: Choose Leave a message…
      Given Alex is offline
      When I choose Leave a message…
      Then Message Alex says "Your message composer can open here while the empty state stays in the background."

  Rule: Invite members says "Your invitation form can compose the existing Input and Button components here."

    Scenario: Choose Invite members…
      Given the avatar group shows no team members
      When I choose Invite members…
      Then Invite members says "Your invitation form can compose the existing Input and Button components here."

  Rule: No projects found replaces the three projects and offers Clear search

    Scenario: Search for Archive
      Given I cleared Archive and see Design system, Website and Mobile app
      When I search for Archive
      Then No projects found replaces the three projects and offers Clear search

  Rule: The query clears and focus returns to Search projects…

    Scenario: Choose Clear search
      Given I created Untitled project and Archive has no results
      When I choose Clear search
      Then the query clears and focus returns to Search projects…
      And Design system, Website and Mobile app return in order while Untitled project stays in Default

  Rule: Search pages… contains guide

    Scenario: Type guide in Search pages…
      Given the empty Search pages… field has focus in Custom content
      And Search projects… contains Archive
      When I type guide
      Then Search pages… contains guide
      And Search projects… still contains Archive
      And Need help? and Read the documentation remain below the page field

  Rule: The application requests https://gpui-kit.com/docs/getting-started exactly once

    Scenario: Choose Read the documentation
      Given Search pages… contains guide and Search projects… contains Archive
      And Read the documentation follows Need help? below the page field
      And no link request is pending
      When I choose Read the documentation
      Then the application requests https://gpui-kit.com/docs/getting-started exactly once

  Rule: 还没有共享文件 appears above "将文件添加到此项目后，团队成员就能在这里查看、讨论和继续编辑。较长的说明也应该完整显示。"

    Scenario: Read the constrained message
      Given the narrow panel is visible
      When I read the constrained message
      Then 还没有共享文件 appears above "将文件添加到此项目后，团队成员就能在这里查看、讨论和继续编辑。较长的说明也应该完整显示。"
      And the description wraps above 添加文件… inside the left-aligned panel at most 20 root font sizes wide

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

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

  Rule: Read the Search sample. The field contains Archive and No projects found offers Clear search independently of No projects yet

    Scenario: Read the Search sample
      Given the page has just opened
      When I read the Search sample
      Then the field contains Archive and No projects found offers Clear search independently of No projects yet

  Rule: Search projects… appears above Design system, Website and Mobile app

    Scenario: Clear the project search field
      Given the search contains Archive
      When I clear the project search field
      Then Search projects… appears above Design system, Website and Mobile app
      And the field keeps focus and there is no Next action

  Rule: Only Website remains with a Folder icon and no Clear search action

    Scenario: Search for wEb
      Given the project search is empty
      When I search for wEb
      Then only Website remains with a Folder icon and no Clear search action

  Rule: The dialog title reads 添加文件 and the message reads 选择要与团队共享的文件。

    Scenario: Choose 添加文件…
      Given the shared files example is visible
      When I choose 添加文件…
      Then the dialog title reads 添加文件 and the message reads 选择要与团队共享的文件。

  Rule: The example still says 还没有共享文件

    Scenario: Dismiss 添加文件
      Given the 添加文件 dialog is open
      When I dismiss 添加文件
      Then the example still says 还没有共享文件

  Rule: Alex Morgan, Taylor Lee and Sam Chen appear together in that order

    Scenario: Inspect the invitation group
      Given Avatar group follows the single avatar
      When I scroll the group into view
      Then Alex Morgan, Taylor Lee and Sam Chen appear together in that order
      And “No team members” appears above “Invite your team to collaborate on this project.”
      And the small Invite members… button has a leading plus

  Rule: No projects found replaces Website and Clear search appears

    Scenario: Keep the trailing space in the project query
      Given wEb shows only Website and Search pages… contains guide
      When I type one space after wEb
      Then No projects found replaces Website and Clear search appears
      And Search pages… still contains guide

  Rule: “No recent activity” appears above “New activity will appear here.”

    Scenario: Read Minimal
      Given Constrained layout is visible
      When I scroll to Minimal
      Then “No recent activity” appears above “New activity will appear here.”
      And this example has no media, input, link or button
```

<!-- gallery-cases-end -->

```gherkin
Feature: Empty — Gallery acceptance
  Rule: Each example keeps its own state
    Scenario: Restore results
      Given I open Empty with Archive in Search
      When I choose Clear search
      Then Design system, Website and Mobile app return in order with focus in Search projects…

    Scenario: Keep the query
      Given I open Empty with Archive in Search
      When I choose Import sample
      Then Default says Starter project and Search still contains Archive
```

<a id="scenario-reference-1"></a>

### Kit reference – The empty project state offers a create action

```gherkin
Rule: The empty project state offers a create action
Scenario: Create a project from the empty state
  Given the project area says "No projects yet"
  When I choose Create project
  Then the project area shows Untitled project
  And the empty prompt disappears
```

<a id="scenario-reference-2"></a>

### Kit reference – Refreshing an empty list preserves the empty state

```gherkin
Rule: Refreshing an empty list preserves the empty state
Scenario: Keep the empty list after a refresh
  Given Background shows "No notifications"
  And the description reads "You're all caught up. New notifications will appear here."
  When I activate Refresh with the clockwise arrow
  Then the notification reads "No new notifications"
  And the empty list remains visible
```

## Kit sections and images

[Section measurements and visual checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default, Outline and Background | Folder marks the project state. HardDrive marks cloud storage. Bell marks notifications. RotateCw precedes Refresh. |
| Additional examples after scrolling | Plus belongs on the avatar group action. Search leads the search fields. Show Folder on matching rows only and Inbox in Constrained layout. |

### Light · Default, Outline, Background, Avatar heading and description

[![Light · Default, Outline, Background, Avatar heading and description](../../../design/explorer-review/reference/light/29-empty.jpg)](../../../design/explorer-review/reference/light/29-empty.jpg)

<!-- end Kit sections -->

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Default | Reset example restores the initial actions. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L91-L172) |
| Outline | Upload files opens from the dashed panel. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L175-L209) |
| Background | Refresh remains readable against the background. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L212-L243) |
| Avatar | Leave a message opens Message Alex. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L246-L280) |
| Avatar group | Invite members opens the invitation dialog. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L283-L319) |
| Search | Clear search restores results. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L322-L377) |
| Custom content | The embedded input accepts text. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L380-L415) |
| Constrained layout | Long text wraps without covering the action. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L418-L457) |
| Minimal | Missing media leaves no empty icon. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L460-L471) |
