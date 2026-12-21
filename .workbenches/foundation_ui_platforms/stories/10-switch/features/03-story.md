# Switch gallery example

## Context

The Kit gallery registers [SwitchStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L140) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- kit-reference-start -->
## Kit reference for Switch

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/switch_story.rs`.

Page title — **Switch**

Page description — “Turn a setting on or off.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Switches work well in a compact settings list. |
| Long labels | Long setting names wrap while the track keeps its size. |
| Disabled | Unavailable switches preserve their current value. |
| Color | Semantic colors can reinforce the setting state. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/73-switch.jpg](../../../design/explorer-review/reference/light/73-switch.jpg) | 1141 × 1399 | 239, 444, 532, 711, 799, 852, 940, 993 |
| [dark/73-switch.jpg](../../../design/explorer-review/reference/dark/73-switch.jpg) | 1141 × 1399 | 239, 444, 532, 711, 799, 852, 940, 993 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 73-switch](../../../design/explorer-review/reference/light/73-switch.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Switch | 272 | 61 | 72 | 18 |
| Default | 272 | 192 | 51 | 12 |
| Product updates | 460 | 279 | 119 | 16 |
| New features and release notes. | 460 | 309 | 202 | 11 |
| Security alerts | 460 | 364 | 103 | 16 |
| Important activity on your account. | 460 | 394 | 220 | 13 |
| Long labels | 272 | 485 | 81 | 15 |
| Long setting names wrap while the track keeps its size. | 272 | 508 | 307 | 11 |
| Automatically transcribe | 599 | 570 | 156 | 14 |
| downloaded episodes | 600 | 590 | 140 | 14 |
| episodes | 600 | 662 | 57 | 13 |
| Disabled | 272 | 752 | 61 | 12 |
| Unavailable switches preserve their current value. | 272 | 775 | 276 | 11 |
| Color | 272 | 893 | 38 | 12 |

[Dark · 73-switch](../../../design/explorer-review/reference/dark/73-switch.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Switch | 272 | 61 | 73 | 18 |
| Default | 272 | 192 | 51 | 12 |
| Product updates | 460 | 280 | 119 | 15 |
| New features and release notes. | 460 | 309 | 202 | 11 |
| Security alerts | 460 | 365 | 103 | 15 |
| Important activity on your account. | 460 | 395 | 220 | 12 |
| Long labels | 272 | 485 | 81 | 15 |
| Automatically transcribe | 599 | 570 | 156 | 14 |
| downloaded episodes | 599 | 590 | 141 | 14 |
| episodes | 600 | 663 | 57 | 12 |
| Disabled | 272 | 752 | 61 | 12 |
| Unavailable switches preserve their current value. | 272 | 775 | 276 | 11 |
| Color | 272 | 893 | 38 | 12 |

</details>

### Enable security alerts independently

Product updates starts on above “New features and release notes.” Security alerts starts off above “Important activity on your account.”
The long-label example wraps in 320 pixels and keeps the track width fixed.

[See the scenarios for Security alerts use an independent switch](#scenario-reference-1).

### Pointer and keyboard behavior

Use a primary click or keyboard activation. The thumb slides with a spring. Toggle again during motion to reverse from the current position.

### Open Switch from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/73-switch.jpg)

The desktop sidebar places **Switch** at position 73, counting Introduction as the first page.
Searching for `switch` leaves only **Switch**. Keep the heading and status name equal to the selected row.

### Reverse a moving switch

The thumb moves horizontally within the track. Its movement responds to a new selection before the first movement ends.

[See the scenarios for An in-motion switch can reverse direction](#scenario-reference-2).
The default spring response is 280 milliseconds. The final fraction of the movement can continue past that time.

Kit sources under `crates` — `component/src/switch.rs`, `component/src/theme/motion.rs`, `base/src/motion.rs`.

### Live Kit observation on Mac

At Medium, the first two switches start on and off, respectively.
“Automatically transcribe downloaded episodes” starts off. “Automatically download new episodes” stays on and disabled.
The next unnamed switch and Airplane mode also stay on and disabled.
Success starts on. Destructive starts off. Disabled stays on.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Switch in the component gallery

  Rule: Product updates starts on with New features and release notes.

    Scenario: Open Switch
      Given I have the component gallery open
      When I open Switch
      Then Product updates starts on with New features and release notes.
      And Security alerts starts off with Important activity on your account.
      And the single size menu reads "Size: Medium"
      And the sections contain exactly these switches in order
        | Section | Label | On | Available |
        | Default | Product updates | yes | yes |
        | Default | Security alerts | no | yes |
        | Long labels | Automatically transcribe downloaded episodes | no | yes |
        | Long labels | Automatically download new episodes | yes | no |
        | Disabled | | yes | no |
        | Disabled | Airplane mode | yes | no |
        | Color | Success | yes | yes |
        | Color | Destructive | no | yes |
        | Color | Disabled | yes | no |
      And no switch has an icon

  Rule: The thumb moves left once and Security alerts stays off

    Scenario: Turn Product updates off
      Given Product updates is on
      When I turn Product updates off
      Then the thumb moves left once and Security alerts stays off

  Rule: Security alerts becomes on once and keeps focus while Product updates stays on

    Scenario: Press Space on Security alerts
      Given Security alerts is off
      When I press Space on Security alerts
      Then Security alerts becomes on once and keeps focus while Product updates stays on

  Rule: Only its switch changes and both tracks stay 36 by 20 pixels at Medium

    Scenario: Activate Automatically transcribe downloaded episodes
      Given the long labels wrap
      When I activate Automatically transcribe downloaded episodes
      Then only its switch changes and both tracks stay 36 by 20 pixels at Medium

  Rule: Try to toggle Airplane mode. It stays on and unavailable without a change event

    Scenario: Try to toggle Airplane mode
      Given Airplane mode is disabled
      When I click the Airplane mode label
      Then it stays on and unavailable without a change event

  Rule: Its track turns red while Success stays green and Disabled stays faded green

    Scenario: Turn Destructive on
      Given Success is on and Destructive is off
      When I turn Destructive on
      Then its track turns red while Success stays green and Disabled stays faded green

  Rule: The menu closes and the caption reads "Size: Small"

    Scenario: Choose Small from Medium
      Given the open size menu marks only Medium
      And all nine tracks measure 36 by 20 pixels with 16 pixel thumbs
      And Destructive is on after one accepted change
      And the other eight switches have their opening values and availability
      When I choose Small
      Then the menu closes and the caption reads "Size: Small"
      And only Small has the selection mark
      And all nine tracks measure 28 by 16 pixels with 12 pixel thumbs
      And all nine values and availability states stay unchanged
      And the accepted change count stays at one

  Rule: The menu closes and the caption reads "Size: XSmall"

    Scenario: Choose XSmall from Small
      Given the open size menu marks only Small
      And all nine tracks measure 28 by 16 pixels with 12 pixel thumbs
      And Destructive is on after one accepted change
      And the other eight switches have their opening values and availability
      When I choose XSmall
      Then the menu closes and the caption reads "Size: XSmall"
      And only XSmall has the selection mark
      And all nine tracks measure 28 by 16 pixels with 12 pixel thumbs
      And all nine values and availability states stay unchanged
      And the accepted change count stays at one

  Rule: The menu closes and the caption reads "Size: Large"

    Scenario: Choose Large from XSmall
      Given the open size menu marks only XSmall
      And all nine tracks measure 28 by 16 pixels with 12 pixel thumbs
      And Destructive is on after one accepted change
      And the other eight switches have their opening values and availability
      When I choose Large
      Then the menu closes and the caption reads "Size: Large"
      And only Large has the selection mark
      And all nine tracks measure 44 by 24 pixels with 20 pixel thumbs
      And all nine values and availability states stay unchanged
      And the accepted change count stays at one

  Rule: The menu closes and the caption reads "Size: Medium"

    Scenario: Choose Medium from Large
      Given the open size menu marks only Large
      And all nine tracks measure 44 by 24 pixels with 20 pixel thumbs
      And Destructive is on after one accepted change
      And the other eight switches have their opening values and availability
      When I choose Medium
      Then the menu closes and the caption reads "Size: Medium"
      And only Medium has the selection mark
      And all nine tracks measure 36 by 20 pixels with 16 pixel thumbs
      And all nine values and availability states stay unchanged
      And the accepted change count stays at one

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Turn a setting on or off. |
        | Default | Switches work well in a compact settings list. |
        | Long labels | Long setting names wrap while the track keeps its size. |
        | Disabled | Unavailable switches preserve their current value. |
        | Color | Semantic colors can reinforce the setting state. |

  Rule: The focus request fails

    Scenario: Reject focus on Airplane mode
      Given Switch opens with Airplane mode on and unavailable
      And the accepted change count is zero
      When I request keyboard focus on Airplane mode
      Then the focus request fails
      And Airplane mode has no focus ring
      And it stays on and unavailable with zero accepted changes

  Rule: Reject Enter on Airplane mode. The control rejects activation

    Scenario: Reject Enter on Airplane mode
      Given Airplane mode is on and unavailable without keyboard focus
      And the accepted change count is zero
      When I send Enter to Airplane mode
      Then the control rejects activation
      And its thumb stays on the right without a focus ring
      And it stays on and unavailable with zero accepted changes

  Rule: Automatically transcribe downloaded episodes is off and available

    Scenario: Read both long labels
      Given Long labels has just opened
      When I compare the two rows
      Then Automatically transcribe downloaded episodes is off and available
      And Automatically download new episodes is on and unavailable

  Rule: The unavailable switch stays on

    Scenario: Try the second long label
      Given Automatically download new episodes is checked
      When I press Automatically download new episodes
      Then the unavailable switch stays on

  Rule: Success turns off while Disabled stays on with a faded green track

    Scenario: Separate the two green switches
      Given Success and Disabled are both on in Color
      When I turn off Success
      Then Success turns off while Disabled stays on with a faded green track
```

