# Button gallery example

## Context

The Kit gallery registers [ButtonStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L76) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- kit-reference-start -->
## Kit reference for Button

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/button_story.rs`.

Page title — **Button**

Page description — “Displays a button or a component that looks like a button.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Pressed style | — |
| Variants | Visual treatments communicate action priority. |
| Icons | Icons can lead labels or appear in custom content. |
| Progress | Buttons can show determinate progress. |
| Outline | Outlined treatments keep actions visually quiet. |
| Dropdown | A caret indicates an attached menu. |
| Horizontal group | — |
| Vertical group | — |
| Selection group | Groups support single or multiple selection. |
| Icon-only | Compact actions can omit visible labels. |
| Custom size | A fixed pixel size is available for compact icon actions. |
| Custom color | — |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Check](../../../design/kit-icons/check.svg) · [Close](../../../design/kit-icons/close.svg) · [Maximize](../../../design/kit-icons/maximize.svg) · [ChevronDown](../../../design/kit-icons/chevron-down.svg) · [Eye](../../../design/kit-icons/eye.svg) · [Search](../../../design/kit-icons/search.svg) · [LoaderCircle](../../../design/kit-icons/loader-circle.svg) · [Info](../../../design/kit-icons/info.svg) · [ArrowLeft](../../../design/kit-icons/arrow-left.svg) · [Heart](../../../design/kit-icons/heart.svg) · [Bell](../../../design/kit-icons/bell.svg) · [Loader](../../../design/kit-icons/loader.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="Check"> | Check | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/close.svg" width="24" height="24" alt="Close"> | Close | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/maximize.svg" width="24" height="24" alt="Maximize"> | Maximize | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-down.svg" width="24" height="24" alt="ChevronDown"> | ChevronDown | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/eye.svg" width="24" height="24" alt="Eye"> | Eye | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/search.svg" width="24" height="24" alt="Search"> | Search | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/loader-circle.svg" width="24" height="24" alt="LoaderCircle"> | LoaderCircle | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/info.svg" width="24" height="24" alt="Info"> | Info | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/arrow-left.svg" width="24" height="24" alt="ArrowLeft"> | ArrowLeft | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/heart.svg" width="24" height="24" alt="Heart"> | Heart | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/bell.svg" width="24" height="24" alt="Bell"> | Bell | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/loader.svg" width="24" height="24" alt="Loader"> | Loader | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/10-button.jpg](../../../design/explorer-review/reference/light/10-button.jpg) | 1141 × 1399 | 232, 297, 397, 510, 610, 675, 775, 840, 940, 1088, 1188, 1301 |
| [light/10-button-page2.jpg](../../../design/explorer-review/reference/light/10-button-page2.jpg) | 1141 × 1399 | 227, 340, 421, 486, 567, 696, 796, 861, 961, 1026, 1126, 1183, 1264, 1329 |
| [dark/10-button.jpg](../../../design/explorer-review/reference/dark/10-button.jpg) | 1141 × 1399 | 232, 297, 397, 510, 610, 675, 775, 840, 940, 1088, 1188, 1301 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 10-button](../../../design/explorer-review/reference/light/10-button.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Button | 272 | 62 | 71 | 17 |
| Displays a button or a component that looks like a button. | 272 | 100 | 414 | 15 |
| Pressed style | 272 | 204 | 96 | 15 |
| Press me | 669 | 260 | 58 | 10 |
| Variants | 272 | 350 | 57 | 12 |
| Visual treatments communicate action priority. | 272 | 373 | 259 | 11 |
| Default | 492 | 424 | 45 | 11 |
| Warning | 851 | 424 | 53 | 14 |
| Danger | 768 | 425 | 46 | 13 |
| Success | 560 | 472 | 53 | 11 |
| Info | 651 | 472 | 23 | 11 |
| Ghost | 712 | 473 | 37 | 10 |
| Icons | 272 | 563 | 37 | 12 |
| Progress | 272 | 728 | 63 | 15 |
| Buttons can show determinate progress. | 272 | 751 | 224 | 11 |
| Outline | 272 | 893 | 50 | 12 |
| Outlined treatments keep actions visually quiet. | 272 | 916 | 264 | 11 |
| Normal Button | 653 | 968 | 92 | 10 |
| Danger Button | 785 | 968 | 92 | 13 |
| Info Button | 740 | 1015 | 69 | 11 |
| Warning Button | 462 | 1016 | 98 | 13 |
| Success Button | 601 | 1016 | 99 | 10 |
| Ghost Button | 850 | 1016 | 84 | 10 |
| Dropdown | 272 | 1141 | 73 | 15 |
| A caret indicates an attached menu. | 272 | 1164 | 198 | 9 |
| Horizontal group | 272 | 1354 | 119 | 15 |

[Light · 10-button-page2](../../../design/explorer-review/reference/light/10-button-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Button | 272 | 62 | 71 | 17 |
| Displays a button or a component that looks like a button. | 272 | 100 | 414 | 15 |
| Dropdown | 272 | 180 | 73 | 15 |
| Horizontal group | 272 | 393 | 119 | 15 |
| Vertical group | 272 | 539 | 100 | 15 |
| One | 685 | 595 | 25 | 10 |
| Three | 679 | 658 | 37 | 11 |
| Selection group | 272 | 749 | 113 | 15 |
| Groups support single or multiple selection. | 272 | 772 | 242 | 11 |
| Icon-only | 272 | 914 | 67 | 15 |
| Compact actions can omit visible labels. | 272 | 937 | 222 | 11 |
| Custom size | 272 | 1079 | 88 | 12 |
| A fixed pixel size is available for compact icon actions. | 271 | 1102 | 302 | 11 |
| Custom color | 272 | 1236 | 96 | 12 |

[Dark · 10-button](../../../design/explorer-review/reference/dark/10-button.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Button | 272 | 61 | 71 | 18 |
| Displays a button or a component that looks like a button. | 272 | 100 | 414 | 15 |
| Options | 1066 | 158 | 49 | 14 |
| Pressed style | 272 | 204 | 96 | 15 |
| Press me | 669 | 260 | 58 | 10 |
| Variants | 272 | 350 | 57 | 12 |
| Visual treatments communicate action priority. | 272 | 373 | 259 | 11 |
| Default | 492 | 424 | 45 | 11 |
| Warning | 851 | 424 | 53 | 14 |
| Danger | 768 | 425 | 46 | 13 |
| Success | 560 | 472 | 53 | 11 |
| Info | 651 | 472 | 23 | 11 |
| Ghost | 712 | 472 | 37 | 11 |
| Icons | 272 | 563 | 37 | 12 |
| Icons can lead labels or appear in custom content. | 272 | 586 | 279 | 11 |
| Progress | 272 | 728 | 63 | 15 |
| Buttons can show determinate progress. | 272 | 751 | 223 | 11 |
| Outline | 272 | 893 | 50 | 12 |
| Outlined treatments keep actions visually quiet. | 272 | 907 | 263 | 28 |
| Danger Button | 785 | 968 | 92 | 13 |
| Info Button | 740 | 1015 | 69 | 11 |
| Ghost Button | 850 | 1015 | 84 | 11 |
| Warning Button | 462 | 1016 | 98 | 13 |
| Success Button | 601 | 1016 | 99 | 10 |
| Link Button | 616 | 1057 | 72 | 11 |
| Text Button | 707 | 1058 | 73 | 10 |
| Dropdown | 272 | 1141 | 73 | 15 |
| A caret indicates an attached menu. | 268 | 1154 | 202 | 28 |
| Horizontal group | 272 | 1354 | 119 | 15 |

</details>

### Icon-only commands and their proportions

![Kit icon-only commands below the selection group](../../../design/explorer-review/reference/light/10-button-page2.jpg)

The heading starts at y=914. The description reads “Compact actions can omit visible labels.”
The frame spans x=271–1124 and y=961–1026. The six centers share y=994.
At Medium, each target measures 32 × 32 pixels. The group spans 272 pixels with five 16-pixel gaps.
The symbols use 16-pixel boxes. Keep the actual drawn strokes inside each box.

| Position | Horizontal target pixels | Symbol | Resting appearance |
| --- | --- | --- | --- |
| 1 | 562–593 | Search | Light lens and handle on near-black |
| 2 | 610–641 | Info | Dark circle, separate dot and upright stem on white with a thin border |
| 3 | 658–689 | Close | Two red diagonal strokes on pale red |
| 4 | 706–737 | Search | Same size, shape and treatment as position 1 |
| 5 | 754–785 | Search | Dark lens and handle inside a white outlined square |
| 6 | 802–833 | ArrowLeft | A left arrow without a resting border or fill |

| Size choice | Each square | Each symbol | Width of all six with gaps |
| --- | --- | --- | --- |
| XSmall | 20 | 12 | 200 |
| Small | 24 | 14 | 224 |
| Medium | 32 | 16 | 272 |
| Large | 32 | 24 | 272 |

Size changes apply to every position. Compact changes label padding on other buttons. It preserves these six square targets.
The separate Custom size heart keeps a 24-pixel square. Its drawing follows the selected size.
At rest all four selection controls show off. Info has no permanent loading state.
Loading replaces positions 1 and 6 with LoaderCircle. The other four positions use the standard loader.
Each spinner repeats one turn every 800 milliseconds with acceleration and deceleration. Loading and Disabled both suppress activation.
Turning Loading off restores all six symbols. The row has no visible captions or action report.
The dropdown carets in the example above illustrate the shape. They do not open the toolbar menu.
Kit defines the size rules in `component/src/button/button.rs` lines 695–699 and 741–748 and `component/src/icon.rs` lines 265–269.

[See the scenarios for Icon button size sets all six targets and symbols together](#scenario-reference-1).

### Pointer and keyboard behavior

Use the primary pointer button, Enter or Space on an enabled action. Tab and Shift+Tab skip disabled buttons.
If a focused button becomes disabled, it keeps focus until the next move. Its activation stays unavailable.

### Pointer and keyboard checks that still need live evidence

Use Selection group to observe keyboard activation. Enter and Space must change the selected option once per activation.
The six icon examples have no action result. Press me has no visible count. Use the separate Save example for counted actions.
Compare each custom button separately. Hold the pointer on one face and keep the other two at rest.
Check Loading with Disabled clear. Loading blocks actions and keeps the button in keyboard traversal.
Disabled removes the tab stop. A focused button keeps its focus binding until focus moves.
Check the whole-button fade during Loading separately from the background color. Disabled suppresses this extra fade.
Capture a held press and release separately. Keep the Heart target fixed when the symbol changes size.

Read `crates/base/src/button.rs` lines 69–76 and 293–315.
See `crates/component/src/button/button.rs` lines 591–597, 796–819 and 935–974.
See `crates/story/src/stories/button_story.rs` lines 49–55 and 625–733.

### Open Button from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/10-button.jpg)

The desktop sidebar places **Button** at position 10, counting Introduction as the first page.
The filter `button` returns Button, DropdownButton in that order. Initially it opens Button.

[See the scenarios for The exact Button title opens the button gallery](#scenario-reference-2).

### Live Kit observation on Mac

At Medium, Disabled, Loading, Selected and Compact all report off. Six unnamed buttons follow this group. A seventh belongs to Custom size.
The next three buttons read Custom Button, Outline Button and Icon Button. Use the image to identify the unnamed symbols.

### Button symbol geometry

Read each drawing on its original 24 by 24 grid. Scale both axes together.
The six symbols use round ends, round joins and strokes two grid units wide.
At Medium, the stroke is 1⅓ pixels wide. Leave eight pixels around each 16-pixel drawing inside its square.
The drawing margin is four pixels at XSmall, five at Small and four at Large.

| Positions | Shape inside the drawing |
| --- | --- |
| 1, 4, 5 | Center the lens at (11,11) with radius 8. Run the handle from (16.66,16.66) to (21,21). |
| 2 | Center the ring at (12,12) with radius 10. Put the dot at (12,8) and the stem from (12,12) to (12,16). |
| 3 | Cross two diagonal strokes between opposite corners of the square from (6,6) to (18,18). Leave the background free of a ring. |
| 6 | Run the shaft from (19,12) to (5,12). Join the tip to (12,5) and (12,19). |

During loading, positions 1 and 6 show one broken circle with radius 9.
Positions 2 through 5 show eight detached spokes around a clear center.

[See the scenarios for Loading shows open rings at the ends and spokes between them](#scenario-reference-3).


### Medium buttons in a 953 × 1038 light window

At the bottom scroll position, the Icon-only frame spans x 271–936 and y 600–665.
The six 32-pixel squares share y 633. Their centers are at x 484, 532, 580, 628, 676 and 724.
Each adjacent pair has 16 pixels of clear space.

Read left to right. White Search on black precedes dark Info on bordered white.
A red Close without a circle sits on pale red.
White Search on black repeats. Dark Search on outlined white precedes a bare ArrowLeft.
The custom Heart centers at (604, 794).
The purple row centers at y 936. It shows Custom Button, Outline Button and Icon Button with a leading Bell.

At the bottom scroll limit, Loading keeps the row at y 633. At an intermediate scroll position it appeared at y 727.
All six horizontal centers stay fixed. Open rings occupy the ends. Four spoke spinners fill the middle.
The custom Heart also becomes a spoke spinner.


### Button order within each section

Read across a row before continuing on the next line. Preserve the order when the available width changes.

| Section | Controls from first to last |
| --- | --- |
| Pressed style | Press me |
| Variants | Default, Primary, Secondary, Danger, Warning, Success, Info, Ghost, Link, Text |
| Icons | Confirm, Abort, Maximize, Custom Child, Confirm, Link, Text Button |
| Progress | Four copies of Installing... with 25%, 35%, 68% and 85% progress |
| Outline | Primary Button, Normal Button, Danger Button, Warning Button, Success Button, Info Button, Ghost Button, Link Button, Text Button |
| Dropdown | Primary Button, Default Button, Secondary Button, Ghost Button, Link Button, Small Button |
| Horizontal group | One, Two, Three from left to right |
| Vertical group | One, Two, Three from top to bottom |
| Selection group | Disabled, Loading, Selected, Compact |
| Custom color | Custom Button, Outline Button, Icon Button |

The first three Icons controls use Check, Close and Maximize respectively.
Custom Child has a downward chevron after the text and an eye after the chevron.
The last three controls use Check. The two Confirm examples remain separate.
The first progress button has a primary background. The next three have normal backgrounds.
The percentages describe the circular marks. All four captions read “Installing...”.

[See the scenarios for Confirm variants retain distinct appearances](#scenario-reference-4).


### Use the full Options menu

Kit `button_story.rs` lists Disabled, Loading, Selected, Compact and Shadow above the divider.
Multiple selection sits alone below it. The first four options and Multiple selection start off.
Shadow reads the current theme setting. Toggling Shadow changes the theme and leaves the four selection choices alone.

[See the scenarios for Each settings group applies its own selection mode](#scenario-reference-5).


### Measure all four sizes at the same scroll limit

These live measurements use the 953 × 1038 light Mac window. Return to the bottom after each size change.
The toolbar scrolls with the examples. The page heading stays in place.
The symbol box is the area available for the drawing. The visible lines can occupy less space.

| Size | Six horizontal centers | Center y | Heart center | Heart target | Heart symbol box |
| --- | --- | ---: | --- | ---: | ---: |
| XSmall | 514, 550, 586, 622, 658, 694 | 651 | (604, 806) | 24 | 12 |
| Small | 504, 544, 584, 624, 664, 704 | 645 | (604, 802) | 24 | 14 |
| Medium | 484, 532, 580, 628, 676, 724 | 633 | (604, 794) | 24 | 16 |
| Large | 484, 532, 580, 628, 676, 724 | 633 | (604, 794) | 24 | 24 |

The [Heart outline](../../../design/kit-icons/heart.svg) spans approximately 11, 13, 15 and 22 pixels across these four sizes.
The frame around Custom size stays 58 pixels tall. The neighboring Custom color row changes height.
The three purple labels keep their order. Only Icon Button has a Bell when Loading is off.

[See the scenarios for Symbol size changes preserve target centers and allow a reset](#scenario-reference-6).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Button in the component gallery

  Rule: The controls show Size: Medium and Options above the Press me example

    Scenario: Open Button
      Given I have the component gallery open
      When I open Button
      Then the controls show Size: Medium and Options above the Press me example
      And Variants presents Default, Primary, Secondary, Danger, Warning, Success, Info, Ghost, Link and Text in order

  Rule: Confirm, Abort and Maximize retain their leading icons

    Scenario: Compare labeled actions
      Given the icons example is visible
      When I compare labeled actions
      Then Confirm, Abort and Maximize retain their leading icons
      And Custom Child precedes ChevronDown and Eye
      And Check precedes ghost Confirm, Link and Text Button

  Rule: Each ring precedes Installing...

    Scenario: Read the four Installing... actions
      Given Progress is visible
      When I read the four Installing... actions
      Then each ring precedes Installing...
      And the circular indicators show 25%, 35%, 68% and 85% in order

  Rule: The small shadow disappears while the pointer stays down

    Scenario: Press and hold Press me
      Given Press me shows a small shadow
      When I press and hold Press me
      Then the small shadow disappears while the pointer stays down

  Rule: Press me and the Horizontal and Vertical groups reject activation

    Scenario: Enable Disabled
      Given the buttons are available
      When I enable Disabled
      Then Press me and the Horizontal and Vertical groups reject activation
      And the Disabled selection control stays available and reports a pressed state

  Rule: Press me shows a spinner before its label

    Scenario: Enable Loading
      Given Disabled is off
      When I enable Loading
      Then Press me shows a spinner before its label
      And the horizontal and vertical groups stay available
      And the four Installing... rings still show 25%, 35%, 68% and 85%

  Rule: The loading indicator remains and the shadow does not change

    Scenario: Hold Press me during loading
      Given Loading is active and Disabled and Selected are clear
      And Press me shows its small shadow
      When I hold the primary pointer button down on Press me
      Then the loading indicator remains and the shadow does not change

  Rule: Only Selected shows the selected face and reports a pressed state

    Scenario Outline: Choose Selected with <key>
      Given the size is Medium and Multiple selection is off
      And Compact is the only selection
      And Selected has keyboard focus in Selection group
      When I press <key>
      Then only Selected shows the selected face and reports a pressed state
      And Default returns to its normal width

      Examples:
        | key |
        | Enter |
        | Space |

  Rule: Only Selected remains active

    Scenario: Remove one choice with Space
      Given Multiple selection is on with Selected and Compact active
      And Compact has keyboard focus in Selection group
      When I press Space
      Then only Selected remains active

  Rule: All six Icon-only positions keep their loading indicators

    Scenario: Disable buttons during loading
      Given Loading is active and Disabled is clear
      When I enable Disabled in Options
      Then all six Icon-only positions keep their loading indicators
      And neither Horizontal group nor Vertical group accepts activation
      And the selection controls remain available

  Rule: The affected variants show the selected state without changing their labels

    Scenario: Enable Selected
      Given Loading is off
      When I enable Selected
      Then the affected variants show the selected state without changing their labels

  Rule: Button spacing decreases without losing icons or labels

    Scenario: Choose Compact
      Given the controls have normal spacing
      When I choose Compact
      Then button spacing decreases without losing icons or labels

  Rule: The shadow changes independently of the current selection

    Scenario: Toggle Shadow
      Given the variants are visible
      When I toggle Shadow
      Then the shadow changes independently of the current selection

  Rule: The outlined buttons retain distinct treatments with these labels in order

    Scenario: Inspect the outline row
      Given Outline is visible
      When I inspect the outline row
      Then the outlined buttons retain distinct treatments with these labels in order
        | Label |
        | Primary Button |
        | Normal Button |
        | Danger Button |
        | Warning Button |
        | Success Button |
        | Info Button |
        | Ghost Button |
        | Link Button |
        | Text Button |

  Rule: Primary, Default, Secondary, Ghost, Link and Small show a caret alongside each label

    Scenario: Inspect the six dropdown examples
      Given Dropdown is visible
      When I inspect the six dropdown examples
      Then Primary, Default, Secondary, Ghost, Link and Small show a caret alongside each label

  Rule: One, Two and Three run left to right in Horizontal group and top to bottom in Vertical group

    Scenario: Compare the two groups
      Given the grouped examples are visible
      When I compare the two groups
      Then One, Two and Three run left to right in Horizontal group and top to bottom in Vertical group

  Rule: Selected replaces Compact as the sole selection

    Scenario: Choose Selected in Selection group
      Given Multiple selection is off with Compact selected
      When I choose Selected in Selection group
      Then Selected replaces Compact as the sole selection

  Rule: Compact and Selected remain selected together

    Scenario: Choose Selected with multiple selection enabled
      Given Multiple selection is enabled with Compact selected
      When I choose Selected with multiple selection enabled
      Then Compact and Selected remain selected together

  Rule: Icon-only actions have no visible text

    Scenario: Scroll to Custom color
      Given the last group is below the viewport
      When I scroll to Custom color
      Then icon-only actions have no visible text
      And Custom Button, Outline Button and Icon Button use theme magenta
      And a bell precedes the Icon Button label

  Rule: Disabled, Loading, Selected, Compact and Shadow precede a separator and Multiple selection

    Scenario: Read Options on Button
      Given the default theme is active
      When I read Options on Button
      Then Disabled, Loading, Selected, Compact and Shadow precede a separator and Multiple selection
      And only Shadow is checked and Size reads Medium

  Rule: The small shadow returns without opening another view or adding a status line

    Scenario: Release Press me
      Given Press me is held down
      When I release Press me
      Then the small shadow returns without opening another view or adding a status line

  Rule: Confirm has Check, Abort has Close and Maximize has four outward corners

    Scenario: Read the leading symbols
      Given Icons is visible
      When I read the leading symbols
      Then Confirm has Check, Abort has Close and Maximize has four outward corners
      And the custom example pairs a downward chevron with an eye

  Rule: The caret stays visible and no menu opens

    Scenario: Activate Primary Button in Dropdown
      Given Dropdown is visible
      When I activate Primary Button in Dropdown
      Then the caret stays visible and no menu opens

  Rule: Search, Info, Close, Search, Search and ArrowLeft appear from left to right

    Scenario: Read the six unlabeled actions
      Given Icon-only is visible
      When I read the six unlabeled actions
      Then Search, Info, Close, Search, Search and ArrowLeft appear from left to right

  Rule: A separate ghost button shows a heart inside a 24 pixel square

    Scenario: Inspect Custom size
      Given the six icon actions are visible
      When I inspect Custom size
      Then a separate ghost button shows a heart inside a 24 pixel square

  Rule: The Heart target still measures 24 pixels on each side

    Scenario: Distinguish the Heart target from its drawing
      Given the Heart has a 24 pixel square target at Medium
      When I choose Large
      Then the Heart target still measures 24 pixels on each side
      And its drawing box grows from 16 to 24 pixels

  Rule: Disabled, Loading, Selected and Compact appear from left to right without an initial selection

    Scenario: Read the toggle order
      Given Selection group is visible
      When I read the toggle order
      Then Disabled, Loading, Selected and Compact appear from left to right without an initial selection

  Rule: Only Loading stays selected and Options clears Disabled

    Scenario: Choose Loading in single selection mode
      Given only Disabled is active in Selection group
      When I choose Loading in single selection mode
      Then only Loading stays selected and Options clears Disabled

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Displays a button or a component that looks like a button. |
        | Variants | Visual treatments communicate action priority. |
        | Icons | Icons can lead labels or appear in custom content. |
        | Progress | Buttons can show determinate progress. |
        | Outline | Outlined treatments keep actions visually quiet. |
        | Dropdown | A caret indicates an attached menu. |
        | Selection group | Groups support single or multiple selection. |
        | Icon-only | Compact actions can omit visible labels. |
        | Custom size | A fixed pixel size is available for compact icon actions. |

  Rule: Default takes less horizontal space while Press me keeps its original spacing

    Scenario: Enable Compact from Options
      Given Compact is clear
      When I enable Compact from Options
      Then Default takes less horizontal space while Press me keeps its original spacing

  Rule: Primary Button, Default Button, Secondary Button, Ghost Button, Link Button and Small Button appear in order

    Scenario: Read all six caret labels
      Given the dropdown examples are visible
      When I read all six caret labels
      Then Primary Button, Default Button, Secondary Button, Ghost Button, Link Button and Small Button appear in order

  Rule: Default, Small Button and both primary Search buttons use the selected size

    Scenario Outline: Set Size to <size>
      Given the original example shows Medium
      When I select <size> in Size
      Then Default, Small Button and both primary Search buttons use <size>
      And the Heart target stays 24 pixels across and 24 pixels high
      And all six Icon-only squares measure <face> pixels with centered <icon> pixel symbols

      Examples:
        | size | face | icon |
        | XSmall | 20 | 12 |
        | Small | 24 | 14 |
        | Medium | 32 | 16 |
        | Large | 32 | 24 |

  Rule: Outline Button uses magenta at the expected opacity

    Scenario Outline: Custom color · ready · <step>
      Given Disabled, Loading and Selected are clear
      And the pointer starts <position> relative to Outline Button
      When I <action>
      Then Outline Button uses magenta at <opacity> opacity
      And Custom Button and Icon Button keep the resting 20% fill

      Examples:
        | step | position | action | opacity |
        | Enter | outside | move the pointer inside | 10% |
        | Press | inside | press and hold the pointer | 20% |
        | Release | held inside | release the pointer inside | 10% |
        | Leave | inside after release | move the pointer outside | 20% |

  Rule: Custom Button stays at 15% magenta opacity

    Scenario Outline: Custom color · disabled · <step>
      Given Disabled is checked and Loading is clear
      And the pointer starts <position>
      When I <action>
      Then Custom Button stays at 15% magenta opacity
      And Outline Button and Icon Button stay at 10% magenta opacity
      And no button accepts an action

      Examples:
        | step | position | action |
        | Enter | outside | move the pointer inside |
        | Press | inside | press and hold the pointer |
        | Release | held inside | release the pointer inside |
        | Leave | inside after release | move the pointer outside |

  Rule: Each button keeps its resting 20% magenta fill

    Scenario Outline: Custom color · loading · <step>
      Given Loading is checked and both Disabled and Selected are clear
      And the pointer starts <position>
      When I <action>
      Then each button keeps its resting 20% magenta fill
      And each whole button uses 80% opacity including its label and border
      And each shows a spinner and rejects activation

      Examples:
        | step | position | action |
        | Enter | outside | move the pointer inside |
        | Press | inside | press and hold the pointer |
        | Release | held inside | release the pointer inside |
        | Leave | inside after release | move the pointer outside |

  Rule: The enabled Button shows the expected symbol without visible text

    Scenario Outline: Inspect resting Icon-only position <slot>
      Given Size is Medium and all four selection toggles are clear
      When I inspect position <slot> in Icon-only
      Then the enabled Button shows <symbol> on a <face> face without visible text
      And the 16 pixel symbol sits at the center of a 32 pixel square
      And adjacent squares have 16 pixel gaps
      And the stroke spans two units in the 24 unit drawing
      And no loading indicator appears

      Examples:
        | slot | symbol | face |
        | 1 | Search | primary |
        | 2 | Info | neutral |
        | 3 | Close | danger |
        | 4 | Search | primary |
        | 5 | Search | neutral outlined |
        | 6 | ArrowLeft | transparent ghost |

  Rule: A rotating indicator replaces the symbol in its original position

    Scenario Outline: Show Loading in Icon-only position <slot>
      Given the six Icon-only buttons are ready at Medium
      When I enable Loading in Options
      Then a rotating <loader> replaces the symbol at position <slot>
      And the centered indicator measures 16 pixels inside the unchanged square
      And the button rejects activation

      Examples:
        | slot | loader |
        | 1 | LoaderCircle |
        | 2 | Loader |
        | 3 | Loader |
        | 4 | Loader |
        | 5 | Loader |
        | 6 | LoaderCircle |

  Rule: The original position shows its symbol again without a spinner

    Scenario Outline: Clear Loading in Icon-only position <slot>
      Given the six Icon-only buttons show activity at Medium
      When I clear Loading in Options
      Then position <slot> shows <symbol> again without a spinner
      And its square and symbol keep their original dimensions

      Examples:
        | slot | symbol |
        | 1 | Search |
        | 2 | Info |
        | 3 | Close |
        | 4 | Search |
        | 5 | Search |
        | 6 | ArrowLeft |
```

