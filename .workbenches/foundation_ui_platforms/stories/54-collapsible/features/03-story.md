# Collapsible — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [CollapsibleStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L82). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L585).

## Verbs (actions)

- Open and close summaries. Change notification checkboxes.
- Activate Billing, Add key and More independently. Open and close both folders.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- On first use, only Push has a check mark. Closing Settings preserves all three values.
- Each trigger changes its own details. Billing, Add key and More leave the examples unchanged.
- The seven sections retain their order and exact content in both delivery modes.

## Invariants

- A child group keeps its own expanded state.

<!-- kit-reference-start -->
## Kit reference for Collapsible

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/collapsible_story.rs`.

Page title — **Collapsible**

Page description — “An interactive element that expands/collapses.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Basic | A trigger beside the title, with a summary that stays visible. |
| Row trigger | The whole row is the trigger, as used by FAQ entries. |
| Bottom trigger | The trigger sits on the bottom edge of the card it opens. |
| Settings | Holds optional controls, keeping the default view short. |
| Row actions | Actions live beside the trigger, in the header and in every row. |
| Nested | Panels nest to any depth, here as a file tree. |
| Profile | Shows who someone is, and their details only on request. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Inbox](../../../design/kit-icons/inbox.svg) · [Calendar](../../../design/kit-icons/calendar.svg) · [Globe](../../../design/kit-icons/globe.svg) · [ChevronDown](../../../design/kit-icons/chevron-down.svg) · [ChevronRight](../../../design/kit-icons/chevron-right.svg) · [File](../../../design/kit-icons/file.svg) · [FolderOpen](../../../design/kit-icons/folder-open.svg) · [Folder](../../../design/kit-icons/folder.svg) · [ChevronsUpDown](../../../design/kit-icons/chevrons-up-down.svg) · [ChevronUp](../../../design/kit-icons/chevron-up.svg) · [Plus](../../../design/kit-icons/plus.svg) · [Asterisk](../../../design/kit-icons/asterisk.svg) · [Ellipsis](../../../design/kit-icons/ellipsis.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/inbox.svg" width="24" height="24" alt="Inbox"> | Inbox | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/calendar.svg" width="24" height="24" alt="Calendar"> | Calendar | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/globe.svg" width="24" height="24" alt="Globe"> | Globe | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-down.svg" width="24" height="24" alt="ChevronDown"> | ChevronDown | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-right.svg" width="24" height="24" alt="ChevronRight"> | ChevronRight | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/file.svg" width="24" height="24" alt="File"> | File | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/folder-open.svg" width="24" height="24" alt="FolderOpen"> | FolderOpen | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/folder.svg" width="24" height="24" alt="Folder"> | Folder | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevrons-up-down.svg" width="24" height="24" alt="ChevronsUpDown"> | ChevronsUpDown | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-up.svg" width="24" height="24" alt="ChevronUp"> | ChevronUp | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/plus.svg" width="24" height="24" alt="Plus"> | Plus | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/asterisk.svg" width="24" height="24" alt="Asterisk"> | Asterisk | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/ellipsis.svg" width="24" height="24" alt="Ellipsis"> | Ellipsis | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/16-collapsible.jpg](../../../design/explorer-review/reference/light/16-collapsible.jpg) | 1141 × 1399 | 203, 308, 408, 498, 598, 754, 854, 1030, 1130, 1317 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 16-collapsible](../../../design/explorer-review/reference/light/16-collapsible.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Collapsible | 272 | 61 | 119 | 22 |
| An interactive element that expands/collapses. | 272 | 100 | 335 | 15 |
| Basic | 272 | 156 | 38 | 12 |
| Order #4189 | 523 | 226 | 84 | 11 |
| Status | 532 | 267 | 40 | 10 |
| The whole row is the trigger, as used by FAQ entries. | 272 | 384 | 292 | 11 |
| How do I reset my password? | 536 | 448 | 187 | 14 |
| Bottom trigger | 272 | 551 | 104 | 15 |
| The trigger sits on the bottom edge of the card it opens. | 272 | 574 | 313 | 11 |
| 3 days remaining in cycle | 519 | 620 | 161 | 13 |
| Billing | 839 | 620 | 33 | 11 |
| Settings | 272 | 807 | 58 | 15 |
| Holds optional controls, keeping the default view short. | 272 | 830 | 307 | 11 |
| Row actions | 272 | 1083 | 86 | 12 |
| PRDK230454*242SDIFPPL | 660 | 1206 | 152 | 9 |
| DUILO30454*242SDIFUIP | 660 | 1237 | 147 | 9 |

</details>

### Preserve the order summary during disclosure

Keep the shipping address and item count in the order example. Keep the notification toggles in Settings.

[See the scenarios for Opening the details preserves the order summary](#scenario-reference-1).

### Open Collapsible from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/16-collapsible.jpg)

The desktop sidebar places **Collapsible** at position 16, counting Introduction as the first page.
Searching for `collapsible` leaves only **Collapsible**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

The initial open settings show Push notifications on. Email notifications and SMS notifications start off. The progress indicator reports 90 percent.

### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Basic, pointer hint | Toggle details |
| Basic, status | Shipped |
| Bottom trigger, cost | $18.08 / $20 |
| Bottom trigger, amount | $200 |


### Identify the account portrait

Kit `collapsible_story.rs` pairs the extra-small Jason Lee avatar with @huacnlee.
The adjacent handle uses medium weight and small text. The name identifies the avatar and does not replace the handle.


### Read the usage breakdown and environment rows

The expanded usage list in Kit `collapsible_story.rs` spaces the four rows eight pixels apart.
Read Requests $210.84, Active CPU $21.95, Events $21.20 and Storage $20.45 in order.
CPU means central processing unit. Keep the separate $18.08 / $20 and $200 figures above this list.

API Keys starts open. API means application programming interface. The Plus button has the tooltip Add key.
Read Production, Development and Staging in order. Each name occupies 80 pixels beside a 20-pixel marker.
The marker contains Asterisk. The sample value follows the name and Ellipsis sits at the row end.
Closing this section hides the three rows together.

### Nested and Profile at 1600 × 1200

Both outlines span x 747–1106. Inside Nested, components starts open with a downward chevron and an open folder.
The closed ui folder and login_form.rs share one indentation level. Align main.rs with the outer folder.
Profile starts open. Its small avatar and @huacnlee stay on the left. The downward chevron sits at the right edge.
Place the three muted symbols before their labels. Each darker value follows its own label with an eight-pixel gap.
Keep the values beside their labels even when the labels differ in width.

### Kit window at 1600 × 1200

![Nested shows the open components folder. Profile shows three details.](../../../design/explorer-review/reference/states/kit-collapsible.png)

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Collapsible in the component gallery

  Rule: Basic shows Order #4189 with Status, Shipped and a Toggle details tooltip

    Scenario: Open Collapsible
      Given I have the component gallery open
      When I open Collapsible
      Then Basic shows Order #4189 with Status, Shipped and a Toggle details tooltip
      And Row trigger, Bottom trigger, Settings, Row actions, Nested and Profile follow in order

  Rule: "An interactive element that expands/collapses." stays above Basic

    Scenario: Read the page description in both themes
      Given Collapsible shows "An interactive element that expands/collapses." above Basic in English
      When I change the theme
      Then "An interactive element that expands/collapses." stays above Basic

  Rule: Their dimensions and offsets match the light image

    Scenario: Compare the initial frame geometry
      Given I open Collapsible at the Kit reference width
      When I measure the first five frames relative to Basic
      Then their dimensions and offsets match the light image
      And the status row, usage card, progress track, round trigger, settings and key groups match the recorded bounds

  Rule: Shipping address shows 100 Market St, San Francisco and Items shows 2x Studio Headphones

    Scenario: Choose Toggle details
      Given the order is closed
      When I choose Toggle details
      Then Shipping address shows 100 Market St, San Francisco and Items shows 2x Studio Headphones
      And the order number and Shipped status remain visible

  Rule: Only the details disappear and the status stays visible

    Scenario: Collapse its details
      Given the order is open
      When I collapse its details
      Then only the details disappear and the status stays visible

  Rule: The reset instructions expand beneath How do I reset my password?

    Scenario: Click the question row away from its arrow
      Given the password question is closed
      When I click the question row away from its arrow
      Then the reset instructions expand beneath How do I reset my password?
      And the right chevron points down until I click it to close the answer

  Rule: Requests shows $210.84, Active CPU $21.95, Events $21.20 and Storage $20.45

    Scenario: Choose the bottom trigger
      Given Billing is closed
      When I choose the bottom trigger
      Then Requests shows $210.84, Active CPU $21.95, Events $21.20 and Storage $20.45
      And the cycle summary still shows 3 days remaining in cycle
      And the bottom chevron points up until I close the details

  Rule: Push notifications, Email notifications and SMS notifications appear in order

    Scenario: Expand Notification settings
      Given I closed the initially open Notification settings
      When I expand Notification settings
      Then Push notifications, Email notifications and SMS notifications appear in order

  Rule: Only Email becomes checked and the settings panel stays open

    Scenario: Toggle Email notifications
      Given the notification controls are visible
      When I toggle Email notifications
      Then only Email becomes checked and the settings panel stays open

  Rule: Production, Development and Staging each have their own masked key and More action

    Scenario: Expand API Keys
      Given I closed API Keys and Add key did not reopen it
      When I expand API Keys
      Then Production, Development and Staging each have their own masked key and More action
      And Add key stays in the header

  Rule: All three masks stay unchanged and no menu opens

    Scenario: Choose More for Development
      Given the key rows are visible
      When I choose More for Development
      Then all three masks stay unchanged and no menu opens
      And More for Production and Staging has the same result

  Rule: Button.rs, card.rs and dialog.rs disappear while login_form.rs and main.rs remain reachable

    Scenario: Collapse ui
      Given components and ui are open
      When I collapse ui
      Then button.rs, card.rs and dialog.rs disappear while login_form.rs and main.rs remain reachable

  Rule: Last activity shows 2 hours ago, Online since shows Today, 9:00 AM and Location shows Hong Kong

    Scenario: Expand Profile
      Given I closed Profile and JL and @huacnlee remain visible
      When I expand Profile
      Then Last activity shows 2 hours ago, Online since shows Today, 9:00 AM and Location shows Hong Kong

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Basic | A trigger beside the title, with a summary that stays visible. |
        | Row trigger | The whole row is the trigger, as used by FAQ entries. |
        | Bottom trigger | The trigger sits on the bottom edge of the card it opens. |
        | Settings | Holds optional controls, keeping the default view short. |
        | Row actions | Actions live beside the trigger, in the header and in every row. |
        | Nested | Panels nest to any depth, here as a file tree. |
        | Profile | Shows who someone is, and their details only on request. |

  Rule: Order, the password question, usage and ui are closed

    Scenario: Check all disclosure states
      Given the page has just opened
      When I check all disclosure states
      Then Order, the password question, usage and ui are closed
      And Notification settings, API Keys, components and Profile are open
      And Push notifications is on while Email notifications and SMS notifications are off

  Rule: All three checkboxes are clear

    Scenario: Turn off Push notifications
      Given Push is on and Email and SMS are off
      When I turn off Push notifications
      Then all three checkboxes are clear

  Rule: Push and SMS are on while Email stays off

    Scenario: Turn on SMS notifications
      Given Push is on and Email and SMS are off
      When I turn on SMS notifications
      Then Push and SMS are on while Email stays off

  Rule: Push and Email are on and SMS is off

    Scenario: Reopen Notification settings
      Given I collapsed Notification settings after enabling Email
      When I reopen Notification settings
      Then Push and Email are on and SMS is off

  Rule: Each row ends with its own More action

    Scenario: Read the displayed masks
      Given the three key rows are open
      When I read the displayed masks
      Then each row ends with its own More action
        | Key | Mask |
        | Production | PRDK230454*242SDIFPPL |
        | Development | DUILO30454*242SDIFUIP |
        | Staging | IPPODAS230454*242SDI |

  Rule: Choose Add key. The same three masks remain without a new row or menu

    Scenario: Choose Add key
      Given API Keys is open
      When I choose Add key
      Then the same three masks remain without a new row or menu

  Rule: The summary still shows $18.08 / $20 without expanding the details

    Scenario: Click Billing
      Given the billing summary shows 3 days remaining in cycle
      When I click Billing
      Then the summary still shows $18.08 / $20 without expanding the details

  Rule: Button.rs, card.rs and dialog.rs appear indented under ui above login_form.rs

    Scenario: Expand ui
      Given I closed and reopened components with ui closed
      When I expand ui
      Then button.rs, card.rs and dialog.rs appear indented under ui above login_form.rs

  Rule: Only the row under the pointer has a rounded accent background

    Scenario: Hover each nested row in both themes
      Given components and ui are open in the light and dark examples
      When I sweep the pointer across all seven rows to the Nested heading
      Then only the row under the pointer has a rounded accent background
      And the accent is #F5F5F5 in light mode and #262626 in dark mode
      And each level indents the row, symbol and label by 12 pixels
      And no row stays highlighted at the heading
      And all seven rows retain their order and state

  Rule: The nested folder and its files disappear while main.rs remains visible

    Scenario: Collapse components
      Given components contains an expanded ui folder
      When I collapse components
      Then the nested folder and its files disappear while main.rs remains visible

  Rule: Ui returns expanded with the same three filenames in order

    Scenario: Reopen components
      Given I collapsed components with ui open
      When I reopen components
      Then ui returns expanded with the same three filenames in order

  Rule: The answer reads exactly

    Scenario: Open How do I reset my password?
      Given the password question is closed
      When I open How do I reset my password?
      Then the answer reads exactly
        | Click the Forgot Password link on the sign in page, and we will send you an email with instructions to create a new one. |

  Rule: $18.08 / $20 and $200 stay visible beside the 90% bar

    Scenario: Inspect the billing summary
      Given the usage card is closed
      When I inspect the billing summary
      Then $18.08 / $20 and $200 stay visible beside the 90% bar

  Rule: JL and @huacnlee stay visible while the three detail rows disappear

    Scenario: Collapse Jason Lee’s profile
      Given Profile is expanded
      When I collapse Jason Lee’s profile
      Then JL and @huacnlee stay visible while the three detail rows disappear

  Rule: The avatar and handle stay above these rows with each value after its label

    Scenario: Restore the profile details in order
      Given Profile is closed and ui is open
      When I choose the @huacnlee row
      Then the avatar and handle stay above these rows with each value after its label
        | Symbol   | Label         | Value          |
        | Inbox    | Last activity | 2 hours ago    |
        | Calendar | Online since  | Today, 9:00 AM |
        | Globe    | Location      | Hong Kong      |
      And ui still shows button.rs, card.rs and dialog.rs in order
```

