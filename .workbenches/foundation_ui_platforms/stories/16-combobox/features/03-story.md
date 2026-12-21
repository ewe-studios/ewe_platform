# Combobox gallery example

## Context

The Kit gallery registers [ComboboxStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L84) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- kit-reference-start -->
## Kit reference for Combobox

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/combobox_story.rs`.

Page title — **Combobox**

Page description — “An autocomplete input paired with a searchable dropdown list.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | — |
| Multiple | — |
| Groups | — |
| Disabled items | — |
| Icons | — |
| Check icon | — |
| Footer | — |
| Custom trigger | — |
| Badges | — |
| Maximum selections | — |
| Pinned items | — |
| Rich items | — |
| Overflow | — |
| Count | — |
| Values | Read selected values from each delegate. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Check](../../../design/kit-icons/check.svg) · [Cpu](../../../design/kit-icons/cpu.svg) · [Heart](../../../design/kit-icons/heart.svg) · [Globe](../../../design/kit-icons/globe.svg) · [BookOpen](../../../design/kit-icons/book-open.svg) · [Star](../../../design/kit-icons/star.svg) · [CircleCheck](../../../design/kit-icons/circle-check.svg) · [Plus](../../../design/kit-icons/plus.svg) · [Palette](../../../design/kit-icons/palette.svg) · [Close](../../../design/kit-icons/close.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="Check"> | Check | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/cpu.svg" width="24" height="24" alt="Cpu"> | Cpu | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/heart.svg" width="24" height="24" alt="Heart"> | Heart | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/globe.svg" width="24" height="24" alt="Globe"> | Globe | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/book-open.svg" width="24" height="24" alt="BookOpen"> | BookOpen | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/star.svg" width="24" height="24" alt="Star"> | Star | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/circle-check.svg" width="24" height="24" alt="CircleCheck"> | CircleCheck | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/plus.svg" width="24" height="24" alt="Plus"> | Plus | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/palette.svg" width="24" height="24" alt="Palette"> | Palette | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/close.svg" width="24" height="24" alt="Close"> | Close | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/inbox.svg" width="24" height="24" alt="Inbox"> | Inbox | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/18-combobox.jpg](../../../design/explorer-review/reference/light/18-combobox.jpg) | 1141 × 1399 | 203, 268, 360, 425, 517, 582, 674, 739, 831, 896, 988, 1053, 1145, 1210, 1302, 1367 |
| [light/18-combobox-page2.jpg](../../../design/explorer-review/reference/light/18-combobox-page2.jpg) | 1141 × 1399 | 226, 291, 383, 448, 540, 605, 697, 762, 854, 919, 1011, 1076, 1168, 1329 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 18-combobox](../../../design/explorer-review/reference/light/18-combobox.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Combobox | 272 | 61 | 117 | 18 |
| An autocomplete input paired with a searchable dropdown list. | 272 | 99 | 449 | 16 |
| Default | 272 | 156 | 51 | 12 |
| Search and choose one option. | 272 | 179 | 170 | 11 |
| Select framework... | 570 | 230 | 123 | 11 |
| Multiple | 272 | 313 | 56 | 15 |
| Select frameworks... | 570 | 387 | 130 | 11 |
| Groups | 272 | 470 | 51 | 15 |
| Organize results into groups. | 272 | 493 | 158 | 11 |
| Apples | 569 | 544 | 44 | 14 |
| Disabled items | 272 | 626 | 105 | 13 |
| Keep unavailable options visible. | 272 | 650 | 178 | 11 |
| Icons | 272 | 784 | 37 | 12 |
| Show icons in options and the trigger. | 272 | 807 | 209 | 11 |
| Select industry category | 570 | 858 | 157 | 14 |
| Check icon | 272 | 941 | 79 | 12 |
| Select framework... | 570 | 1015 | 123 | 11 |
| Footer | 272 | 1098 | 46 | 12 |
| Harvard University | 570 | 1172 | 118 | 14 |
| Custom trigger | 272 | 1255 | 108 | 15 |
| Render custom trigger content. | 272 | 1278 | 172 | 11 |

[Light · 18-combobox-page2](../../../design/explorer-review/reference/light/18-combobox-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Combobox | 272 | 61 | 117 | 18 |
| An autocomplete input paired with a searchable dropdown list. | 272 | 99 | 449 | 16 |
| Badges | 272 | 179 | 53 | 15 |
| Show removable selected badges. | 272 | 202 | 188 | 11 |
| Maximum selections | 272 | 336 | 147 | 12 |
| Limit how many items can be selected. | 272 | 359 | 213 | 11 |
| Select up to 2 frameworks | 570 | 410 | 167 | 13 |
| Pinned items | 272 | 493 | 92 | 12 |
| Keep required items selected. | 272 | 516 | 167 | 11 |
| Select framework... | 570 | 567 | 123 | 11 |
| Rich items | 272 | 650 | 74 | 12 |
| Render supporting content in option rows. | 272 | 673 | 233 | 11 |
| Select framework... | 570 | 724 | 119 | 11 |
| Overflow | 272 | 807 | 64 | 12 |
| Collapse selections after a visible limit. | 272 | 830 | 215 | 11 |
| Count | 272 | 964 | 42 | 12 |
| Values | 272 | 1121 | 46 | 12 |
| Read selected values from each delegate. | 272 | 1144 | 231 | 11 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `up` | Select Up | Shared | `base/src/combobox.rs#L18` |
| `down` | Select Down | Shared | `base/src/combobox.rs#L19` |
| `enter` | Confirm | Shared | `base/src/combobox.rs#L20` |
| `escape` | Cancel | Shared | `base/src/combobox.rs#L30` |