<!-- gallery-cases-end -->

```gherkin
Feature: Button gallery example

  Rule: Press me keeps its busy state

    Scenario: Try the busy Press me example
      Given Loading is on in Options
      When I activate Press me while it loads
      Then Press me keeps its busy state

  Rule: Only a ready custom button responds to the pointer

    Scenario Outline: Custom color · ready · <step>
      Given Disabled, Loading and Selected are clear
      And the pointer starts <position> relative to Outline Button
      When I <action>
      Then Outline Button uses magenta at <opacity> opacity
      And Custom Button and Icon Button keep the resting 20% fill

      Examples:
        | step | position | action | opacity |
        | Enter | outside | move the pointer inside | 10% |
        | Press | inside | press and hold the pointer | 20% |
        | Release | held inside | release the pointer inside | 10% |
        | Leave | inside after release | move the pointer outside | 20% |

    Scenario Outline: Custom color · disabled · <step>
      Given Disabled is checked and Loading is clear
      And the pointer starts <position>
      When I <action>
      Then Custom Button stays at 15% magenta opacity
      And Outline Button and Icon Button stay at 10% magenta opacity
      And no button accepts an action

      Examples:
        | step | position | action |
        | Enter | outside | move the pointer inside |
        | Press | inside | press and hold the pointer |
        | Release | held inside | release the pointer inside |
        | Leave | inside after release | move the pointer outside |

    Scenario Outline: Custom color · loading · <step>
      Given Loading is checked and both Disabled and Selected are clear
      And the pointer starts <position>
      When I <action>
      Then each button keeps its resting 20% magenta fill
      And each whole button uses 80% opacity including its label and border
      And each shows a spinner and rejects activation

      Examples:
        | step | position | action |
        | Enter | outside | move the pointer inside |
        | Press | inside | press and hold the pointer |
        | Release | held inside | release the pointer inside |
        | Leave | inside after release | move the pointer outside |
```

