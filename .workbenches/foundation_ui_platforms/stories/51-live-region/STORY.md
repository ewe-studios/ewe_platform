# LiveRegion

## Context

I use LiveRegion to hear save results without losing keyboard focus. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me hear save results without losing keyboard focus.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can hear save results without losing keyboard focus and verify the result in the component gallery.

<!-- story-kit-preview-start -->
[![Light theme. Polite, Assertive](../../design/explorer-review/reference/light/42-liveregion.jpg)](../../design/explorer-review/reference/light/42-liveregion.jpg)

Light theme. Polite, Assertive. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the LiveRegion example or its shared host in the gallery.

## Behaviours

- Deduplicate unchanged status.
- Expose urgent status with its priority.
- Compare save and failure announcements.

## Examples

### Example Deduplicate unchanged status

I render Saved 1 time again. The announcement queue contains one update.

#### Narratives

1. The status changes from empty to Saved 1 time.
2. I render Saved 1 time again.
3. The announcement queue contains one update.

#### Activities

- Deduplicate unchanged status.

### Example Expose urgent status with its priority

I inspect the status region. It exposes Could not save: disk full as an assertive update.

#### Narratives

1. The failed-save message appears.
2. I inspect the status region.
3. It exposes Could not save: disk full as an assertive update.

#### Activities

- Expose urgent status with its priority.

### Example Compare save and failure announcements

I activate Fail Save. The error announces once with assertive priority and focus stays on Fail Save.

#### Narratives

1. The Assertive example has keyboard focus on Fail Save.
2. I activate Fail Save.
3. The error announces once with assertive priority and focus stays on Fail Save.

#### Activities

- Compare save and failure announcements.

## Entities and aggregates

Message, priority, announcement queue, and trigger. The gallery connects these entities in the example.

## End

I can check that the error announces once with assertive priority and focus stays on Fail Save.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | [Coverage](checks/01-coverage/check.md) | during-writing | Check that the numbered story has all required records. |

- [Base behavior](features/01-base.md) and its [proposed plan](plans/01-base.md).
- [Themed component](features/02-styled-component.md) and its [proposed plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and its [proposed plan](plans/03-story.md).
- [Source evidence and reference images](research/01-source.md).

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The base feature owns observed state and effects. The themed feature owns presentation. The gallery feature owns the example and its acceptance check.

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.

## Gallery examples in both modes

I start with “Not saved” and an empty error. Save changes the text to “Saved 1 time”, then “Saved 2 times”.
Fail Save keeps my count. I hear “Could not save: disk full” once.
I can recover with Save before or after my first success. Each success clears the error and increments my count.
I use the [nine examples](features/03-story.md#scenarios) and [light layout](checks/04-acceptance/visuals.md) in Local and signed Server modes.
