# Pagination gallery example

<!-- kit-reference-start -->
## Kit reference for Pagination

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/pagination_story.rs`.

Page title — **Pagination**

Page description — “Pagination with page navigation, next and previous links.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | — |
| Visible Pages | Control how many page links remain visible in a larger result set. |
| Compact Style | — |
| Disabled | — |

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/chevron-left.svg" width="24" height="24" alt="ChevronLeft"> | ChevronLeft | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-right.svg" width="24" height="24" alt="ChevronRight"> | ChevronRight | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/ellipsis.svg" width="24" height="24" alt="Ellipsis"> | Ellipsis | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/51-pagination.jpg](../../../design/explorer-review/reference/light/51-pagination.jpg) | 1141 × 1399 | 232, 313, 413, 494, 575, 656, 737, 818 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 51-pagination](../../../design/explorer-review/reference/light/51-pagination.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Pagination | 272 | 61 | 113 | 22 |
| Pagination with page navigation, next and previous links. | 272 | 100 | 406 | 15 |
| Default | 272 | 204 | 51 | 12 |
| Visible Pages | 272 | 366 | 95 | 15 |
| Control how many page links remain visible in a larger result set. | 272 | 389 | 357 | 11 |
| Compact Style | 272 | 547 | 105 | 15 |
| Disabled | 272 | 709 | 61 | 12 |

</details>

### Isolate page navigation

Default starts at 5 of 10. Visible Pages starts at 1 of 50 with ten visible page links configured. Compact starts at 3 of 10. Disabled stays at 4 of 10.

```gherkin
Rule: Page controls maintain separate positions
Scenario: Isolate page navigation
  Given the four examples show their initial pages
  When I press Next in Default
  Then Default indicates 6
  And the other examples still indicate 1, 3 and 4 respectively
```

### Open Pagination from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/51-pagination.jpg)

The desktop sidebar places **Pagination** at position 51, counting Introduction as the first page.
Searching for `pagination` leaves only **Pagination**. Keep the heading and status name equal to the selected row.

### Symbols by state

Navigation uses [ChevronLeft](../../../design/kit-icons/chevron-left.svg) and [ChevronRight](../../../design/kit-icons/chevron-right.svg). Use [Ellipsis](../../../design/kit-icons/ellipsis.svg) for omitted pages. Keep the dots distinct from numbered destinations.

Kit source under `crates/component/src` — `pagination.rs`.

### Live Kit observation on Mac

At Medium the first row reads Previous, 1, More pages, 4, 5, 6, More pages, 10, Next.
The second starts with disabled Previous, then 1 through 5, More pages, 50 and Next.
The third exposes only Previous and Next. The disabled example follows separately.


### Open the long page menu

In the live 953 × 1038 light window, the Medium frames span x 271–936.
Their center lines are y 273, 454, 616 and 778. The compact chevrons sit at x 586 and 622.
Each gap has the accessible name More pages. Previous and Next retain their names in Compact Style.

```gherkin
Rule: Gap menus expose skipped page numbers
Scenario: Inspect all hidden choices at the start
  Given Visible Pages shows 1, 2, 3, 4, 5, a gap and 50
  And Previous is unavailable in that row
  When I open More pages in Visible Pages
  Then the menu contains all 44 numbers from 6 through 49 in ascending order

Scenario: Choose a page inside the long gap
  Given the menu offers pages 6 through 49
  When I choose 10
  Then the menu closes and Previous becomes available
  And the row reads Previous, 1, …, 7, 8, 9, 10, 11, 12, 13, …, 50, Next
  And the outline around 10 spans approximately x 599–632 and y 438–469
  And Default still outlines 5 and Disabled still outlines 4
  And Compact Style still shows only two chevrons
```

The new left gap offers 2 through 6. The right gap offers 14 through 49.
These ranges follow the hidden page rule in Kit `pagination.rs`.

<!-- kit-reference-end -->

## Context

The Kit gallery registers [PaginationStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L117) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Pagination gallery example

  Rule: Page one becomes current again and Previous shows disabled

    Scenario: Return to page one
      Given the Visible Pages example has page two selected
      When I activate Previous
      Then page one becomes current again and Previous shows disabled

  Rule: A gap lists only omitted pages and changes only its own result set

    Scenario: Open the right gap in Default
      Given Default selects 5
      When I open the gap between 6 and 10
      Then the menu lists exactly 7, 8 and 9 in order without a page change

    Scenario: Choose a hidden page in Default
      Given Default selects 5 and the menu lists 7, 8 and 9
      When I choose 7
      Then Default shows 1, …, 6, 7, 8, …, 10 with 7 current
      And only one change occurs and all other rows keep their pages
```

## Verbs (actions)

I activate Previous.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I activate Previous, page one becomes current again and Previous shows disabled.

## Invariants

Previous cannot request a page before page one.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default and Visible Pages | ChevronLeft precedes Previous. ChevronRight follows Next. Ellipsis fills each gap in page numbers. Previous fades at page one. |
| Compact Style and Disabled | The compact control has only ChevronLeft and ChevronRight. The disabled row fades both arrows, labels, gaps and page numbers. |

### Light · Default, Visible Pages, Compact Style, Disabled

[![Light · Default, Visible Pages, Compact Style, Disabled](../../../design/explorer-review/reference/light/51-pagination.jpg)](../../../design/explorer-review/reference/light/51-pagination.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** starts on page 5 of 10. Choose Previous. Page 4 becomes current after one change. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L61-L76)
- **Visible Pages.** starts on page 1 of 50. Choose page 2. Only page 2 has the selected treatment. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L78-L98)
- **Compact Style.** starts on page 3 of 10. Choose Next. Page 4 becomes current after one change. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L100-L115)
- **Disabled.** keeps page 4 of 10 selected. Next reports disabled. A click produces no page change. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L117-L126)

## Layout and state checks

Use the [measured Kit layout for each section](../checks/04-acceptance/visuals.md) and all [eleven scenarios](../checks/04-acceptance/gallery.feature).
Run each in Local and signed Server modes. Each accepted move changes one example and increases the count once.
A current, disabled or out-of-range choice keeps every page and the count.
Changing size preserves all four pages. The limit of ten does not require ten consecutive numbers.

## Size and selection review

After Large, select XSmall and return to Medium. Keep pages 6, 50, 1 and 4 and four accepted changes.
Check the [outline contrast and size sequence](../checks/04-acceptance/visuals.md#check-size-changes-and-selection-contrast).
Only current numbers have outlines. The two enabled selections have stronger outlines than disabled page 4.