<a id="scenario-reference-1"></a>

### Kit reference – Icon button size sets all six targets and symbols together

```gherkin
Rule: Icon button size sets all six targets and symbols together
Scenario Outline: Change all six icon targets together
  Given the Icon-only section shows six buttons with Loading off
  When I choose <size> in Size
  Then all six targets measure <target> pixels on each side
  And the six centered symbols measure <symbol> pixels on each side
  And the second symbol shows Info
  And the fourth symbol matches the first Search
  And each adjacent pair has 16 pixels of clear space

  Examples:
    | size   | target | symbol |
    | XSmall | 20     | 12     |
    | Small  | 24     | 14     |
    | Medium | 32     | 16     |
    | Large  | 32     | 24     |
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact Button title opens the button gallery

```gherkin
Rule: The exact Button title opens the button gallery
Scenario: Choose Button among matching titles
  Given the sidebar search contains "button"
  When I choose the row named "Button"
  Then the highlighted row, heading and status name all read "Button"
  And the sidebar search still contains "button"
  And the body shows the Button example
```

<a id="scenario-reference-3"></a>

### Kit reference – Loading shows open rings at the ends and spokes between them

```gherkin
Rule: Loading shows open rings at the ends and spokes between them
Scenario: Distinguish the two moving shapes
  Given the six Medium buttons show their resting drawings
  When I turn on Loading
  Then only the first and last positions show rotating open rings
  And each intervening position shows eight rotating spokes
  And all six centers remain fixed
