# List — Story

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

<!-- kit-reference-start -->
## Kit reference for List

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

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

[See the scenarios for Industry search preserves its groups during loading](#scenario-reference-1).

### Open List from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/41-list.jpg)

The desktop sidebar places **List** at position 41, counting Introduction as the first page.
The filter `list` returns DescriptionList, List, VirtualList in that order. Initially it opens DescriptionList.

[See the scenarios for The exact List title opens the list gallery](#scenario-reference-2).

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

[See the scenarios for Company rows keep their group identity during local moves](#scenario-reference-3).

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

[See the scenarios for Company lists support section moves and filtering during loading](#scenario-reference-4).

Dropping into the same gap leaves the order unchanged. Rebuilding the search restores the original company grouping.
Stop requesting batches when the source contains at least 6,000 companies.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: List in the component gallery

  Rule: The heading reads List above “A list displays a series of items.”

    Scenario: Open List
      Given I have the component gallery open
      When I open List
      Then the heading reads List above “A list displays a series of items.”
      And Go To and Options sit together above the bordered list on the right
      And the search icon and Search field sit above the first section inside the border
      And each industry heading has a folder, an industry name and its section number
      And each footer counts that section alone
      And no company starts selected and the empty search field reads Search...
      And company names align left and prices and percentages align in two separate columns on the right

  Rule: Feeney and Hartmann Group shows 951.77 and a red -11.12%

    Scenario: Read the Staffing and Recruiting section
      Given the five reference companies appear in the four visible industries
      When I read the Staffing and Recruiting section
      Then Feeney and Hartmann Group shows 951.77 and a red -11.12%
      And Veum Group follows with 66.80 and a green 31.78%
      And the footer reads “Total 2 items in section.”

  Rule: The price reads 40.00

    Scenario: Read its row
      Given a company has no change and a price of 40
      When I read its row
      Then the price reads 40.00
      And the change reads 0.00% in the normal text color

  Rule: The menu contains Top, Selected, “Section 5, Row 1” and Bottom in that order

    Scenario: Open Go To
      Given List has just opened
      When I open Go To
      Then the menu contains Top, Selected, “Section 5, Row 1” and Bottom in that order

  Rule: Selectable and Searchable are checked

    Scenario: Open Options
      Given List has just opened
      When I open Options
      Then Selectable and Searchable are checked
      And Loading, Lazy Load and Draggable are unchecked

  Rule: The first company appears at the top

    Scenario: Choose Top
      Given the first company is outside the visible area
      When I choose Top
      Then the first company appears at the top
      And the selected company and search text do not change

  Rule: Studio 2 returns as the only selected company with 40.00 and 0.00%

    Scenario: Choose Selected
      Given I search for Studio and select Studio 2 before going to Bottom
      When I choose Selected
      Then Studio 2 returns as the only selected company with 40.00 and 0.00%
      And the query and selection stay unchanged

  Rule: Choose Selected without a selection. The same rows stay in view and no row becomes selected

    Scenario: Choose Selected without a selection
      Given no company is selected and Harbor Labs is centered
      When I choose Selected without a selection
      Then the same rows stay in view and no row becomes selected

  Rule: Gallery 24 appears in Fine Art with 40.00 and 0.00%

    Scenario: Choose Bottom
      Given the jump example has 24 additional Fine Art companies after Littel and Harris Group
      When I choose Bottom
      Then Gallery 24 appears in Fine Art with 40.00 and 0.00%
      And the final section total is 25

  Rule: Only Veum Group appears in Staffing and Recruiting with 66.80 and 31.78%

    Scenario: Search for “  vEuM  ”
      Given the five company example is open
      When I search for “  vEuM  ”
      Then only Veum Group appears in Staffing and Recruiting with 66.80 and 31.78%
      And the group total is one and Veum Group is selected

  Rule: The empty result replaces every heading, row and total

    Scenario: Search for zzzz
      Given Veum Group is selected
      When I search for zzzz
      Then the empty result replaces every heading, row and total
      And no company remains selected

  Rule: Selection moves to Brekke and Witting Group across the empty groups

    Scenario: Press Down
      Given Veum Group is selected
      When I press Down
      Then selection moves to Brekke and Witting Group across the empty groups
      And the displayed numbers still belong to that company

  Rule: Selection wraps to the last visible company

    Scenario: Press Up
      Given the first row is selected
      When I press Up
      Then selection wraps to the last visible company

  Rule: Selection wraps to the first visible company

    Scenario: Press Down at the end
      Given the last row is selected
      When I press Down at the end
      Then selection wraps to the first visible company

  Rule: The selection clears and all five rows keep their values

    Scenario: Press Escape
      Given Veum Group is selected
      When I press Escape
      Then the selection clears and all five rows keep their values

  Rule: Veum Group stays selected and no company opens

    Scenario: Click the Fine Art company
      Given Veum Group is selected and Selectable is off
      When I click the Fine Art company
      Then Veum Group stays selected and no company opens

  Rule: The selection does not move

    Scenario: Press Down with selection disabled
      Given Selectable is off
      When I press Down with selection disabled
      Then the selection does not move

  Rule: The search field disappears and the same grouped rows remain

    Scenario: Turn Searchable off
      Given Searchable is on with an empty query
      When I turn Searchable off
      Then the search field disappears and the same grouped rows remain

  Rule: The search field returns above the rows

    Scenario: Turn Searchable on
      Given Searchable is off
      When I turn Searchable on
      Then the search field returns above the rows

  Rule: Three disabled placeholders each show two bars instead of company rows

    Scenario: Turn Loading on
      Given the five reference companies are visible with search enabled
      When I turn Loading on
      Then three disabled placeholders each show two bars instead of company rows
      And the search field stays visible

  Rule: Turn Loading off. The same five companies return in the four original groups with their original totals

    Scenario: Turn Loading off
      Given Loading is on
      When I turn Loading off
      Then the same five companies return in the four original groups with their original totals

  Rule: The list grows by exactly 200 records

    Scenario: Scroll near the end
      Given Lazy Load is on and all 200 new companies qualify for visible sections and the first refresh has finished
      When I scroll near the end
      Then the list grows by exactly 200 records
      And each previous record remains once with its earlier values

  Rule: Only that match joins the four matching companies

    Scenario: Scroll to the next batch
      Given Lazy Load is on with Group in Search and the next batch has one matching company in Fine Art
      When I scroll to the next batch
      Then only that match joins the four matching companies
      And the Fine Art count increases from one to two
      And the other section totals stay unchanged

  Rule: No new records appear

    Scenario: Reach the end of the list
      Given Lazy Load is off
      When I reach the end of the list
      Then no new records appear

  Rule: The dragged name reads Veum Group and one blue line marks the gap above the first row

    Scenario: Drag Veum Group above the center of the first company
      Given Draggable is on
      When I drag Veum Group above the center of the first company
      Then the dragged name reads Veum Group and one blue line marks the gap above the first row

  Rule: The previous insertion line disappears

    Scenario: Start another drag
      Given Draggable is on and a drag was released outside the list
      When I start another drag
      Then the previous insertion line disappears
      And the abandoned drag leaves the company order unchanged

  Rule: Veum Group appears first with 66.80 and 31.78%

    Scenario: Drop Veum Group before Feeney and Hartmann Group
      Given Draggable is on
      When I drop Veum Group before Feeney and Hartmann Group
      Then Veum Group appears first with 66.80 and 31.78%
      And the second row shows Feeney and Hartmann Group with 951.77 and -11.12%
      And the section total stays two

  Rule: Each company shows these values in order

    Scenario: Read the next five industry groups below Fine Art
      Given the complete reference company list is open
      When I read the next five industry groups below Fine Art
      Then each company shows these values in order
        | Section | Industry | Company | Price | Change |
        | 7 | Printing | Ortiz Inc | 325.11 | -66.98% |
        | 7 | Printing | Hand and Rippin LLC | 724.78 | -94.14% |
        | 7 | Printing | Stiedemann LLC | 548.54 | -71.94% |
        | 8 | Education Management | Marks and Morar Inc | 696.07 | 11.70% |
        | 8 | Education Management | Considine and Gleason and Sons | 361.33 | -13.51% |
        | 9 | Higher Education | Ryan and Mante and Sons | 309.06 | -20.46% |
        | 10 | Writing and Editing | McDermott and Hessel Inc | 452.60 | 15.42% |
        | 10 | Writing and Editing | Veum Group | 40.19 | 29.78% |
        | 10 | Writing and Editing | D'Amore and Gerlach and Sons | 855.77 | 17.33% |
        | 11 | Chemicals | Lockman LLC | 799.58 | 20.85% |

  Rule: Printing, Education Management, Higher Education and Writing and Editing show totals of 3, 2, 1 and 3

    Scenario: Compare the section footers
      Given the next five industries are visible
      When I compare the section footers
      Then Printing, Education Management, Higher Education and Writing and Editing show totals of 3, 2, 1 and 3
      And gains are green without a plus sign and losses are red with a minus sign

  Rule: Staffing and Recruiting shows 66.80 and 31.78%

    Scenario: Search for Veum
      Given two companies share the name Veum Group
      When I search for Veum
      Then Staffing and Recruiting shows 66.80 and 31.78%
      And Writing and Editing shows 40.19 and 29.78%
      And both totals are one and the first match is selected

  Rule: Only the Writing and Editing company becomes selected

    Scenario: Click the row priced 40.19
      Given both Veum Group rows are visible
      When I click the row priced 40.19
      Then only the Writing and Editing company becomes selected
      And the list remains open without a new window

  Rule: Search... returns and the original industries and counts return in order

    Scenario: Choose the clear button
      Given the search contains Veum
      When I choose the clear button
      Then Search... returns and the original industries and counts return in order
      And the first available row becomes selected

  Rule: Veum remains in the field and both matching companies retain their distinct values

    Scenario: Turn search back on
      Given Searchable is off after searching for Veum
      When I turn search back on
      Then Veum remains in the field and both matching companies retain their distinct values

  Rule: A centered inbox icon appears alone without text, group headings, totals or selected rows

    Scenario: Look at the empty result
      Given the query matches no company
      When I look at the empty result
      Then a centered inbox icon appears alone without text, group headings, totals or selected rows

  Rule: The filtered rows and scroll position stay unchanged

    Scenario: Choose Bottom with the filter applied
      Given the query hides every row of the final section
      When I choose Bottom with the filter applied
      Then the filtered rows and scroll position stay unchanged

  Rule: Only Veum Group retains the selection highlight

    Scenario: Right-click Feeney and Hartmann Group
      Given Veum Group is selected
      When I right-click Feeney and Hartmann Group
      Then only Veum Group retains the selection highlight
      And Feeney and Hartmann Group has no separate selection mark

  Rule: Veum Group remains the only selected company

    Scenario: Click outside the list
      Given I have right-clicked Feeney and Hartmann Group with Veum Group selected
      When I click outside the list
      Then Veum Group remains the only selected company

  Rule: The first available row becomes selected

    Scenario: Press Down without a selection
      Given the search has results and nothing is selected
      When I press Down without a selection
      Then the first available row becomes selected

  Rule: The last available row becomes selected

    Scenario: Press Up without a selection
      Given the search has results and nothing is selected
      When I press Up without a selection
      Then the last available row becomes selected

  Rule: Veum Group stays selected without opening a detail window or changing the filter

    Scenario: Press Enter
      Given Veum Group is highlighted
      When I press Enter
      Then Veum Group stays selected without opening a detail window or changing the filter

  Rule: Press Command and Enter. The same company stays selected and the gallery remains open

    Scenario: Press Command and Enter
      Given Veum Group is highlighted on a Mac
      When I press Command and Enter
      Then the same company stays selected and the gallery remains open

  Rule: Press Control and Enter. The same company stays selected and the gallery remains open

    Scenario: Press Control and Enter
      Given Veum Group is highlighted on Windows
      When I press Control and Enter
      Then the same company stays selected and the gallery remains open

  Rule: The option gains a check and a subsequent row choice is available

    Scenario: Enable Selectable
      Given Selectable is off
      When I enable Selectable
      Then the option gains a check and a subsequent row choice is available

  Rule: No placeholder takes the selection

    Scenario: Press Down during loading
      Given three loading placeholders are visible
      When I press Down during loading
      Then no placeholder takes the selection

  Rule: Prices and changes refresh without changing company names or industries

    Scenario: Wait for the initial price update
      Given the original companies are visible before the first price update
      When I wait for the initial price update
      Then prices and changes refresh without changing company names or industries

  Rule: The displayed values stay unchanged

    Scenario: Wait through a second refresh interval
      Given the first refresh is complete and the companies are idle
      When I leave the list idle for another second
      Then the displayed values stay unchanged

  Rule: The original industry grouping returns with Feeney and Hartmann Group before Veum Group

    Scenario: Search again for Group after moving a row
      Given I moved Veum Group ahead of Feeney and Hartmann Group
      When I search again for Group after moving a row
      Then the original industry grouping returns with Feeney and Hartmann Group before Veum Group

  Rule: The empty view remains without a loading row

    Scenario: Scroll the empty results
      Given Lazy Load is on and the search has no results
      When I scroll the empty results
      Then the empty view remains without a loading row

  Rule: Fine Art keeps 6099 visible companies without another loading row

    Scenario: Reach the final visible company again
      Given Lazy Load has 5900 companies including one hidden company before the final batch
      And the final batch brings the total to 6100
      When I reach the final visible company again
      Then Fine Art keeps 6099 visible companies without another loading row

  Rule: The visible sections and totals in order are

    Scenario: Open the company list
      Given the example receives the interleaved records in the input table
      When I open List
      Then the visible sections and totals in order are
        | Section | Industry                | Count |
        | 1       | Staffing and Recruiting | 2     |
        | 4       | Commercial Real Estate  | 1     |
        | 5       | Program Development     | 1     |
        | 6       | Fine Art                | 1     |
      And each section shows exactly these rows in this order
        | Section | Company                  | Price  | Change  |
        | 1       | Feeney and Hartmann Group | 951.77 | -11.12% |
        | 1       | Veum Group                | 66.80  | 31.78%  |
        | 4       | Brekke and Witting Group  | 743.29 | -16.81% |
        | 5       | Rippin and Yost and Sons  | 240.26 | 30.28%  |
        | 6       | Littel and Harris Group   | 451.83 | -49.87% |
      And sections 0, 2 and 3 show no rows, headings or totals

  Rule: The exact results in order are

    Scenario: Search across industries without regard to case
      Given the five reference companies are visible
      When I enter "gRoUp" in Search
      Then the exact results in order are
        | Section | Company                   | Price  | Change  |
        | 1       | Feeney and Hartmann Group | 951.77 | -11.12% |
        | 1       | Veum Group                | 66.80  | 31.78%  |
        | 4       | Brekke and Witting Group  | 743.29 | -16.81% |
        | 6       | Littel and Harris Group   | 451.83 | -49.87% |
      And the section totals are 2, 1 and 1
      And Program Development has no visible heading or footer

  Rule: All five reference rows return once in their original sections and order

    Scenario: Clear a search with no matches
      Given the query "zzzz" leaves no visible rows or sections
      When I clear Search
      Then all five reference rows return once in their original sections and order
      And each company has its original price and change
      And the four section totals are 2, 1, 1 and 1

  Rule: Veum Group stays second in Staffing and Recruiting with 70.20 and -2.50%

    Scenario: Refresh the current values
      Given the five reference companies are visible
      And the other four companies receive their current prices and changes again
      When a refresh changes Veum Group to 70.20 and -2.50%
      Then Veum Group stays second in Staffing and Recruiting with 70.20 and -2.50%
      And all four other rows keep their original values and positions
      And all four section totals stay the same

  Rule: Staffing and Recruiting contains only Feeney and Hartmann Group

    Scenario: Move a company to a different section
      Given Draggable is on for the five reference companies
      When I drop Veum Group before Brekke and Witting Group
      Then Staffing and Recruiting contains only Feeney and Hartmann Group
      And Commercial Real Estate contains Veum Group followed by Brekke and Witting Group
      And the four section totals are 1, 2, 1 and 1
      And Veum Group still shows 66.80 and 31.78%
      And no company loses its own price or change

  Rule: Harbor Labs is fully visible at the center of the list

    Scenario: Center the exact named row
      Given Harbor Labs follows Rippin and Yost and Sons in Program Development
      And enough groups follow that section to permit centering
      And Veum Group is selected with Go To open
      When I choose “Section 5, Row 1”
      Then Harbor Labs is fully visible at the center of the list
      And Veum Group stays selected in Staffing and Recruiting

  Rule: The viewport stays in place

    Scenario: Jump to a row that does not exist
      Given Program Development has one row at section index 5
      And Go To is open with Veum Group selected
      When I choose “Section 5, Row 1”
      Then the viewport stays in place
      And Veum Group stays selected

  Rule: Disable Searchable with Veum in the field. The field disappears and only the matches priced 66.80 and 40.19 remain

    Scenario: Disable Searchable with Veum in the field
      Given both Veum Group matches are visible
      When I disable Searchable with Veum in the field
      Then the field disappears and only the matches priced 66.80 and 40.19 remain

  Rule: No companies match the industry name

    Scenario: Search for Fine Art
      Given the five reference companies are visible
      When I search for Fine Art
      Then no companies match the industry name

  Rule: The price alone returns no company

    Scenario: Search for 951.77
      Given the five reference companies are visible
      When I search for 951.77
      Then the price alone returns no company

  Rule: Group remains in Search with four matches and Veum Group still selected

    Scenario: Disable Loading after filtering
      Given Loading hides the Group results with Veum Group selected
      When I disable Loading after filtering
      Then Group remains in Search with four matches and Veum Group still selected

  Rule: No insertion line appears and Feeney and Hartmann Group stays first

    Scenario: Drag Veum Group before the first row with dragging disabled
      Given Draggable is off
      When I drag Veum Group before the first row with dragging disabled
      Then no insertion line appears and Feeney and Hartmann Group stays first

  Rule: A single blue line marks the gap before Veum Group

    Scenario: Drag Brekke and Witting Group over the lower half of Feeney and Hartmann Group
      Given Draggable is on with the five reference companies
      When I drag Brekke and Witting Group over the lower half of Feeney and Hartmann Group
      Then a single blue line marks the gap before Veum Group

  Rule: Move across the gap to the upper half of Veum Group. The same single line stays between the companies without a second line

    Scenario: Move across the gap to the upper half of Veum Group
      Given Brekke and Witting Group is over the gap before Veum Group
      When I move across the gap to the upper half of Veum Group
      Then the same single line stays between the companies without a second line

  Rule: Veum Group now precedes Feeney and Hartmann Group and the section total stays two

    Scenario: Drop Feeney and Hartmann Group after Veum Group
      Given Draggable is on and the first section has two rows
      When I drop Feeney and Hartmann Group after Veum Group
      Then Veum Group now precedes Feeney and Hartmann Group and the section total stays two
      And Feeney and Hartmann Group shows the selection highlight in its new position

  Rule: Neither position changes and the insertion line disappears

    Scenario: Drop Veum Group immediately after Feeney and Hartmann Group
      Given Draggable is on with both Staffing and Recruiting companies in their original order
      When I drop Veum Group immediately after Feeney and Hartmann Group
      Then neither position changes and the insertion line disappears

  Rule: Commercial Real Estate loses its heading and footer

    Scenario: Drop Brekke and Witting Group after Littel and Harris Group
      Given Draggable is on with the five reference companies
      When I drop Brekke and Witting Group after Littel and Harris Group
      Then Commercial Real Estate loses its heading and footer
      And Fine Art ends with Littel and Harris Group at 451.83 followed by Brekke and Witting Group at 743.29
      And Fine Art counts two companies and the list still contains five
      And Brekke and Witting Group shows the selection highlight below Littel and Harris Group

  Rule: The current companies stay visible while more load

    Scenario: Reach the loading threshold
      Given Lazy Load is on and all 200 new companies match in visible sections
      When I scroll until 150 entries remain below the visible area
      Then the current companies stay visible while more load
      And 200 additional companies appear after about one second

  Rule: The section totals stay unchanged after one second

    Scenario: Stay outside the loading threshold
      Given Lazy Load is on and the list counts headings, rows and footers as entries
      When I scroll until 151 entries remain below the visible area
      Then the section totals stay unchanged after one second

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | List | A list displays a series of items. |

  Rule: The example starts with 100 generated companies before it hides sections 0, 2 and 3

    Scenario: Inspect the opening data before the refresh
      Given the original Kit example opens without a filter
      When I inspect the opening data before the refresh
      Then the example starts with 100 generated companies before it hides sections 0, 2 and 3
```

<!-- gallery-cases-end -->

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

<a id="scenario-reference-1"></a>

### Kit reference – Industry search preserves its groups during loading

```gherkin
Rule: Industry search preserves its groups during loading
Scenario: Keep the search within industry groups during loading
  Given I search for part of a visible company name with reversed letter case
  When I reach the loading boundary with Lazy Load active
  Then the list retains my query when the next batch arrives
  And each visible company name contains the query regardless of case
  And each new match appears with its own industry
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact List title opens the list gallery

```gherkin
Rule: The exact List title opens the list gallery
Scenario: Choose List among matching titles
  Given the sidebar search contains "list"
  When I choose the row named "List"
  Then the highlighted row, heading and status name all read "List"
  And the sidebar search still contains "list"
  And the body shows the List example
```

<a id="scenario-reference-3"></a>

### Kit reference – Company rows keep their group identity during local moves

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

<a id="scenario-reference-4"></a>

### Kit reference – Company lists support section moves and filtering during loading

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

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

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