<!-- gallery-cases-end -->

```gherkin
Feature: Switch gallery example

  Rule: Airplane mode stays on

    Scenario: Try the disabled switch label
      Given Airplane mode is disabled and on
      When I click its label
      Then Airplane mode stays on
```

<a id="scenario-reference-1"></a>

### Kit reference – Security alerts use an independent switch

```gherkin
Rule: Security alerts use an independent switch
Scenario: Enable security alerts independently
  Given both default settings show their initial states
  When I activate Security alerts
  Then both switches show on
  And the long-label switch stays off
```

<a id="scenario-reference-2"></a>

### Kit reference – An in-motion switch can reverse direction

```gherkin
Rule: An in-motion switch can reverse direction
Scenario: Reverse before the thumb reaches the other side
  Given Product updates starts on
  And I switch it off
  When I switch it on again during travel
  Then the thumb turns back from its current position
  And it settles at the on end without moving the track
```

## Verbs (actions)

I click its label.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I click its label, Airplane mode stays on.

## Invariants

A disabled switch emits no change.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default and Long labels | The contrasting circular thumb sits at the right for Product updates and left for Security alerts. Long labels place the switch before wrapping text. |
| Disabled and Color | The two disabled switches keep their thumbs at the right. Success uses a green track. Destructive starts off. The disabled green switch stays faint. |