```

<a id="scenario-reference-4"></a>

### Kit reference – Confirm variants retain distinct appearances

```gherkin
Rule: Confirm variants retain distinct appearances
Scenario: Distinguish the two Confirm examples
  Given I open Button with Loading off
  When I read the Icons row
  Then Confirm appears in positions one and five
  And the fourth control shows Custom Child followed by a downward chevron and an eye
  And the last two controls show a check before Link and Text Button respectively
```

<a id="scenario-reference-5"></a>

### Kit reference – Each settings group applies its own selection mode

```gherkin
Rule: Each settings group applies its own selection mode
Scenario: Select two settings together
  Given Multiple selection is on and Compact is selected in Selection group
  When I choose Selected in that group
  Then both Compact and Selected stay marked
  And Options shows those same two settings checked
  And Disabled and Loading stay clear

Scenario: Replace the previous choice
  Given Multiple selection is off and Compact alone is selected in Selection group
  When I choose Selected in that group
  Then Selected is the sole marked choice
  And Compact clears in Options
```

<a id="scenario-reference-6"></a>

### Kit reference – Symbol size changes preserve target centers and allow a reset

```gherkin
Rule: Symbol size changes preserve target centers and allow a reset
Scenario: Enlarge the drawings while keeping the target centers
  Given Medium is active with Loading off
  When I choose Large and return to the bottom
  Then all six centers keep their Medium positions
  And the Search, Info, Close, Search, Search and ArrowLeft boxes grow from 16 to 24 pixels
  And the separate heart drawing grows inside its unchanged 24-pixel target

