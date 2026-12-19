# Feature: Icon — Story

## Context

This example tracks the action name and glyph. Kit registers `IconStory` for this panel. Activate Search and read “Search selected from the button.” Compare the copied symbol, button and custom size examples.

<!-- kit-reference-start -->
## Kit reference for Icon

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/icon_story.rs`.

Page title — **Icon**

Page description — “SVG Icons based on Lucide.dev”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| SVG bytes | Embedded icons share the same sizing, colors, and loading behavior. |
| Cloning and views | Both arrows retain their SVG bytes and 90° rotation. |
| Icons | Common interface symbols from the bundled icon set. |
| Color | Icons inherit semantic foreground colors. |
| Icon Buttons | Icons can be used as compact button content. |
| Custom Size | Explicit dimensions support dense controls and counters. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Info](../../../design/kit-icons/info.svg) · [Map](../../../design/kit-icons/map.svg) · [Bot](../../../design/kit-icons/bot.svg) · [Github](../../../design/kit-icons/github.svg) · [Calendar](../../../design/kit-icons/calendar.svg) · [Globe](../../../design/kit-icons/globe.svg) · [Heart](../../../design/kit-icons/heart.svg) · [Maximize](../../../design/kit-icons/maximize.svg) · [Minimize](../../../design/kit-icons/minimize.svg) · [HeartOff](../../../design/kit-icons/heart-off.svg) · [Search](../../../design/kit-icons/search.svg) · [ArrowUp](../../../design/kit-icons/arrow-up.svg) · [LoaderCircle](../../../design/kit-icons/loader-circle.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/info.svg" width="24" height="24" alt="Info"> | Info | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/map.svg" width="24" height="24" alt="Map"> | Map | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/bot.svg" width="24" height="24" alt="Bot"> | Bot | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/github.svg" width="24" height="24" alt="Github"> | Github | 24 × 24 | See drawing |
| <img src="../../../design/kit-icons/calendar.svg" width="24" height="24" alt="Calendar"> | Calendar | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/globe.svg" width="24" height="24" alt="Globe"> | Globe | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/heart.svg" width="24" height="24" alt="Heart"> | Heart | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/maximize.svg" width="24" height="24" alt="Maximize"> | Maximize | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/minimize.svg" width="24" height="24" alt="Minimize"> | Minimize | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/heart-off.svg" width="24" height="24" alt="HeartOff"> | HeartOff | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/search.svg" width="24" height="24" alt="Search"> | Search | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/arrow-up.svg" width="24" height="24" alt="ArrowUp"> | ArrowUp | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/loader-circle.svg" width="24" height="24" alt="LoaderCircle"> | LoaderCircle | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/34-icon.jpg](../../../design/explorer-review/reference/light/34-icon.jpg) | 1141 × 1399 | 203, 303, 403, 462, 562, 613, 713, 770, 870, 935, 1035, 1088 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 34-icon](../../../design/explorer-review/reference/light/34-icon.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Icon | 272 | 62 | 45 | 17 |
| SVG Icons based on Lucide.dev | 272 | 100 | 227 | 12 |
| SVG bytes | 272 | 156 | 74 | 15 |
| Embedded icons share the same sizing, colors, and loading behavior. | 272 | 179 | 386 | 11 |
| Actions | 825 | 230 | 48 | 11 |
| Choose a button or menu item to try the icon slots. | 511 | 270 | 322 | 13 |
| Cloning and views | 272 | 356 | 130 | 15 |
| Both arrows retain their SVG bytes and 90° rotation. | 272 | 379 | 288 | 11 |
| Icons | 272 | 515 | 37 | 12 |
| Common interface symbols from the bundled icon set. | 272 | 538 | 302 | 11 |
| Color | 272 | 666 | 38 | 12 |
| Icons inherit semantic foreground colors. | 272 | 689 | 230 | 11 |
| Icon Buttons | 272 | 823 | 90 | 12 |
| Icons can be used as compact button content. | 272 | 846 | 257 | 11 |
| Custom Size | 272 | 988 | 89 | 12 |
| Explicit dimensions support dense controls and counters. | 272 | 1011 | 319 | 11 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `enter` | Confirm | Shared | `component/src/menu/popup_menu.rs#L36` |
| `escape` | Cancel | Shared | `component/src/menu/popup_menu.rs#L37` |
| `up` | Select Up | Shared | `component/src/menu/popup_menu.rs#L38` |
| `down` | Select Down | Shared | `component/src/menu/popup_menu.rs#L39` |
| `left` | Select Left | Shared | `component/src/menu/popup_menu.rs#L40` |
| `right` | Select Right | Shared | `component/src/menu/popup_menu.rs#L41` |