### Light · Default, Long labels, Disabled, Color

[![Light · Default, Long labels, Disabled, Color](../../../design/explorer-review/reference/light/73-switch.jpg)](../../../design/explorer-review/reference/light/73-switch.jpg)

### Dark · Default, Long labels, Disabled, Color

[![Dark · Default, Long labels, Disabled, Color](../../../design/explorer-review/reference/dark/73-switch.jpg)](../../../design/explorer-review/reference/dark/73-switch.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in local and in-process server modes.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** Confirm the labeled switches change independently and their thumbs move on activation. [switch_story.rs:76](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L76-L143)
- **Long labels.** Confirm long text remains readable and the label activates the corresponding switch. [switch_story.rs:146](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L146-L174)
- **Disabled.** Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [switch_story.rs:177](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L177-L193)
- **Color.** Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [switch_story.rs:196](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L196-L227)
- **Panel options.** The Kit story sets the initial values. The track dimensions come from the public reference control. [reference state](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L43-L54)

## Visual acceptance

Use the [section measurements and source dimensions](../checks/04-acceptance/visuals.md).
Run all [sixteen gallery cases](#scenarios) on local and in-process server desktops.
The four sections contain exactly two, two, two and three switches in that order.
Only Product updates, Security alerts, transcription, Success and Destructive accept changes.
Changing the size preserves all nine values and their availability.