Scenario: Restore the six symbols from the menu
  Given Large shows two open rings around four spoke spinners
  When I clear Loading in Options
  Then the second button shows Info and the sixth shows ArrowLeft
  And the heart replaces the separate spoke spinner
  And the Selection group shows Loading off
```

## Verbs (actions)

I activate Press me while it loads.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I activate Press me while it loads, Press me keeps its busy state.

## Invariants

The loading indicator stays visible until I clear Loading.
The two joined groups stay available during Loading.
Options and Selection group share Disabled, Loading, Selected and Compact.
Only the heart overrides Size. Small Button follows Size.
An activation adds no receipt, status line or counter. Save belongs to the separate application example.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Icons | Use leading Check for Confirm, Close for Abort and Maximize for Maximize. Check also precedes Link and Text Button. Preserve the composed ChevronDown and Eye pair. |
| Progress and Dropdown | Place progress rings before the labels. A trailing Caret uses 75 percent of the normal foreground opacity. |
| Icon-only | Show Search, Info, Close, Search, Search and ArrowLeft in order. The first and last specify LoaderCircle for loading. |
| Custom size and Custom color | Keep Heart in the compact button and Bell before Icon Button in the custom palette. |

### Light · Pressed style, Variants, Icons, Progress, Outline, Dropdown, Horizontal group heading

[![Light · Pressed style, Variants, Icons, Progress, Outline, Dropdown, Horizontal group heading](../../../design/explorer-review/reference/light/10-button.jpg)](../../../design/explorer-review/reference/light/10-button.jpg)

### Light · Dropdown, Horizontal group, Vertical group, Selection group, Icon-only, Custom size, Custom color

[![Light · Dropdown, Horizontal group, Vertical group, Selection group, Icon-only, Custom size, Custom color](../../../design/explorer-review/reference/light/10-button-page2.jpg)](../../../design/explorer-review/reference/light/10-button-page2.jpg)

### Dark · Pressed style, Variants, Icons, Progress, Outline, Dropdown, Horizontal group heading

[![Dark · Pressed style, Variants, Icons, Progress, Outline, Dropdown, Horizontal group heading](../../../design/explorer-review/reference/dark/10-button.jpg)](../../../design/explorer-review/reference/dark/10-button.jpg)

<!-- end Kit sections -->

## Verification

Run every [gallery example](#scenarios) in Local and signed Server modes.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Pressed style.** Press the shadowed button and observe the shadow disappear. Release it and verify the normal style returns. [button_story.rs:144](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L144-L153)
- **Variants.** Activate each enabled variant. Check disabled and selected examples independently. [button_story.rs:156](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L156-L267)
- **Icons.** Compare icon placement and icon-only naming. Activate the enabled controls by keyboard. [button_story.rs:270](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L270-L353)
- **Progress.** Compare the four determinate values. Check each ring, accessible value and exact `Installing...` label. [button_story.rs:356](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L356-L386)
- **Outline.** Compare the outlined states by style. Check selection, disabling, and keyboard focus. [button_story.rs:389](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L389-L489)
- **Dropdown.** Compare the caret styles and activate each bound button. Verify a menu action only where the source binds one. [button_story.rs:492](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L492-L559)
- **Horizontal group.** Activate each segment and verify the pressed state and adjacency. Toggle the shared Selected flag separately. [button_story.rs:562](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L562-L590)
- **Vertical group.** Activate each segment and verify the pressed state and vertical focus order. Toggle the shared Selected flag separately. [button_story.rs:593](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L593-L622)
- **Selection group.** Choose different group entries and check that the intended selection changes once. [button_story.rs:625](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L625-L659)
- **Icon-only.** Compare the six symbols without visible labels. Check [all six positions](../checks/04-acceptance/visuals.md#icon-only-proportions-and-states) at every size. Loading replaces Info at position two. Position four shows Search at the same size as position one. These examples have no click handler. [button_story.rs:662](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L662-L719)
- **Custom size.** Compare the custom dimensions against the reference and verify the full press target. [button_story.rs:722](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L722-L733)
- **Custom color.** Compare focus and [five pointer states](../checks/04-acceptance/visuals.md#custom-color-pointer-comparison) on each face in both themes. [button_story.rs:736](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L736-L769)

[Section measurements and visual checks](../checks/04-acceptance/visuals.md)
