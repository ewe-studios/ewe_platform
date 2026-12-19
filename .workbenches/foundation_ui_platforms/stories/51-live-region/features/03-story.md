# LiveRegion · Gallery story

## Context

The Kit registers [LiveRegionStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L108) for LiveRegion. The [source record](../research/01-source.md) lists the example and its visual references.

<!-- kit-reference-start -->
## Kit reference for LiveRegion

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/live_region_story.rs`.

Page title — **LiveRegion**

Page description — “Announce status changes to screen readers without moving focus.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Polite | Focus stays on the button; the status is announced after current speech. |
| Assertive | Interrupts current speech. Reserve for errors that block the task. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/42-liveregion.jpg](../../../design/explorer-review/reference/light/42-liveregion.jpg) | 1141 × 1399 | 203, 268, 368, 433 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 42-liveregion](../../../design/explorer-review/reference/light/42-liveregion.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| LiveRegion | 272 | 61 | 118 | 23 |
| Announce status changes to screen readers without moving focus. | 272 | 100 | 480 | 15 |
| Polite | 272 | 156 | 39 | 12 |
| Focus stays on the button; the status is announced after current speech. | 272 | 179 | 406 | 11 |
| Save | 640 | 231 | 30 | 10 |
| Assertive | 272 | 321 | 66 | 12 |
| Interrupts current speech. Reserve for errors that block the task. | 272 | 344 | 360 | 11 |
| Fail Save | 664 | 395 | 55 | 11 |

</details>

### Recover after a failed save

Begin with “Not saved”. Save announces “Saved 1 time” politely, without moving focus. Fail Save interrupts speech with “Could not save: disk full”.

[See the scenarios for A successful retry clears the save failure](#scenario-reference-1).

### Open LiveRegion from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/42-liveregion.jpg)

The desktop sidebar places **LiveRegion** at position 42, counting Introduction as the first page.
Searching for `liveregion` leaves only **LiveRegion**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

Save precedes the initial status “Not saved”. Fail Save follows it. Preserve that order when the status changes.


### Success count and failure message

[See the scenarios for Save failures preserve the success count until the next successful save](#scenario-reference-2).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: LiveRegion in the component gallery

  Rule: Polite and Assertive appear in order with Save and Fail Save

    Scenario: Open LiveRegion
      Given I have the component gallery open
      When I open LiveRegion
      Then Polite and Assertive appear in order with Save and Fail Save
      And the initial status reads Not saved
      And each outlined frame centers one text button and its region
      And neither icons nor Reset appear

  Rule: The status reads Saved 1 time and focus stays on Save

    Scenario: Activate Save
      Given a screen reader is speaking and Save has focus
      When I activate Save
      Then the status reads Saved 1 time and focus stays on Save
      And the announcement waits for the current speech to finish

  Rule: The status and spoken message both read Saved 2 times without a duplicate announcement

    Scenario: Activate Save a second time
      Given Save has succeeded once
      When I activate Save a second time
      Then the status and spoken message both read Saved 2 times without a duplicate announcement

  Rule: Could not save: disk full interrupts current speech without moving focus

    Scenario: Activate Fail Save
      Given the reader is speaking and Fail Save has focus
      When I activate Fail Save
      Then Could not save: disk full interrupts current speech without moving focus
      And the count stays unchanged and the reader announces the error only once

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Announce status changes to screen readers without moving focus. |
        | Polite | Focus stays on the button; the status is announced after current speech. |
        | Assertive | Interrupts current speech. Reserve for errors that block the task. |

  Rule: No disk error appears before a failure

    Scenario: Read the initial error region
      Given both regions have just opened
      When I read the initial error region
      Then no disk error appears before a failure

  Rule: The error reads Could not save: disk full and focus stays on Fail Save

    Scenario: Activate Fail Save with the keyboard
      Given the polite region shows Saved 2 times
      When I activate Fail Save with the keyboard
      Then the error reads Could not save: disk full and focus stays on Fail Save
      And the polite region still shows Saved 2 times
      And I hear the disk error once without another count announcement

  Rule: Saved 2 times appears and the disk error clears

    Scenario: Activate Save with the pointer
      Given an error is visible and the save count is one
      When I activate Save with the pointer
      Then Saved 2 times appears and the disk error clears

  Rule: The status reads Saved 1 time and the error disappears

    Scenario: Recover from a failure before the first save
      Given the status reads Not saved and the error reads Could not save: disk full
      When I activate Save
      Then the status reads Saved 1 time and the error disappears
```

<!-- gallery-cases-end -->

```gherkin
Feature: LiveRegion Gallery story

  Rule: The user can compare save and failure announcements

    Scenario: Compare save and failure announcements
      Given the Assertive example has keyboard focus on Fail Save
      When I activate Fail Save
      Then the error announces once with assertive priority and focus stays on Fail Save
```

<a id="scenario-reference-1"></a>

### Kit reference – A successful retry clears the save failure

```gherkin
Rule: A successful retry clears the save failure
Scenario: Recover after a failed save
  Given I save once and then use Fail Save
  When I press Save again
  Then the error clears
  And the status announces "Saved 2 times" after current speech
  And focus stays on Save
```

<a id="scenario-reference-2"></a>

### Kit reference – Save failures preserve the success count until the next successful save

```gherkin
Rule: Save failures preserve the success count until the next successful save
Scenario: Retain the success count after a failure
  Given the status reads "Saved 1 time"
  When I choose Fail Save
  Then the status remains "Saved 1 time"
  And "Could not save: disk full" appears after Fail Save

Scenario: Remove the failure on the next success
  Given the status reads "Saved 1 time"
  And "Could not save: disk full" is visible
  When I choose Save
  Then the status reads "Saved 2 times"
  And the failure message disappears
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare save and failure announcements | The error announces once with assertive priority and focus stays on Fail Save. |

## Scope

Own the example setup and observation needed to compare save and failure announcements. The base and themed features own reusable behavior.

## Laws

L1. Save and Fail Save keep their distinct announcement priorities.

## Invariants

I1. Updates do not move focus into the status region.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Status controls | Save and Fail Save are text controls. No dedicated story icon appears. Check the status announcement with focus still on the trigger. |

### Light · Polite, Assertive

[![Light · Polite, Assertive](../../../design/explorer-review/reference/light/42-liveregion.jpg)](../../../design/explorer-review/reference/light/42-liveregion.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Polite.** Open. Activate Save. The count announces after current speech and focus stays on Save. [live_region_story.rs:64](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/live_region_story.rs#L64-L80)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [live_region_story.rs:72](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/live_region_story.rs#L72)
- **Assertive.** Open. Activate Fail Save. The error interrupts current speech and focus stays on Fail Save. [live_region_story.rs:83](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/live_region_story.rs#L83-L98)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [live_region_story.rs:91](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/live_region_story.rs#L91)
- **Panel controls.** Use the [detailed examples](#scenarios) for control states, order and outcomes. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/live_region_story.rs#L46)

## Gallery contract

[Measured layout and source rules](../checks/04-acceptance/visuals.md) cover both sections.
Run all nine [examples](#scenarios) in Local and signed Server modes.

| Action | Polite | Assertive |
| --- | --- | --- |
| Open | Not saved | Empty |
| Save once | Saved 1 time | Empty |
| Save again | Saved 2 times | Empty |
| Fail Save at any count | Keep the count and text | Could not save: disk full |
| Fail Save again | Keep the count and text | Keep the same error without another announcement |
| Save after failure | Increment the last successful count | Clear without speech |

Use only Save and Fail Save. Keep focus on the keyboard trigger.
