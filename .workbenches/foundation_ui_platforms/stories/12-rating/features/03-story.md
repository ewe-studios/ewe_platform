# Rating gallery example

## Context

The Kit gallery registers [RatingStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L122) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- kit-reference-start -->
## Kit reference for Rating

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/rating_story.rs`.

Page title — **Rating**

Page description — “A simple interactive star rating component.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Select a value directly from the rating. |
| Disabled | — |
| Color | — |

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/star-fill.svg" width="24" height="24" alt="StarFill"> | StarFill | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/star.svg" width="24" height="24" alt="Star"> | Star | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/56-rating.jpg](../../../design/explorer-review/reference/light/56-rating.jpg) | 1141 × 1399 | 239, 292, 361, 414, 483, 536 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 56-rating](../../../design/explorer-review/reference/light/56-rating.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Rating | 272 | 61 | 68 | 23 |
| A simple interactive star rating component. | 272 | 100 | 309 | 15 |
| Default | 272 | 192 | 51 | 12 |
| Select a value directly from the rating. | 272 | 215 | 210 | 11 |
| Disabled | 272 | 333 | 61 | 12 |
| Color | 272 | 455 | 38 | 12 |

</details>

### Reflect a choice in the color example

Show five stars in each row. Default and Color start at three. Disabled stays at two.

[See the scenarios for The color example reflects the active rating](#scenario-reference-1).

### Open Rating from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/56-rating.jpg)

The desktop sidebar places **Rating** at position 56, counting Introduction as the first page.
Searching for `rating` leaves only **Rating**. Keep the heading and status name equal to the selected row.

### Symbols by state

Use [StarFill](../../../design/kit-icons/star-fill.svg) for a filled star and [Star](../../../design/kit-icons/star.svg) for an empty star. Keep the five centers in place as the value changes.

Kit source under `crates/component/src` — `rating.rs`.

### Live Kit observation on Mac

Size starts at Medium. The first five ratings report on, on, on, off and off.
Each name includes its position and the total, from “Rate 1 out of 5” through “Rate 5 out of 5”. The disabled row follows.


### Read star states when the value reaches zero

In the live 953 × 1038 light window, the Medium star centers sit at x 564, 584, 604, 624 and 644.
Default, Disabled and Color use y 266, 388 and 510. Their frames each measure 666 × 54 pixels.
Each star has a separate name from “Rate 1 out of 5” through “Rate 5 out of 5”.
The on state follows the filled shape. A temporary hover color alone leaves the state off.

[See the scenarios for Clearing the active rating clears Default and Color](#scenario-reference-2).

Kit `rating.rs` gives the focused enabled star a two-pixel ring without blur or offset.
Enter and Space activate the focused star. Activating a filled star leaves only earlier stars filled.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Rating in the component gallery

  Rule: Default has three filled stars out of five

    Scenario: Open Rating
      Given I have the component gallery open
      When I open Rating
      Then Default has three filled stars out of five
      And Disabled has two green fills and Color has three green fills
      And Size shows Medium above Default, Disabled and Color in this order
      And each centered row has exactly five stars with dark outlines after the filled stars

  Rule: All five stars fill in Default and Color while Disabled stays at two

    Scenario: Select the fifth star
      Given Default is at three
      When I select the fifth star
      Then all five stars fill in Default and Color while Disabled stays at two

  Rule: All five stars clear in Default and Color while Disabled keeps two green stars

    Scenario: Select the first star
      Given Default is at five
      When I select the first star
      Then all five stars clear in Default and Color while Disabled keeps two green stars

  Rule: The disabled rating stays at two

    Scenario: Click its fourth star
      Given Disabled is at two
      When I click its fourth star
      Then the disabled rating stays at two
      And Default and Color keep three and the change count stays constant

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Rating | A simple interactive star rating component. |
        | Default | Select a value directly from the rating. |
        | Disabled | |
        | Color | |

  Rule: Only the first star remains filled in Default and Color

    Scenario: Select the second filled star
      Given Default is at five
      When I select the second filled star
      Then only the first star remains filled in Default and Color

  Rule: Three stars stay filled and the fourth outline turns gold

    Scenario: Hover over the fourth star
      Given Default is at three
      When I hover over the fourth star
      Then three stars stay filled and the fourth outline turns gold
      And the fifth outline stays dark and Color keeps three green fills

  Rule: Three stars remain filled and both outlines return to dark

    Scenario: Move away from the stars
      Given the fourth star is only hovered
      When I move away from the stars
      Then three stars remain filled and both outlines return to dark

  Rule: All three rows show larger stars

    Scenario: Enlarge the star examples
      Given Size is Medium and Default and Color each have four filled stars
      When I select Large
      Then all three rows show larger stars
      And Default and Color keep four filled stars while Disabled keeps two

  Rule: Color shows five filled green stars

    Scenario: Change Color independently
      Given Default and Color have three filled stars
      When I click the fifth star in Color
      Then Color shows five filled green stars
      And Default keeps three filled stars and Disabled keeps two

  Rule: Default and Color each show four filled stars

    Scenario: Change Default after choosing a different Color rating
      Given Default has three filled stars and Color has five
      When I select the fourth star in Default
      Then Default and Color each show four filled stars
      And Disabled keeps two filled green stars
```

