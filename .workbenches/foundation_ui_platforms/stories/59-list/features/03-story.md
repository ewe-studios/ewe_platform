# List — Story

<!-- kit-reference-start -->
## Kit reference for List

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/list_story.rs`.

Page title — **List**

Page description — “A list displays a series of items.”

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Folder](../../../design/kit-icons/folder.svg)

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/41-list.jpg](../../../design/explorer-review/reference/light/41-list.jpg) | 1141 × 1399 | 192, 225, 1353 |

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `escape` | Cancel | Shared | `component/src/list/list.rs#L30` |
| `enter` | Confirm | Shared | `component/src/list/list.rs#L31` |
| `up` | Select Up | Shared | `component/src/list/list.rs#L41` |
| `down` | Select Down | Shared | `component/src/list/list.rs#L42` |

### Keep the search within industry groups during loading

Match any part of a company name regardless of case. Keep each match under its industry. Names vary between sessions.
Go To offers Top, Selected, Section 5, Row 1 and Bottom in that order.
The numbered destination centers the second row of the sixth section. Top and Bottom target the first and last items.
With lazy loading active, allow one second per batch of 200. Stop loading at 6,000 total companies.

```gherkin
Scenario: Keep the search within industry groups during loading
  Given I search for part of a visible company name with reversed letter case
  When I reach the loading boundary with Lazy Load active
  Then the list retains my query when the next batch arrives
  And each visible company name contains the query regardless of case
  And each new match appears with its own industry
```

### Open List from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/41-list.jpg)

The desktop sidebar places **List** at position 41, counting Introduction as the first page.
The filter `list` returns DescriptionList, List, VirtualList in that order. Initially it opens DescriptionList.

```gherkin
Scenario: Choose List among matching titles
  Given the sidebar search contains "list"
  When I choose the row named "List"
  Then the highlighted row, heading and status name all read "List"
  And the sidebar search still contains "list"
  And the body shows the List example
```
<!-- kit-reference-end -->

## Context

Follow a visible example from the component explorer.

The gallery registers [ListStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L107). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L705).

## Verbs (actions)

- Choose “Section 5, Row 1” from Go To.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- Harbor Labs appears at the center and Veum Group stays selected.

## Invariants

- Selection identifies a record independently of the viewport offset.

## Scenarios

```gherkin
Rule: Harbor Labs appears at the center and Veum Group stays selected

  Scenario: Harbor Labs appears at the center and Veum Group stays selected
    Given Harbor Labs follows Rippin and Yost and Sons in section 5
    And Veum Group is selected and enough rows follow for centering
    When I choose “Section 5, Row 1” from Go To
    Then Harbor Labs appears at the center of the list without changing the selection
```

```gherkin
Rule: The first row becomes visible again

  Scenario: The first row becomes visible again
    Given The List example is at the bottom with the Go To menu open
    When I choose Top
    Then The first row becomes visible again
```

## Gallery acceptance checks

- **Scroll commands**. Check the four named scroll targets below. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L777)
- **List options**. Check the search, selection, progress, lazy load and drag choices below. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L792)
- **Top**. Choose Top and check that the first row is visible. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L777)
- **Selected**. Choose Selected and check that the selected row is visible. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L777)
- **Section 5 Row 1**. Choose Section 5, Row 1 and check that the second company in Program Development is centered. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L777)
- **Bottom**. Choose Bottom and check that the last row is visible. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L777)
- **Selectable**. Turn Selectable off. Clicking a row no longer changes selection. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L792)
- **Searchable**. Turn Searchable off. The search control disappears. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L792)
- **Loading**. Turn Loading on and check the loading display. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L792)
- **Lazy load**. With Lazy Load enabled, scroll to the end and observe the appended records. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L792)
- **Draggable**. Turn Draggable on and move a row. Check the resulting order. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/list_story.rs#L792)

## Kit sections and images

Kit starts with 100 generated companies and updates the prices once. The five-company example and Harbor Labs use controlled data.

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Search and sections | Search leads the filter. A muted Folder precedes each industry heading. Preserve the section number and the price and trend columns separately. |

### Light · GoTo and Options, Search, industry section headers, company rows and totals

[![Light · GoTo and Options, Search, industry section headers, company rows and totals](../../../design/explorer-review/reference/light/41-list.jpg)](../../../design/explorer-review/reference/light/41-list.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

[Measured layout and content by section](../checks/04-acceptance/visuals.md) apply to both delivery modes.
