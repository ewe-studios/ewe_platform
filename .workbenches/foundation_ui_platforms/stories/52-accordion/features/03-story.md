# Accordion — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [AccordionStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L68). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L141).

## Verbs (actions)

- Open and close headers by pointer, Enter or Space. Move focus with Tab.
- Set Size and Options. Try both controls inside the content answer.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- Each group owns its answers. Multiple permits several open answers in each group.
- Disabled blocks both groups. Size, Icons and Bordered change Default only.

## Invariants

- Opening an item in single mode leaves at most one item open.

<!-- kit-reference-start -->
## Kit reference for Accordion

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/accordion_story.rs`.

Page title — **Accordion**

Page description — “The accordion uses collapse internally to make it collapsible.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Expand one item at a time by default. |
| Custom style | — |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Info](../../../design/kit-icons/info.svg) · [Inbox](../../../design/kit-icons/inbox.svg) · [Moon](../../../design/kit-icons/moon.svg) · [Settings](../../../design/kit-icons/settings.svg) · [Eye](../../../design/kit-icons/eye.svg) · [ChevronDown](../../../design/kit-icons/chevron-down.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/info.svg" width="24" height="24" alt="Info"> | Info | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/inbox.svg" width="24" height="24" alt="Inbox"> | Inbox | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/moon.svg" width="24" height="24" alt="Moon"> | Moon | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/settings.svg" width="24" height="24" alt="Settings"> | Settings | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/eye.svg" width="24" height="24" alt="Eye"> | Eye | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-down.svg" width="24" height="24" alt="ChevronDown"> | ChevronDown | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/02-accordion.jpg](../../../design/explorer-review/reference/light/02-accordion.jpg) | 1141 × 1399 | 251, 520, 601, 873 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 02-accordion](../../../design/explorer-review/reference/light/02-accordion.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Accordion | 271 | 62 | 110 | 17 |
| The accordion uses collapse internally to make it collapsible. | 272 | 100 | 435 | 15 |
| Default | 272 | 204 | 51 | 12 |
| Expand one item at a time by default. | 272 | 227 | 205 | 11 |
| Is it accessible? | 471 | 282 | 100 | 11 |
| Yes. Each item is a button with an aria-expanded state, so screen | 470 | 313 | 419 | 14 |
| readers announce whether the section is open, and the whole group | 471 | 336 | 437 | 14 |
| can be reached with the keyboard. | 471 | 359 | 221 | 14 |
| Is it animated? | 471 | 439 | 92 | 11 |
| Disabled item | 471 | 479 | 86 | 11 |
| Custom style | 272 | 573 | 93 | 15 |
| Manage your account preferences, security settings, and | 517 | 670 | 366 | 29 |
| personal information. You can also configure two-factor | 517 | 701 | 357 | 14 |
| authentication here. | 517 | 724 | 127 | 11 |
| Privacy &amp; Security | 517 | 772 | 122 | 14 |
| Help &amp; Support | 517 | 813 | 102 | 29 |

</details>

### Independent expansion and motion

![Default and Custom style in Kit](../../../design/explorer-review/reference/light/02-accordion.jpg)

The upper frame spans rows 251–520. The lower frame spans rows 601–873.
Both groups center a 480-pixel column. Each starts with its first answer open.
Medium is the initial size. Multiple, Icons, Disabled and Bordered start off.
Options lists those four switches in that order. Size lists XSmall, Small, Medium and Large.
The default questions use optional Info, Inbox and Moon icons in order.
The disabled row has no working disclosure. The custom rows keep their own icons.
Each custom icon sits in a 32-pixel rounded square. The custom answer starts 52 pixels from its row edge.
The answer has no top padding and has 12 pixels below it.
The chevron points up when open and down when closed. The half turn indicates state.
The content height follows the theme control spring. A reversal continues from the current height.
Reduced motion shows the final height immediately. A closed answer takes no space after settling.
The separate Switch and “Or a Checkbox” controls belong to the second answer.
Their state changes do not select a different heading.

[See the scenarios for Opening a question preserves the other accordion group](#scenario-reference-1).

### Open Accordion from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/02-accordion.jpg)

The desktop sidebar places **Accordion** at position 2, counting Introduction as the first page.
Searching for `accordion` leaves only **Accordion**. Keep the heading and status name equal to the selected row.

### Interrupt the opening movement

Reverse a disclosure while its answer expands. The visible height changes direction without first reaching the full height.
The next heading follows the bottom edge of the moving answer. The chevron turns through half a rotation.
The default spring response is 180 milliseconds. The final fraction of the movement can continue past that time.

Kit sources under `crates` — `component/src/accordion.rs`, `component/src/theme/motion.rs`, `base/src/motion.rs`.

### Live Kit observation on Mac

The toolbar exposes Size: Medium and Options. Four headings precede the three custom headings. The disabled heading has no active button.

### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Default, disabled item content | This item cannot be expanded. |

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Accordion in the component gallery

  Rule: Default shows Is it accessible?, Can it hold any content?, Is it animated? and Disabled item in order

    Scenario: Open Accordion
      Given I have the component gallery open
      When I open Accordion
      Then Default shows Is it accessible?, Can it hold any content?, Is it animated? and Disabled item in order
      And only the accessibility answer starts expanded
      And Custom style shows Account Settings with New, Privacy & Security and Help & Support
      And the account description starts open independently
      And both groups measure 480 pixels across and share a center line
      And neither group shows a Reset button or a Notices row

  Rule: The first answer closes and Switch and Or a Checkbox appear

    Scenario: Expand Can it hold any content?
      Given Multiple is off
      When I expand Can it hold any content?
      Then the first answer closes and Switch and Or a Checkbox appear
      And the account answer stays open

  Rule: The switch stays off and the answer stays open with its checkbox clear

    Scenario: Activate Switch
      Given the second answer is open
      When I activate Switch
      Then the switch stays off and the answer stays open with its checkbox clear

  Rule: The checkbox stays clear and the switch stays off

    Scenario: Select Or a Checkbox
      Given the second answer is open
      When I select Or a Checkbox
      Then the checkbox stays clear and the switch stays off

  Rule: The accessibility and animation answers are visible together

    Scenario: Expand Is it animated?
      Given Multiple is enabled and the first answer is open
      When I expand Is it animated?
      Then the accessibility and animation answers are visible together

  Rule: Accessibility and Account Settings stay open

    Scenario: Close Is it animated? in multiple mode
      Given Multiple is enabled with accessibility, animation and Account Settings open
      When I close Is it animated?
      Then accessibility and Account Settings stay open

  Rule: No answer opens for that item and the animation answer stays open

    Scenario: Activate Disabled item
      Given the animation answer is open
      When I activate Disabled item
      Then no answer opens for that item and the animation answer stays open

  Rule: The privacy text replaces the account description without changing Default

    Scenario: Expand Privacy & Security
      Given the account description is open
      When I expand Privacy & Security
      Then the privacy text replaces the account description without changing Default

  Rule: The headers become unavailable and the current answers stay visible

    Scenario: Enable Disabled in Options
      Given the accordion has open answers
      When I enable Disabled in Options
      Then the headers become unavailable and the current answers stay visible
      And all trailing chevrons disappear

  Rule: Activate Can it hold any content? while disabled. Neither group changes its open answers

    Scenario: Activate Can it hold any content? while disabled
      Given Disabled is enabled with accessibility and Account Settings open
      When I activate Can it hold any content?
      Then neither group changes its open answers

  Rule: Default shows Info for accessibility, Inbox for content and Moon for animation

    Scenario: Toggle Icons
      Given Icons is clear and Default has no leading icons
      When I toggle Icons
      Then Default shows Info for accessibility, Inbox for content and Moon for animation
      And Disabled item has no leading symbol or trailing chevron and Custom style keeps its three icons

  Rule: Only Default gains a border and both groups retain their open answers

    Scenario: Toggle Bordered
      Given Default is visible
      When I toggle Bordered
      Then only Default gains a border and both groups retain their open answers

  Rule: Multiple, Icons, Disabled and Bordered appear in order with all four clear

    Scenario: Read Options
      Given the gallery has just opened
      When I read Options
      Then Multiple, Icons, Disabled and Bordered appear in order with all four clear

  Rule: The answer folds away and its chevron returns to the closed position

    Scenario: Activate Is it accessible? again
      Given the accessibility answer is open
      When I activate Is it accessible? again
      Then the answer folds away and its chevron returns to the closed position
      And Account Settings stays expanded

  Rule: The first answer closes and the header reports collapsed

    Scenario: Press Enter on Is it accessible?
      Given the accessibility header has keyboard focus
      When I press Enter on Is it accessible?
      Then the first answer closes and the header reports collapsed

  Rule: The answer opens and the header reports expanded

    Scenario: Press Space on Is it accessible?
      Given the first header is closed and focused
      When I press Space on Is it accessible?
      Then the answer opens and the header reports expanded

  Rule: Focus skips Disabled item and reaches Account Settings

    Scenario: Press Tab after the animation header
      Given Is it animated? has focus and all Default answers are closed
      When I press Tab after the animation header
      Then focus skips Disabled item and reaches Account Settings

  Rule: A gear precedes Account Settings and its green outlined New tag

    Scenario: Read the custom header icons
      Given Custom style is visible
      When I read the custom header icons
      Then a gear precedes Account Settings and its green outlined New tag
      And an eye precedes Privacy & Security and a circled information mark precedes Help & Support
      And each icon sits in the center of a 32 pixel square eight pixels before its title

  Rule: Only “Browse the documentation, or get in touch with the support team.” appears in Custom style

    Scenario: Open Help & Support
      Given Account Settings is open in single mode
      When I open Help & Support
      Then only “Browse the documentation, or get in touch with the support team.” appears in Custom style

  Rule: The account description remains above “Control who can see your profile and how your data is used.”

    Scenario: Open Privacy & Security in multiple mode
      Given Multiple is enabled and Account Settings is open
      When I open Privacy & Security in multiple mode
      Then the account description remains above “Control who can see your profile and how your data is used.”

  Rule: Try to open Help & Support. Neither group changes its open answers

    Scenario: Try to open Help & Support
      Given Disabled is enabled
      When I try to open Help & Support
      Then neither group changes its open answers

  Rule: Set the sample size to the selected size. The toolbar shows the selected size and only that size is checked

    Scenario Outline: Set the sample size to <size>
      Given Size offers XSmall, Small, Medium and Large in order with Medium initially checked
      When I choose <size>
      Then the toolbar reads Size: <size> and only that size is checked
      And only Default changes size and both groups keep their open answers

      Examples:
        | size |
        | XSmall |
        | Small |
        | Medium |
        | Large |

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | The accordion uses collapse internally to make it collapsible. |
        | Default | Expand one item at a time by default. |

  Rule: Those three icons disappear and the three Custom style icons remain

    Scenario: Disable Icons
      Given Default shows Info, Inbox and Moon
      When I disable Icons
      Then those three icons disappear and the three Custom style icons remain

  Rule: Read Is it accessible?. The full answer reads

    Scenario: Read Is it accessible?
      Given the accessibility answer is visible
      When I read Is it accessible?
      Then the full answer reads
        | Yes. Each item is a button with an aria-expanded state, so screen readers announce whether the section is open, and the whole group can be reached with the keyboard. |

  Rule: The full answer above the two controls reads

    Scenario: Read Can it hold any content?
      Given the content answer is visible
      When I read Can it hold any content?
      Then the full answer above the two controls reads
        | An item takes any element as its content, not just text. The height animation measures whatever you put in it. |

  Rule: Read Is it animated?. The full answer reads

    Scenario: Read Is it animated?
      Given the animation answer is visible
      When I read Is it animated?
      Then the full answer reads
        | Yes. Expanding and collapsing animates the height of the content, and the chevron rotates to follow. Items below move along with it. |

  Rule: The complete text reads

    Scenario: Read the account instructions
      Given the first custom answer is open
      When I read the account instructions
      Then the complete text reads
        | Manage your account preferences, security settings, and personal information. You can also configure two-factor authentication here. |
```

