# Switch gallery example

<!-- kit-reference-start -->
## Kit reference for Switch

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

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

```gherkin
Rule: Security alerts use an independent switch
Scenario: Enable security alerts independently
  Given both default settings show their initial states
  When I activate Security alerts
  Then both switches show on
  And the long-label switch stays off
```

### Pointer and keyboard behavior

Use a primary click or keyboard activation. The thumb slides with a spring. Toggle again during motion to reverse from the current position.

### Open Switch from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/73-switch.jpg)

The desktop sidebar places **Switch** at position 73, counting Introduction as the first page.
Searching for `switch` leaves only **Switch**. Keep the heading and status name equal to the selected row.

### Reverse a moving switch

The thumb moves horizontally within the track. Its movement responds to a new selection before the first movement ends.

```gherkin
Rule: An in-motion switch can reverse direction
Scenario: Reverse before the thumb reaches the other side
  Given Product updates starts on
  And I switch it off
  When I switch it on again during travel
  Then the thumb turns back from its current position
  And it settles at the on end without moving the track
```
The default spring response is 280 milliseconds. The final fraction of the movement can continue past that time.

Kit sources under `crates` — `component/src/switch.rs`, `component/src/theme/motion.rs`, `base/src/motion.rs`.

### Live Kit observation on Mac

At Medium, the first two switches start on and off, respectively.
“Automatically transcribe downloaded episodes” starts off. “Automatically download new episodes” stays on and disabled.
The next unnamed switch and Airplane mode also stay on and disabled.
Success starts on. Destructive starts off. Disabled stays on.

<!-- kit-reference-end -->

## Context

The Kit gallery registers [SwitchStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L140) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Switch gallery example

  Rule: Airplane mode stays on

    Scenario: Try the disabled switch label
      Given Airplane mode is disabled and on
      When I click its label
      Then Airplane mode stays on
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

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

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
Run all [sixteen gallery cases](../checks/04-acceptance/gallery.feature) on local and in-process server desktops.
The four sections contain exactly two, two, two and three switches in that order.
Only Product updates, Security alerts, transcription, Success and Destructive accept changes.
Changing the size preserves all nine values and their availability.