<!-- gallery-cases-end -->

```gherkin
Rule: Push, Email and SMS appear below the trigger with only Push checked

  Scenario: Push, Email and SMS appear below the trigger with only Push checked
    Given I closed the initially open Notification settings
    When I expand Notification settings
    Then Push, Email and SMS appear below the trigger with only Push checked
```

```gherkin
Rule: The child row appears with its own details still hidden

  Scenario: The child row appears with its own details still hidden
    Given I closed components while ui was closed
    When I open the parent without activating the child
    Then The child row appears with its own details still hidden
```

<a id="scenario-reference-1"></a>

### Kit reference – Opening the details preserves the order summary

```gherkin
Rule: Opening the details preserves the order summary
Scenario: Preserve the order summary during disclosure
  Given the order details are collapsed
  When I open the order details
  Then Shipping address reads "100 Market St, San Francisco"
  And Items reads "2x Studio Headphones"
```

## Gallery acceptance checks

Check “An interactive element that expands/collapses.” above Basic in each theme.
Compare the initial frame geometry separately. Check all seven section descriptions independently of the page description.

- **Basic**. Expand the basic trigger to show its details. Collapse it to hide them. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L205-L249)
- **Row trigger**. Activate the row and observe its detail content immediately below it. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L256-L278)
- **Bottom trigger**. Use the bottom trigger to reveal the remainder of the card. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L286-L364)
- **Settings**. Expand Notification settings and check each option can keep its value after collapse. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L371-L419)
- **Row actions**. Use a separate row action without expanding the row. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L427-L495)
- **Nested**. Open ui. Check 12-pixel indentation per level. Hover each folder and file. Only the hovered row receives the rounded accent. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L500-L533)
- **Profile**. Close Profile and reopen it. Keep JL and @huacnlee above the three fields. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L540-L575)

## Kit sections and images

[Section measurements and visual checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Basic and Row trigger | ChevronsUpDown sits beside the order title. The question uses ChevronRight when closed and ChevronDown when open. |
| Bottom trigger and Settings | The bottom edge switches between ChevronDown and ChevronUp. Notification settings uses a leading disclosure chevron. |
| Row actions | Plus sits beside API Keys. Asterisk marks each key. Ellipsis marks the sample action without opening a menu. |
| Nested and Profile beyond capture | Use Folder and FolderOpen for closed and open branches, File for leaves. Inbox, Calendar and Globe mark Last activity, Online since and Location. |

### Light · Basic, Row trigger, Bottom trigger, Settings, Row actions

[![Light · Basic, Row trigger, Bottom trigger, Settings, Row actions](../../../design/explorer-review/reference/light/16-collapsible.jpg)](../../../design/explorer-review/reference/light/16-collapsible.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