<!-- gallery-cases-end -->

```gherkin
Feature: Rating gallery example

  Rule: Preserve the disabled value and share changes from Default

    Scenario: Open Rating
      Given I have the component gallery open
      When I open Rating
      Then Default has three filled stars out of five
      And Disabled has two green fills and Color has three green fills
      And Size shows Medium above Default, Disabled and Color in this order
      And each centered row has exactly five stars with dark outlines after the filled stars

    Scenario: Select the fifth star
      Given Default is at three
      When I select the fifth star
      Then all five stars fill in Default and Color while Disabled stays at two

    Scenario: Select the first star
      Given Default is at five
      When I select the first star
      Then all five stars clear in Default and Color while Disabled keeps two green stars

    Scenario: Click its fourth star
      Given Disabled is at two
      When I click its fourth star
      Then the disabled rating stays at two
      And Default and Color keep three and the change count stays constant

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Rating | A simple interactive star rating component. |
        | Default | Select a value directly from the rating. |
        | Disabled | |
        | Color | |

    Scenario: Select the second filled star
      Given Default is at five
      When I select the second filled star
      Then only the first star remains filled in Default and Color

    Scenario: Hover over the fourth star
      Given Default is at three
      When I hover over the fourth star
      Then three stars stay filled and the fourth outline turns gold
      And the fifth outline stays dark and Color keeps three green fills

    Scenario: Move away from the stars
      Given the fourth star is only hovered
      When I move away from the stars
      Then three stars remain filled and both outlines return to dark

    Scenario: Enlarge the star examples
      Given Size is Medium and Default and Color each have four filled stars
      When I select Large
      Then all three rows show larger stars
      And Default and Color keep four filled stars while Disabled keeps two

    Scenario: Change Color independently
      Given Default and Color have three filled stars
      When I click the fifth star in Color
      Then Color shows five filled green stars
      And Default keeps three filled stars and Disabled keeps two

    Scenario: Change Default after choosing a different Color rating
      Given Default has three filled stars and Color has five
      When I select the fourth star in Default
      Then Default and Color each show four filled stars
      And Disabled keeps two filled green stars
```

<a id="scenario-reference-1"></a>

### Kit reference – The color example reflects the active rating

```gherkin
Rule: The color example reflects the active rating
Scenario: Reflect a choice in the color example
  Given I see three selected stars in Default
  When I click the fourth star in Default
  Then Default and Color each show four selected stars
  And Disabled still shows two
```

<a id="scenario-reference-2"></a>

### Kit reference – Clearing the active rating clears Default and Color

```gherkin
Rule: Clearing the active rating clears Default and Color
Scenario: Clear the first active star and read the other rows
  Given Default and Color each start at three and Disabled starts at two
  When I activate Rate 1 out of 5 in Default
  Then all ten stars in Default and Color have outline shapes and report off
  And only the first two stars in Disabled report on
  And those two stars remain solid green
  And all five buttons in Disabled remain unavailable
```

## Verbs (actions)

I inspect the labels, preview stars, select positions and change the size.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I click its fourth star, the example still displays two stars.

## Invariants

Read-only input preserves the rating.

## Kit sections and images

[Measured layout and source dimensions](../checks/04-acceptance/visuals.md)

Use all eleven linked scenarios in both delivery modes. Start at Medium with values 3, 2 and 3.
Selecting a filled star clears that star and all later stars. Hover preserves the committed shapes.
Default updates Color. A local Color choice lasts until the next change in Default.
Size changes preserve all values. Disabled rejects focus and activation.

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default | Three yellow StarFill symbols precede two Star outlines. Hover colors stars through the pointer without filling an outline. A click changes the filled count. |
| Disabled and Color | Disabled keeps two green StarFill symbols out of five. Color follows changes in Default. A choice in Color changes only that row. The remaining stars use Star outlines. |

### Light · Default, Disabled, Color

[![Light · Default, Disabled, Color](../../../design/explorer-review/reference/light/56-rating.jpg)](../../../design/explorer-review/reference/light/56-rating.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** Select the fourth star. Confirm four selected stars and the reported value. [rating_story.rs:64](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L64-L83)
- **Disabled.** Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [rating_story.rs:86](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L86-L93)
- **Color.** Compare the color treatment with the default. Change Default and check both rows. Then change Color and check that Default keeps its rating. [rating_story.rs:96](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L96-L102)
