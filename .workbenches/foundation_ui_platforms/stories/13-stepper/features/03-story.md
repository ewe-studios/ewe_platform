# Stepper gallery example

<!-- kit-reference-start -->
## Kit reference for Stepper

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/stepper_story.rs`.

Page title — **Stepper**

Page description — “A step-by-step process for users to navigate through a series of steps.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Horizontal Stepper | — |
| Icon Stepper | — |
| Vertical Stepper | — |
| Text Center | — |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Calendar](../../../design/kit-icons/calendar.svg) · [Inbox](../../../design/kit-icons/inbox.svg) · [Frame](../../../design/kit-icons/frame.svg) · [Info](../../../design/kit-icons/info.svg) · [Building2](../../../design/kit-icons/building-2.svg) · [Asterisk](../../../design/kit-icons/asterisk.svg) · [Folder](../../../design/kit-icons/folder.svg) · [CircleCheck](../../../design/kit-icons/circle-check.svg)

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/72-stepper.jpg](../../../design/explorer-review/reference/light/72-stepper.jpg) | 1141 × 1399 | 220, 304, 373, 457, 526, 839, 908, 1015 |

### Keep the order icons paired with their steps

The 480-pixel Icon Stepper starts at Order Details. Calendar, Inbox, Frame and Info represent Order Details, Shipping, Preview and Finish respectively.

```gherkin
Scenario: Keep the order icons paired with their steps
  Given the stepper is enabled
  When I choose Preview
  Then the active step carries the Frame icon
  And Shipping still uses Inbox and Finish still uses Info
```

### Open Stepper from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/72-stepper.jpg)

The desktop sidebar places **Stepper** at position 72, counting Introduction as the first page.
Searching for `stepper` leaves only **Stepper**. Keep the heading and status name equal to the selected row.
<!-- kit-reference-end -->

## Context

The Kit gallery registers [StepperStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L139) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Stepper gallery example

  Rule: The active marker moves to step three and prior steps show their completion state

    Scenario: Select Step 3
      Given the interactive example shows step two as current
      When I select Step 3
      Then the active marker moves to step three and prior steps show their completion state
```

## Verbs (actions)

I select Step 3.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I select Step 3, the active marker moves to step three and prior steps show their completion state.

## Invariants

Selecting a step preserves the sequence of step labels.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Horizontal Stepper and Text Center | Numbered circles mark the steps. Horizontal Stepper starts at Step 2. Text Center starts at Step 1. |
| Icon Stepper | Calendar marks Order Details, Inbox marks Shipping, Frame marks Preview and Info marks Finish. Order Details starts on a dark circle. |
| Vertical Stepper | Building2, Asterisk, Folder and CircleCheck precede Steps 1 through 4. The first three circles start dark. The last starts pale. Options marks Disabled with Check when active. |

### Light · Horizontal Stepper, Icon Stepper, Vertical Stepper, Text Center

[![Light · Horizontal Stepper, Icon Stepper, Vertical Stepper, Text Center](../../../design/explorer-review/reference/light/72-stepper.jpg)](../../../design/explorer-review/reference/light/72-stepper.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Horizontal Stepper.** Start on Step 2. Select Step 3 and check the current marker. [stepper_story.rs:89](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L89-L104)
- **Icon Stepper.** Select Shipping and check the Inbox marker. Select Preview and check Frame. [stepper_story.rs:107](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L107-L125)
- **Vertical Stepper.** Confirm the step order runs vertically and the active marker follows a choice. [stepper_story.rs:128](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L128-L156)
- **Text Center.** Confirm each label aligns to the center of its marker when the sample has wide spacing. [stepper_story.rs:159](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L159-L189)
- **Panel settings.** The toolbar sets four sizes and one shared disabled state. [Explorer coverage](../../../checks/explorer-coverage/03-forms.md#stepper)

## Visual acceptance

Use the [measured Kit frames and source dimensions](../checks/04-acceptance/visuals.md).
Run all ten gallery cases in Local and signed in-process Server modes.
Start each case with fresh choices 2, 1, 3 and 1. Keep the other groups unchanged after each selection.