<!-- gallery-cases-end -->

```gherkin
Rule: Only the animation answer remains visible in Default

  Scenario: Only the animation answer remains visible in Default
    Given The Default section is in single mode with “Is it accessible?” open
    When I open “Is it animated?”
    Then Only the animation answer remains visible in Default
```

```gherkin
Rule: Its panel stays hidden and the expanded items stay open

  Scenario: Its panel stays hidden and the expanded items stay open
    Given The Disabled item header is visible and closed
    When I activate Disabled item
    Then Its panel stays hidden and the expanded items stay open
```

<a id="scenario-reference-1"></a>

### Kit reference – Opening a question preserves the other accordion group

```gherkin
Rule: Opening a question preserves the other accordion group
Scenario: Keep the other group open while changing questions
  Given Is it accessible? and Account Settings are open
  And Multiple is off
  When I activate Can it hold any content?
  Then the first answer closes
  And the second answer reveals the Switch and Or a Checkbox controls
  And Account Settings stays open with its New label
```

## Gallery acceptance checks

- **Default**. Open headers respond in single and multiple mode. Check the configured size, borders and disabled item. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L192-L257)
- **Custom style**. Rounded framing and outline appearance keep the header icons and open answer readable. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L260-L315)

## Kit sections and images

[Measured layout, exact text and rejection checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default | A muted ChevronDown at the trailing edge turns up for an open answer. Disabled item omits the chevron. Icons enables leading Info, Inbox and Moon on the first three questions. |
| Custom style | Small muted Settings, Eye and Info precede Account Settings, Privacy & Security and Help & Support. New follows Account Settings. |

### Light · Default, Custom style

[![Light · Default, Custom style](../../../design/explorer-review/reference/light/02-accordion.jpg)](../../../design/explorer-review/reference/light/02-accordion.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
