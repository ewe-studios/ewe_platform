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

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/folder.svg" width="24" height="24" alt="Folder"> | Folder | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/search.svg" width="24" height="24" alt="Search"> | Search | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/inbox.svg" width="24" height="24" alt="Inbox"> | Inbox | 24 × 24 | 2 |

</details>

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
Rule: Industry search preserves its groups during loading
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
Rule: The exact List title opens the list gallery
Scenario: Choose List among matching titles
  Given the sidebar search contains "list"
  When I choose the row named "List"
  Then the highlighted row, heading and status name all read "List"
  And the sidebar search still contains "list"
  And the body shows the List example
```

### Read the visible companies by section

The [original List image](../../../design/explorer-review/reference/light/41-list.jpg) uses generated companies. Compare these rows within that image.
The panel spans x=271–1124 and y=192–1353. The search row ends at y=225.
The folder starts near x=289. The heading starts near x=310. Company names start near x=289.
The price starts near x=969. The percentage ends near x=1102. Align all three values on the same row.
Negative percentages use red. Positive percentages use green. Both show two decimal places.
The top coordinates below describe visible text in pixels. Keep 36 pixels between consecutive company rows.

| Section | Industry | Company | Price | Change | Top |
| --- | --- | --- | ---: | ---: | ---: |
| 1 | Staffing and Recruiting | Feeney and Hartmann Group | 951.77 | -11.12% | 273 |
| 1 | Staffing and Recruiting | Veum Group | 66.80 | 31.78% | 309 |
| 4 | Commercial Real Estate | Brekke and Witting Group | 743.29 | -16.81% | 415 |
| 5 | Program Development | Rippin and Yost and Sons | 240.26 | 30.28% | 521 |
| 6 | Fine Art | Littel and Harris Group | 451.83 | -49.87% | 627 |
| 7 | Printing | Ortiz Inc | 325.11 | -66.98% | 733 |
| 7 | Printing | Hand and Rippin LLC | 724.78 | -94.14% | 769 |
| 7 | Printing | Stiedemann LLC | 548.54 | -71.94% | 805 |
| 8 | Education Management | Marks and Morar Inc | 696.07 | 11.70% | 911 |
| 8 | Education Management | Considine and Gleason and Sons | 361.33 | -13.51% | 947 |
| 9 | Higher Education | Ryan and Mante and Sons | 309.06 | -20.46% | 1053 |
| 10 | Writing and Editing | McDermott and Hessel Inc | 452.60 | 15.42% | 1159 |
| 10 | Writing and Editing | Veum Group | 40.19 | 29.78% | 1195 |
| 10 | Writing and Editing | D'Amore and Gerlach and Sons | 855.77 | 17.33% | 1231 |
| 11 | Chemicals | Lockman LLC | 799.58 | 20.85% | 1337 |

Keep the section numbers even when they skip values. Each complete section ends with “Total N items in section.”
The eight visible totals are 2, 1, 1, 1, 3, 2, 1 and 3. The image cuts off the Chemicals footer.

```gherkin
Rule: Company rows keep their group identity during local moves
Scenario: Keep two identically named companies in their own groups
  Given the list contains the two Veum Group rows in the original image
  When I search for "vEuM"
  Then Staffing and Recruiting retains Veum Group at 66.80 with 31.78%
  And Writing and Editing retains Veum Group at 40.19 with 29.78%
  And each footer counts only matching rows in its own industry

Scenario: Move a row down within Printing
  Given Draggable is on and Printing contains the three rows in the image
  When I drop Ortiz Inc on the lower half of Stiedemann LLC
  Then the order is Hand and Rippin LLC, Stiedemann LLC, Ortiz Inc
  And Ortiz Inc is selected with 325.11 and -66.98%
  And the footer still counts three companies
```

Options lists Selectable, Searchable, Loading, Lazy Load and Draggable in order. The last three start off.
An upper-half drop inserts before the target. A lower-half drop inserts after it.
Show no insertion mark for either gap immediately beside the dragged row. Releasing outside clears the mark.
Kit source — `crates/story/src/stories/list_story.rs` lines 247–278, 310–339, 391–519 and 596–613.

### Symbols by state

Place [Search](../../../design/kit-icons/search.svg) at the start of the query field. The default empty view uses [Inbox](../../../design/kit-icons/inbox.svg). Keep the [Folder](../../../design/kit-icons/folder.svg) outline for industry headings.

Kit source under `crates/component/src` — `list/list.rs`.

### Live Kit observation on Mac

Searching List selects DescriptionList first. Select the second matching row to read List. VirtualList follows it.
One live company reads Osinski Inc. Treat that name as a sample. Keep the current industry and company together when filtering.


### Follow the company rows across groups

Kit `list_story.rs` starts with 100 generated companies. Use the pictured names only for that capture.
Search matches part of a company name without regard to case. Spaces count. Industry text alone does not qualify a company.
The folder, industry and section number have eight-pixel gaps. Keep the original section number when preceding groups disappear.
Each footer reads “Total N items in section.” Replace N with the visible group count. Leave four pixels above and 20 below.

Leave eight pixels inside the list. Each row adds eight pixels horizontally and four vertically.
Keep the name on one line up to 500 pixels wide. Give price and change 65 pixels each, with eight-pixel gaps.
Align the 12-pixel change at the right. Use green for gains, red for losses and normal text for zero.

Selectable and Searchable start on. Loading, Lazy Load and Draggable start off.
Go To offers Top, Selected, Section 5, Row 1 and Bottom. “Section 5, Row 1” is one command.
It centers the second row of the sixth section when present.

```gherkin
Rule: Company lists support section moves and filtering during loading
Scenario: Move a company across sections
  Given Draggable is on and I hold a company over the upper half of a different section's row
  And a rounded blue line two pixels thick appears five pixels above the target
  When I release the company
  Then it precedes the target and becomes selected
  And both section counts reflect the move

Scenario: Drop after a company
  Given I hold a nonadjacent company over the lower half of a row
  When I release at the blue line below the row
  Then the company follows that row

Scenario: Filter during a pending load
  Given Lazy Load is on and the list reaches the 150-row loading threshold
  When I change the query before the one-second delay ends
  Then the new batch adds 200 companies to the source list
  And the latest query limits which companies appear
```

Dropping into the same gap leaves the order unchanged. Rebuilding the search restores the original company grouping.
Stop requesting batches when the source contains at least 6,000 companies.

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