### Appearance and events

![Six Kit Icon sections](../../../design/explorer-review/reference/light/34-icon.jpg)

The page has six centered examples. All frame edges start at x=271 and end at x=1124.
The first frame starts at y=203. The last frame ends at y=1088.
The reference uses Scalable Vector Graphics (SVG) for the following symbols.

| Section | Frame rows | What the user sees |
| --- | --- | --- |
| SVG bytes | 203–303 | Two circular lenses, Search, Searching and Actions share a center at y=236. The message sits below them. |
| Cloning and views | 403–462 | Clone precedes the first arrow. Entity precedes the second. Both arrows point right after a 90° turn. |
| Icons | 562–613 | Seven 18-pixel symbols sit at y=588. Centers start at x=596 and advance by 34 pixels. |
| Color | 713–770 | Green Maximize opens outward at x=678. Red Minimize turns inward at x=718. Both use 24-pixel boxes. |
| Icon Buttons | 870–935 | Gray heart, red crossed heart and green heart sit at x=650, 698 and 746. Their centers share y=903. |
| Custom Size | 1035–1088 | A 20-pixel outlined square centers the number 10 at x=698, y=1062. |

The seven symbols show information, map, robot, GitHub, calendar, globe and heart in that order.
Each heart uses a 16-pixel symbol inside a 32-pixel ghost button. Keep the slash visible only on the middle heart.
Search uses a round lens with a diagonal handle. The two standalone examples use 14 and 24 pixels.
The initial message reads “Choose a button or menu item to try the icon slots.”

| Trigger | Visible response |
| --- | --- |
| Click Search | The message changes to “Search selected from the button.” |
| Click Actions | One menu item shows the Search lens and the word Search. The message stays unchanged. |
| Choose that item | The menu closes. The message changes to “Search selected from the menu.” |
| Press Escape in the menu | The menu closes. The preceding message remains. |
| Press Searching | The open ring keeps rotating. The message remains. |
| Press a heart or the counter | The symbol, color, count and message remain unchanged. |

The search command has no text field or filter. The gallery search field belongs to the sidebar.
The spinner makes one turn in 800 milliseconds. It accelerates and decelerates on each turn.
Its angle varies with time. Its center, label and button width remain fixed.
See `component/src/spinner.rs` and `component/src/button/button_icon.rs` under the Kit crates directory.

