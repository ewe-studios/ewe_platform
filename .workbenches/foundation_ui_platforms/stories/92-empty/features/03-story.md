# Empty — Gallery acceptance

<!-- kit-reference-start -->
## Kit reference for Empty

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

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

```gherkin
Rule: The empty project state offers a create action
Scenario: Create a project from the empty state
  Given the project area says "No projects yet"
  When I choose Create project
  Then the project area shows Untitled project
  And the empty prompt disappears
```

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

```gherkin
Rule: Refreshing an empty list preserves the empty state
Scenario: Keep the empty list after a refresh
  Given Background shows "No notifications"
  And the description reads "You're all caught up. New notifications will appear here."
  When I activate Refresh with the clockwise arrow
  Then the notification reads "No new notifications"
  And the empty list remains visible
```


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

## Context

Kit registers EmptyStory. Compare all nine sections in Local and signed Server modes.

## Actions

Choose Clear search. Choose Import sample.

## Scope

Use the [19 gallery cases](../checks/04-acceptance/gallery.feature) for exact text and actions.

## Laws

- L1. Default, Search and Custom content keep separate values.

## Invariants

- I1. A search never changes the project in Default.

## Scenarios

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

## Kit sections and images

[Section measurements and visual checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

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