### Choose from grouped food results

Keep Fruits, Vegetables and Beverages separate. Within Vegetables show Carrots, Broccoli and Spinach in order before filtering.

[See the scenarios for Food results stay grouped during selection](#scenario-reference-1).

### Open Combobox from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/18-combobox.jpg)

The desktop sidebar places **Combobox** at position 18, counting Introduction as the first page.
Searching for `combobox` leaves only **Combobox**. Keep the heading and status name equal to the selected row.

### Position the open dropdown

The default popup leaves six pixels between the trigger and the surface. It starts eight pixels above its final position.
It moves down and fades in over 150 milliseconds. Motion slows near the end. The shadow becomes visible after the surface starts to appear.
Closing removes the surface immediately. Reduced motion shows the final position on the first frame.

Kit sources under `crates` — `component/src/searchable_list/state.rs`, `component/src/popover.rs`.

### Live Kit observation on Mac

The closed page exposes fourteen popup controls and one additional button. Use their section labels to distinguish the controls.

### Filter groups and preserve disabled rows

Match a substring without regard to case. A group name alone reveals the complete group when no child name matches.
If children match, retain only those matching children. Keep the original row order.
The grouped example starts with Apples. The separate Disabled items example also disables Bananas.

| Query | Heading | Results in order | Unavailable choices |
| --- | --- | --- | --- |
| Fruits | Fruits | Apples, Bananas, Cherries | None |
| Vegetables | Vegetables | Carrots, Broccoli, Spinach | Broccoli |
| BEVERAGES | Beverages | Tea, Coffee, Juice | Coffee |
| RoC | Vegetables | Broccoli | Broccoli |
| offee | Beverages | Coffee | Coffee |

[See the scenarios for A typed university can become a new choice](#scenario-reference-2).

Kit sources — `crates/story/src/stories/combobox_story.rs` and `crates/component/src/searchable_list/vec.rs`.

### Symbols by state

Show [Check](../../../design/kit-icons/check.svg) for a selected option. The default empty list uses [Inbox](../../../design/kit-icons/inbox.svg). Preserve custom empty content where the example supplies it.

Kit source under `crates/component/src` — `searchable_list/item.rs`, `select.rs`, `combobox.rs`.

### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Featured option | Featured |
| Multiple, description | Select more than one option. |
| Check icon, description | Replace the default selection mark. |
| Footer, description | Add an action below the option list. |
| Footer, empty field | Select university |
| Count, description | Summarize selections as a count. |


### Pair the five industry names with their drawings

Icons starts with Select industry category. The open list offers Search… and these choices in order.

| Choice | Original Kit symbol |
| --- | --- |
| Information Technology | [Cpu](../../../design/kit-icons/cpu.svg) |
| Healthcare | [Heart](../../../design/kit-icons/heart.svg) |
| Finance | [Globe](../../../design/kit-icons/globe.svg) |
| Education | [BookOpen](../../../design/kit-icons/book-open.svg) |
| Entertainment | [Star](../../../design/kit-icons/star.svg) |

[See the scenarios for The closed industry field preserves the selected icon](#scenario-reference-3).

Icons accepts one industry at a time. Choosing another industry replaces both the symbol and the name.


### Read the open rows in each example

These observations use the live Kit window at 953 × 1038. Use the first image for the initial upper controls.
The second image shows the lower controls before interaction. The open measurements below use the narrower window.
Each trigger measures 280 × 32 pixels. The list follows the trigger width. The row centers are 31 pixels apart.
The search row has a magnifier on the left. A nonempty query adds a cross on the right.

| Examples | Rows in original order |
| --- | --- |
| Default, Multiple, Check icon, Custom trigger, Pinned items, Rich items | Next.js, SvelteKit, Nuxt.js, Remix, Astro |
| Badges, Maximum selections, Overflow, Count | React, Nextjs, Angular, VueJS, Django, Astro, Remix, Svelte, SolidJS, Qwik |
| Disabled items | Apples, Bananas, Cherries, Carrots, Broccoli |
| Groups | Fruits above Apples, Bananas, Cherries. Vegetables above Carrots, Broccoli, Spinach. Beverages above Tea, Coffee, Juice. |
| Footer | Harvard University, MIT, Stanford, Cambridge |

Keep the two spellings Next.js and Nextjs. The lists use different names.
At the bottom scroll limit, Overflow opens below y 542. Count opens above its trigger from y 309 to 662.
Both lists keep Search… first and Qwik last.

[See the scenarios for Custom combobox lists keep disabled and new results distinct](#scenario-reference-4).

### Distinguish checks, limits and selection reports

Kit `combobox_story.rs` uses separate selections for these controls.
The live panel keeps the trigger at x 464–743. The standard check sits near x 727.
In Rich items the selected Next.js row has its check near x 589 and a dark Featured badge at x 658–716.
The other four rows have no badge.

[See the scenarios for Combobox variants preserve their selection limits and indicators](#scenario-reference-5).

Use a 16-pixel red circle with a 10-pixel white digit. Leave six pixels before “frameworks selected”.
With no choices, show “Select frameworks”. Overflow and Count have no trailing chevron.
Values centers one left-aligned block. Read basic, grouped, multi_badges and multi_count from top to bottom.
After the changes above, basic remains []. The shorter last row moves the whole block from x 351 to x 389.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Combobox in the component gallery

  Rule: Default prompts Select framework... and Multiple prompts Select frameworks...

    Scenario: Open Combobox
      Given I have the component gallery open
      When I open Combobox
      Then Default prompts Select framework... and Multiple prompts Select frameworks...
      And Groups, Disabled items, Icons, Check icon, Footer and Custom trigger follow
      And Badges, Maximum selections, Pinned items, Rich items, Overflow, Count and Values complete the page

  Rule: Next.js, SvelteKit, Nuxt.js, Remix and Astro appear in order under Search…

    Scenario: Open the framework list
      Given Default has no choice
      When I open the framework list
      Then Next.js, SvelteKit, Nuxt.js, Remix and Astro appear in order under Search…

  Rule: Only SvelteKit remains

    Scenario: Search for sVeLtE
      Given the framework list is open
      When I search for sVeLtE
      Then only SvelteKit remains

  Rule: The list closes and both the trigger and basic value identify SvelteKit

    Scenario: Press Enter
      Given SvelteKit is the only match
      When I press Enter
      Then the list closes and both the trigger and basic value identify SvelteKit

  Rule: Next.js and Remix remain selected together and Default stays independent

    Scenario: Add Remix
      Given the first choice in Multiple is Next.js
      When I add Remix
      Then Next.js and Remix remain selected together and Default stays independent

  Rule: Fruits contains Apples, Bananas and Cherries

    Scenario: Open Groups
      Given Groups starts with Apples
      When I open Groups
      Then Fruits contains Apples, Bananas and Cherries
      And Vegetables contains Carrots, Broccoli and Spinach
      And Beverages contains Tea, Coffee and Juice in order

  Rule: The trigger and grouped value both identify Tea

    Scenario: Choose Tea
      Given the grouped list is open
      When I choose Tea
      Then the trigger and grouped value both identify Tea

  Rule: No selection changes and Broccoli also stays unavailable

    Scenario: Choose unavailable Bananas
      Given Disabled items is open
      When I choose unavailable Bananas
      Then no selection changes and Broccoli also stays unavailable

  Rule: Heart precedes Healthcare in the trigger and the selected row

    Scenario: Choose Healthcare
      Given Icons is open
      When I choose Healthcare
      Then Heart precedes Healthcare in the trigger and the selected row

  Rule: Only Remix carries CircleCheck

    Scenario: Reopen Check icon
      Given I select Remix in Check icon
      When I reopen Check icon
      Then only Remix carries CircleCheck

  Rule: The list closes with Harvard University still selected and no clear button

    Scenario: Select Harvard University again
      Given Footer shows Harvard University with a down arrow and no clear button
      And the university list is open with only Harvard University checked
      When I select Harvard University again
      Then the list closes with Harvard University still selected and no clear button

  Rule: Harvard University, MIT, Stanford and Cambridge precede New university

    Scenario: Read the university choices after confirmation
      Given Footer is closed after I confirm Harvard University again
      When I reopen Footer
      Then Harvard University, MIT, Stanford and Cambridge precede New university
      And the footer stays separate from the choices
      And only Harvard University remains checked

  Rule: The list closes and Palette precedes the Remix pill

    Scenario: Choose Remix from the custom trigger
      Given I open Select framework beside Palette and see the five framework choices
      When I choose Remix
      Then the list closes and Palette precedes the Remix pill

  Rule: Angular replaces React, +1 disappears and multi_badges lists only Angular

    Scenario: Remove the first badge
      Given two badges are selected
      When I remove the first badge
      Then Angular replaces React, +1 disappears and multi_badges lists only Angular

  Rule: Only React and Angular remain checked and all eight alternatives stay disabled

    Scenario: Try to add a third
      Given I select React and Angular under Maximum selections
      When I try to add Astro
      Then only React and Angular remain checked and all eight alternatives stay disabled

  Rule: Only React remains checked and all ten choices are available

    Scenario: Remove one choice at the limit
      Given React and Angular fill both places in Maximum selections
      When I remove Angular
      Then only React remains checked and all ten choices are available

  Rule: React and Astro are checked and the other eight options are disabled

    Scenario: Fill the place that Angular occupied
      Given React remains selected after I remove Angular
      When I add Astro
      Then React and Astro are checked and the other eight options are disabled

  Rule: Next.js and SvelteKit remain checked and unavailable

    Scenario: Try to clear Next.js
      Given Pinned items is open
      When I try to clear Next.js
      Then Next.js and SvelteKit remain checked and unavailable

  Rule: Next.js appears first with a Featured badge and no check

    Scenario: Inspect the featured option
      Given Rich items is open without a selection or a search query
      When I inspect the featured option
      Then Next.js appears first with a Featured badge and no check
      And the other four options have no Featured badge

  Rule: A muted check appears between Next.js and Featured

    Scenario: Inspect the selected featured option
      Given I selected Next.js in Rich items
      When I reopen Rich items
      Then a muted check appears between Next.js and Featured

  Rule: The visible badges retain their order and the additional count equals the number hidden

    Scenario: Read Overflow
      Given the selections exceed the visible badge limit
      When I read Overflow
      Then the visible badges retain their order and the additional count equals the number hidden

  Rule: The summary reports the final selection

    Scenario Outline: Remove <choice> from Count at <start>
      Given Count shows <start> choices in this order: <before>
      When I remove <choice>
      Then the summary reports <end>
      And multi_count lists only <after> in order

      Examples:
        | start | before                                     | choice  | end | after                               |
        | 6     | React, Nextjs, Angular, VueJS, Django, Astro | Astro   | 5   | React, Nextjs, Angular, VueJS, Django |
        | 5     | React, Nextjs, Angular, VueJS, Django        | Django  | 4   | React, Nextjs, Angular, VueJS         |
        | 4     | React, Nextjs, Angular, VueJS                | VueJS   | 3   | React, Nextjs, Angular                |
        | 3     | React, Nextjs, Angular                       | Angular | 2   | React, Nextjs                         |

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | An autocomplete input paired with a searchable dropdown list. |
        | Default | Search and choose one option. |
        | Multiple | Select more than one option. |
        | Groups | Organize results into groups. |
        | Disabled items | Keep unavailable options visible. |
        | Icons | Show icons in options and the trigger. |
        | Check icon | Replace the default selection mark. |
        | Footer | Add an action below the option list. |
        | Custom trigger | Render custom trigger content. |
        | Badges | Show removable selected badges. |
        | Maximum selections | Limit how many items can be selected. |
        | Pinned items | Keep required items selected. |
        | Rich items | Render supporting content in option rows. |
        | Overflow | Collapse selections after a visible limit. |
        | Count | Summarize selections as a count. |
        | Values | Read selected values from each delegate. |

  Rule: Apples is selected and only Broccoli and Coffee are unavailable

    Scenario: Read the initial group selection
      Given Groups has just opened
      When I read the initial group selection
      Then Apples is selected and only Broccoli and Coffee are unavailable

  Rule: Apples remains the only group selection

    Scenario: Try to choose Coffee
      Given Groups shows Apples
      When I try to choose Coffee
      Then Apples remains the only group selection

  Rule: The list closes and the basic report reads Astro

    Scenario: Choose Astro with the keyboard
      Given Default shows no selection
      When I choose Astro with the keyboard
      Then the list closes and the basic report reads Astro

  Rule: New university stays available below the empty results

    Scenario: Search for Northbridge College
      Given the university field shows Harvard University
      When I search for Northbridge College
      Then New university stays available below the empty results
      And Inbox appears between the query and the action with Plus
      And the trigger keeps Harvard University without a clear button

  Rule: Northbridge College joins the four universities and can be selected

    Scenario: Activate New university
      Given Northbridge College is the new university query
      When I activate New university
      Then Northbridge College joins the four universities and can be selected

  Rule: Badges shows removable React and a plain +1 while Values lists React and Angular

    Scenario: Compare the badge summaries
      Given the example is unchanged
      When I compare the badge summaries
      Then Badges shows removable React and a plain +1 while Values lists React and Angular
      And Overflow shows React, Angular and +3 more without a remove control on the count
      And Overflow also contains Astro, SolidJS and Qwik
      And Values shows basic, grouped, multi_badges and multi_count in that order
      And Count reports six choices for React, Nextjs, Angular, VueJS, Django and Astro

  Rule: Astro stays in the closed trigger and basic report

    Scenario: Dismiss Default with Escape
      Given I select Astro and narrow Default to Remix
      When I dismiss Default with Escape
      Then Astro stays in the closed trigger and basic report

  Rule: Apples, Bananas, Cherries, Carrots and Broccoli appear in order with only Bananas and Broccoli unavailable

    Scenario: Open Disabled items
      Given the standalone Disabled items control is closed
      When I open Disabled items
      Then Apples, Bananas, Cherries, Carrots and Broccoli appear in order with only Bananas and Broccoli unavailable
```

<!-- gallery-cases-end -->

```gherkin
Feature: Combobox gallery example

  Rule: React and Angular remain selected

    Scenario: Attempt a third selection
      Given Maximum selections shows React and Angular
      When I try to add Astro
      Then React and Angular remain selected
```

<a id="scenario-reference-1"></a>

### Kit reference – Food results stay grouped during selection

```gherkin
Rule: Food results stay grouped during selection
Scenario: Choose from grouped food results
  Given I open the grouped food list with Broccoli disabled
  When I try to select Broccoli
  Then Broccoli remains unselected
  And the current selection stays unchanged
```

<a id="scenario-reference-2"></a>

### Kit reference – A typed university can become a new choice

```gherkin
Rule: A typed university can become a new choice
Scenario: Add the current search as a university
  Given the university list contains Harvard University, MIT, Stanford and Cambridge
  And I search for "North Campus"
  When I press New university
  Then North Campus appears in the filtered list
  And the field retains the search text
```

<a id="scenario-reference-3"></a>

### Kit reference – The closed industry field preserves the selected icon

```gherkin
Rule: The closed industry field preserves the selected icon
Scenario: Carry a matching industry icon into the closed field
  Given I search for Education in Icons
  When I choose Education as the only value
  Then the trigger shows a small muted open book before Education
  And eight pixels separate the symbol from its text
  And the trigger no longer shows Select industry category
```

<a id="scenario-reference-4"></a>

### Kit reference – Custom combobox lists keep disabled and new results distinct

```gherkin
Rule: Custom combobox lists keep disabled and new results distinct
Scenario: Highlight a disabled vegetable
  Given Groups shows Apples and the query Vegetables highlights Carrots
  When I press Down once
  Then the pale highlight moves to Broccoli
  And Broccoli keeps its muted text
  And Apples stays in the trigger

Scenario: Reject the highlighted vegetable
  Given Broccoli has the keyboard highlight under Vegetables
  When I press Return
  Then the popup stays open with the query Vegetables
  And Apples stays selected

Scenario: Confirm the next available vegetable
  Given I move down from Broccoli to Spinach
  When I press Return
  Then the popup closes with a focus ring around Spinach
  And Values shows grouped: ["Spinach"]

Scenario: Add a new result without choosing it
  Given Footer starts at Harvard University
  And North Campus in Search shows a centered gray inbox above the plus action
  When I click New university
  Then the inbox gives way to one unchecked North Campus row
  And the trigger reads Select university
  And the search retains North Campus
  And the plus action remains below the result

Scenario: Use the palette trigger
  Given the Custom trigger query nuxt leaves only Nuxt.js
  When I press Return
  Then the palette remains before a dark rounded pill with white Nuxt.js text
  And a down chevron stays at the right

Scenario Outline: Keep the original choices in the three custom lists
  Given I open <example> with an empty query
  When I enter <query>
  Then the search field shows <query> and a clear cross
  And all <count> rows stay visible from <first> through <last> in their original order

  Examples:
    | example            | query | count | first   | last  |
    | Maximum selections | Qwik  | 10    | React   | Qwik  |
    | Pinned items       | Remix | 5     | Next.js | Astro |
    | Rich items         | astro | 5     | Next.js | Astro |
```

<a id="scenario-reference-5"></a>

### Kit reference – Combobox variants preserve their selection limits and indicators

```gherkin
Rule: Combobox variants preserve their selection limits and indicators
Scenario: Reach the two-choice limit
  Given React is checked in Maximum selections
  When I choose Nextjs
  Then the trigger reads React, Nextjs
  And both rows stay checked in the open list
  And the other eight choices become muted

Scenario: Replace one of the two choices
  Given I remove React from React, Nextjs
  When I choose Angular
  Then Nextjs and Angular have checks
  And the trigger reads Nextjs, Angular
  And React becomes muted

Scenario: Separate fixed checks from the chosen name
  Given Next.js and SvelteKit start checked and muted in Pinned items
  And the trigger still reads Select framework...
  When I choose Nuxt.js
  Then the popup closes with only Nuxt.js in the trigger

Scenario: Reopen the pinned selection
  Given Pinned items shows Nuxt.js
  When I open the list
  Then the first three choices have checkmarks
  And only the first two are muted
  And Remix and Astro remain unchecked

Scenario: Show the featured row inside the popup
  Given I select Next.js in Rich items
  When I reopen the list
  Then the first row shows Next.js, a muted check and Featured from left to right
  And the trigger shows only Next.js and the chevron

Scenario: Remove a badge without opening the menu
  Given Badges shows React with a cross followed by +1
  When I click the cross
  Then the trigger shows one removable Angular badge
  And the +1 disappears
  And Values shows multi_badges: ["Angular"]

Scenario: Promote the next hidden selection
  Given Overflow has React, Angular, Astro, SolidJS and Qwik checked
  And the trigger shows React, Angular and +3 more
  When I uncheck React
  Then the trigger shows Angular, Astro and +2 more
  And the Count selection stays unchanged

Scenario: Update the count independently
  Given Count shows 6 frameworks selected
  When I uncheck Angular in Count
  Then the white number in the red circle becomes 5
  And the text remains frameworks selected
  And Values shows multi_count: ["React", "Nextjs", "VueJS", "Django", "Astro"]
```

## Verbs (actions)

I try to add Astro.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I try to add Astro, React and Angular remain selected.

## Invariants

The limited example holds at most two selected frameworks.

## Kit sections and images

[Measured section layout](../checks/04-acceptance/visuals.md) · [Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Icons and Check icon | Lead industry rows with Cpu for technology, Heart for healthcare, Globe for finance, BookOpen for education and Star for entertainment. Use CircleCheck for the custom selection mark. |
| Footer and Custom trigger | Plus precedes New university. Small primary-colored Palette marks the custom trigger. The default trigger uses a trailing down caret. |
| Badges and results | Small Close removes an individual badge. A small muted Check marks selection. Inbox identifies the empty result state. |

### Light · Default, Multiple, Groups, Disabled items, Icons, Check icon, Footer, Custom trigger

[![Light · Default, Multiple, Groups, Disabled items, Icons, Check icon, Footer, Custom trigger](../../../design/explorer-review/reference/light/18-combobox.jpg)](../../../design/explorer-review/reference/light/18-combobox.jpg)

### Light · Badges, Maximum selections, Pinned items, Rich items, Overflow, Count, Values

[![Light · Badges, Maximum selections, Pinned items, Rich items, Overflow, Count, Values](../../../design/explorer-review/reference/light/18-combobox-page2.jpg)](../../../design/explorer-review/reference/light/18-combobox-page2.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and in-process Server modes for all 34 examples.
The [case mapping](../checks/04-acceptance/check.md#case-mapping) separates the page description from section checks. Run all 30 tests per mode.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** Search for sVeLtE and confirm SvelteKit with Enter. [combobox_story.rs:529](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L529-L537)
- **Multiple.** Choose Next.js and Remix and confirm both remain selected. [combobox_story.rs:540](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L540-L548)
- **Groups.** Choose Tea under Beverages and verify that Tea replaces Apples. [combobox_story.rs:551](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L551-L559)
- **Disabled items.** Try Bananas and Broccoli. Both remain disabled. The trigger keeps Select item.... [combobox_story.rs:562](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L562-L570)
- **Icons.** Confirm industry icons stay beside their corresponding option labels. [combobox_story.rs:573](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L573-L624)
- **Check icon.** Confirm the check appears on the selected framework. [combobox_story.rs:627](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L627-L636)
- **Footer.** Reselect Harvard University and verify it stays checked. [Check the unused prompt and empty search separately](../checks/04-acceptance/visuals.md#footer-review). [combobox_story.rs:639](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L639-L675)
- **Custom trigger.** Confirm the trigger shows the selected framework after the list closes. [combobox_story.rs:678](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L678-L736)
- **Badges.** Remove one framework badge and confirm the other badges remain. [combobox_story.rs:739](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L739-L820)
- **Maximum selections.** With two frameworks selected, attempt a third. Confirm only the first two remain. [combobox_story.rs:823](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L823-L831)
- **Pinned items.** Confirm the pinned choices appear before ordinary results. [combobox_story.rs:834](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L834-L842)
- **Rich items.** Confirm each rich result uses its configured content and can still be selected. [combobox_story.rs:845](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L845-L853)
- **Overflow.** Confirm additional selected items can be reached when the trigger cannot show every selection. [combobox_story.rs:856](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L856-L904)
- **Count.** Confirm the displayed count agrees with the number of selected items. [combobox_story.rs:907](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L907-L955)
- **Values.** Confirm the value record identifies the selected choices. [combobox_story.rs:958](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L958-L990)

## Gallery verification

Open a fresh Combobox panel for each case in Local and in-process Server modes.
Check the full row order, disabled and checked states, trigger content and report after each action.
Compare both scroll positions. Keep the four reports independent.

[Cases](#scenarios) · [Kit images and dimensions](../checks/04-acceptance/visuals.md)