[See the scenarios for Loading preserves the last icon menu result](#scenario-reference-1).

### Pointer and keyboard behavior

Click Search or focus it and use Enter or Space. The adjacent Searching button stays busy. Use the arrow keys in the open Actions menu.

### Open Icon from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/34-icon.jpg)

The desktop sidebar places **Icon** at position 34, counting Introduction as the first page.
Searching for `icon` leaves only **Icon**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

The action order is Search, Searching, Actions, three unnamed heart buttons and the counter 10.
The seven standalone symbols in Icons do not add seven more actions. Use the image to distinguish the three hearts.

### Distinguishing similar outlines

Use the original 24 by 24 grid. The Search lens has radius 8 and center (11,11).
Its handle reaches (21,21). The Search button and its menu counterpart use the same lens.
The Searching control shows the broken LoaderCircle ring in place of the lens.
The two arrow shafts cross the middle from (5,12) to (19,12) after rotation.
Each arrowhead reaches back to (12,5) and (12,19).
Maximize and Minimize each use four separate rounded corners. Keep their centers empty.
Maximize bends at the outer corners. Minimize bends toward the center.
The Github drawing uses a solid silhouette. Keep the other six drawings in that row as outlines.

[See the scenarios for Copying icons preserves both illustrated rotations](#scenario-reference-2).


### Actions in a 953 × 1038 light window

The two lenses center at x 423 and 458. Search, Searching and Actions center at x 531, 648 and 755.
All five centers share y 236. The message starts at x 416 under the first lens.
The menu spans approximately x 719–848 and y 255–290. It aligns with the left edge of Actions.
The only item has a small lens before Search.
The right arrows center at x 584 and 682. The seven symbols run from x 502 to 706.
The three heart centers sit at x 556, 604 and 652 on y 903.

[See the scenarios for The crossed heart leaves the last icon menu report visible](#scenario-reference-3).


### Compare the three heart buttons with the standalone symbols

The following centers use the live 953 × 1038 light Mac window at the top of Icon.
Both right arrows sit at y 433. Clone precedes the arrow at x 584 and Entity precedes the arrow at x 682.
The seven unboxed symbols share y 588. Their centers are x 502, 536, 570, 604, 638, 672 and 706.
Green Maximize and red Minimize sit at (584, 742) and (624, 742).

[See the scenarios for Ghost buttons preserve their distinct icon treatments](#scenario-reference-4).

At the bottom scroll limit the three centers move to y 783.
Custom Size shows 10 in a single 20-pixel outlined square at (604, 942). The square contains no heart.
The top section keeps its latest search response above Cloning and views.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Icon in the component gallery

  Background:
    Given I use a fresh gallery in Local or signed Server mode on a supported host

  Rule: The gallery shows Search, Searching and Actions above Cloning and views, Icons, Color, Icon Buttons and Custom Size

    Scenario: Open Icon
      Given I have the component gallery open
      When I open Icon
      Then the gallery shows Search, Searching and Actions above Cloning and views, Icons, Color, Icon Buttons and Custom Size
      And the initial result reads “Choose a button or menu item to try the icon slots.”

  Rule: Replace glyph, Ready and Reset are absent

    Scenario: Reject legacy Icon controls
      Given the Icon gallery is open
      When I read the available controls and result
      Then Replace glyph, Ready and Reset are absent
      And the initial result reads “Choose a button or menu item to try the icon slots.”

  Rule: A 16 pixel square contains one dark circular lens and a lower right handle

    Scenario: Inspect the Search button lens
      Given the first row includes Search
      When I inspect the symbol before Search
      Then a 16 pixel square contains one dark circular lens and a lower right handle
      And the lens has a smooth outline without a blue diamond

  Rule: The report reads Search selected from the button.

    Scenario: Choose Search
      Given the Search action is ready
      When I choose Search
      Then the report reads Search selected from the button.

  Rule: Choose Search in the menu. The menu closes and the report reads Search selected from the menu.

    Scenario: Choose Search in the menu
      Given Actions is open
      When I choose Search in the menu
      Then the menu closes and the report reads Search selected from the menu.

  Rule: Clone and Entity each precede a large right arrow with the same length and stroke

    Scenario: Compare Clone and Entity
      Given the arrow examples are visible
      When I compare Clone and Entity
      Then Clone and Entity each precede a large right arrow with the same length and stroke

  Rule: The small and large lenses measure 14 and 24 pixels at the default size

    Scenario: Compare the sizes and colors
      Given the icon samples are visible
      When I compare the sizes and colors
      Then the small and large lenses measure 14 and 24 pixels at the default size
      And the color examples retain distinct foregrounds and the compact buttons keep their icons centered
      And the counter reads 10

  Rule: SVG bytes, Cloning and views, Icons, Color, Icon Buttons and Custom Size appear in order

    Scenario: Read the six section headings
      Given the Icon page is open
      When I read the six section headings
      Then SVG bytes, Cloning and views, Icons, Color, Icon Buttons and Custom Size appear in order
      And each heading and its description sit above one framed example

  Rule: A small magnifying glass precedes a larger primary-colored magnifying glass

    Scenario: Read the samples from left to right
      Given SVG bytes is visible
      When I read the samples from left to right
      Then a small magnifying glass precedes a larger primary-colored magnifying glass
      And each lens forms one continuous circular outline with a single lower right handle
      And Search has a leading magnifying glass and Searching has a rotating open circle
      And Actions follows without a leading icon and the message appears below the row
      And no Replace glyph control appears

  Rule: The circle continues to rotate and the initial message remains

    Scenario: Try to activate Searching
      Given the initial message is visible
      When I try to activate Searching
      Then the circle continues to rotate and the initial message remains

  Rule: The menu contains only Search with the same magnifying glass

    Scenario: Open Actions
      Given the Search button has reported its selection
      When I open Actions
      Then the menu contains only Search with the same magnifying glass
      And the button report remains until I choose the menu command

  Rule: The menu disappears and “Search selected from the button.” remains

    Scenario: Press Escape in Actions
      Given Actions is open after a button selection
      When I press Escape in Actions
      Then the menu disappears and “Search selected from the button.” remains

  Rule: One centered row contains seven symbols in this order

    Scenario: Read the symbols in order
      Given the Icons section is visible
      When I read the symbols in order
      Then one centered row contains seven symbols in this order
        | Position | Symbol |
        | 1 | Info inside a circle |
        | 2 | Folded map |
        | 3 | Robot head |
        | 4 | GitHub mark |
        | 5 | Calendar |
        | 6 | Globe with meridians |
        | 7 | Outline heart |

  Rule: Green Maximize has four outward corners and red Minimize has four inward corners

    Scenario: Compare the two corner symbols
      Given the Color section is visible
      When I compare the two corner symbols
      Then green Maximize has four outward corners and red Minimize has four inward corners
      And the symbols have equal dimensions

  Rule: A gray outline heart precedes a red crossed-out heart and a green outline heart

    Scenario: Read the three compact controls
      Given the Icon Buttons section is visible
      When I read the three compact controls
      Then a gray outline heart precedes a red crossed-out heart and a green outline heart
      And the buttons have no text or resting fill

  Rule: 10 sits centered inside a single 20 pixel square border at the default size

    Scenario: Read Custom Size
      Given the compact outlined counter is visible
      When I read Custom Size
      Then 10 sits centered inside a single 20 pixel square border at the default size

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | SVG Icons based on Lucide.dev |
        | SVG bytes | Embedded icons share the same sizing, colors, and loading behavior. |
        | Cloning and views | Both arrows retain their SVG bytes and 90° rotation. |
        | Icons | Common interface symbols from the bundled icon set. |
        | Color | Icons inherit semantic foreground colors. |
        | Icon Buttons | Icons can be used as compact button content. |
        | Custom Size | Explicit dimensions support dense controls and counters. |

  Rule: Press Enter on the menu action. The menu closes and the report reads Search selected from the menu.

    Scenario: Press Enter on the menu action
      Given Actions is open with Search focused
      When I press Enter on the menu action
      Then the menu closes and the report reads Search selected from the menu.

  Rule: Activate sample without a new report. The result stays Search selected from the button.

    Scenario Outline: Activate <sample> without a new report
      Given the result reads Search selected from the button.
      When I activate <sample>
      Then the result stays Search selected from the button.
      And <sample> retains its shape and color

      Examples:
        | sample |
        | gray heart |
        | crossed red heart |
        | green heart |
        | outlined 10 |
```

<!-- gallery-cases-end -->

Run the [complete gallery scenarios](#scenarios) with the [measured Kit layout](../checks/04-acceptance/visuals.md).
The two examples below introduce the gallery. The linked scenarios also govern the result, menu and other four sections.

```gherkin
Feature: Identify a command by its symbol

  Rule: The busy example remains distinct from the available command

    Scenario: B4 — I inspect Search and Searching
      Given the gallery shows the inline search example
      When I inspect Search and Searching
      Then Search shows a magnifying glass and Searching shows a rotating open circle

    Scenario: B5 — I inspect Custom Size
      Given the Icon panel is open
      When I inspect Custom Size
      Then I see 10 centered inside a small outlined square
```

<a id="scenario-reference-1"></a>

### Kit reference – Loading preserves the last icon menu result

```gherkin
Rule: Loading preserves the last icon menu result
Scenario: Keep the last menu result during loading
  Given I choose Search from Actions
  And the message reads "Search selected from the menu."
  When I press Searching
  Then the same message remains below the controls
  And the loader changes angle without moving the Searching label
```

<a id="scenario-reference-2"></a>

### Kit reference – Copying icons preserves both illustrated rotations

```gherkin
Rule: Copying icons preserves both illustrated rotations
Scenario: Preserve the two rotated copies
  Given the two right arrows have equal dimensions
  When I choose Search from Actions
  Then both arrowheads still point right
  And the colored corner symbols keep their original directions
  And only the middle heart has a diagonal slash
```

<a id="scenario-reference-3"></a>

### Kit reference – The crossed heart leaves the last icon menu report visible

```gherkin
Rule: The crossed heart leaves the last icon menu report visible
Scenario: Keep the menu report after pressing the crossed heart
  Given I press Search and open Actions
  And the button report remains visible under the lenses
  And I select Search with Down and Return
  When I press the red crossed heart
  Then the report still reads "Search selected from the menu."
  And the red slash stays on the middle heart
```

<a id="scenario-reference-4"></a>

### Kit reference – Ghost buttons preserve their distinct icon treatments

```gherkin
Rule: Ghost buttons preserve their distinct icon treatments
Scenario: Compare the three ghost buttons
  Given the Icon Buttons section is visible at the top scroll position
  When I inspect the symbols at y 903
  Then the gray outline heart centers at x 556
  And the red crossed heart centers at x 604
  And the green outline heart centers at x 652
  And all three outlines occupy about 15 pixels across inside their 32-pixel buttons
  And the middle heart alone has a diagonal slash
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I inspect Search and Searching | Search shows a magnifying glass and Searching shows a rotating open circle |
| B5 | I inspect Custom Size | I see 10 centered inside a small outlined square |
| Menu | Choose Search by pointer or Enter | The menu closes and reports the menu selection. |
| Dismiss | Press Escape | The menu closes and retains the button report. |
| Samples | Press a heart or 10 | The previous report and the sample stay unchanged. |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. The busy example remains distinct from the available command.

L2. Only Search changes the report. The button and menu identify their own selections.
L3. Each section keeps its heading, description, frame and ordered samples.

## Invariants

I1. A symbol change preserves the command name.
I2. Repeating an observation leaves the action name and glyph unchanged.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| SVG bytes | Two magnifying glasses precede Search with a magnifier, Searching with a rotating broken circle and Actions. |
| Cloning and views | Clone and Entity each have the same right arrow. |
| Icons | Info, Map, Bot, GitHub, Calendar, Globe and Heart appear in order. |
| Color | Green Maximize comes before red Minimize. |
| Icon Buttons | Gray Heart, red HeartOff and green Heart appear in order. |
| Custom Size | The compact outlined button shows 10 without a symbol. |

### Light · SVG bytes, Cloning and views, Icons, Color, Icon Buttons and Custom Size

[![Light · SVG bytes, Cloning and views, Icons, Color, Icon Buttons and Custom Size](../../../design/explorer-review/reference/light/34-icon.jpg)](../../../design/explorer-review/reference/light/34-icon.jpg)

<!-- end Kit sections -->

## Verification

Run each scenario with independent data. Verify each supported case in Local and signed Server modes. Compare preview and detail where available.
Run the simulated desktop in Local and in-process Server modes as a separate check.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/06-visuals.md#icon) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and signed Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

Scalable Vector Graphics (SVG) is the image format in these examples.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 SVG bytes | Activate Search. Its message reads “Search selected from the button.” Searching shows the loading symbol. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L85-L144) |
| 02 Cloning and views | Compare Clone and Entity. Both arrows retain the same 90-degree rotation. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L147-L156) |
| 03 Icons | Count seven symbols from Info to Heart. Map appears second. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L159-L169) |
| 04 Color | Compare Maximize and Minimize. The first is green and the second is red. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L172-L184) |
| 05 Icon Buttons | Compare the three heart buttons. The middle symbol is red and crossed out. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L187-L220) |
| 06 Custom Size | Read the compact outlined control. Its label is 10. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L223-L233) |

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
