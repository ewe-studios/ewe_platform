# Form

## Context

I use Form to edit one form field while retaining neighboring drafts. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me edit one form field while retaining neighboring drafts.
- Keep the same outcome in Local and signed Server modes for all Form examples.

## Owner's outcome

I can edit one form field while retaining neighboring drafts and verify the result in the component gallery.

<!-- story-kit-preview-start -->
[![Light theme. Name, Email, Bio, full width field, birthday, newsletter, Theme color and future events](../../design/explorer-review/reference/light/30-form.jpg)](../../design/explorer-review/reference/light/30-form.jpg)

Light theme. Name, Email, Bio, full width field, birthday, newsletter, Theme color and future events. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open Form in the gallery. I see one column with labels above the fields and Medium controls.

## Behaviours

- Change only email.
- Retain names when moving labels.
- Reflow without discarding drafts.

## Examples

### Example Change only email

I replace Email with pat@example.test. Email changes and Bio and birthday retain their drafts.

#### Narratives

1. Email, Bio and birthday have drafts.
2. I replace Email with pat@example.test.
3. Email changes and Bio and birthday retain their drafts.

#### Activities

- Change only email.

### Example Retain names when moving labels

I enable horizontal labels. Email moves beside the control and still names it.

#### Narratives

1. The form shows Email above its control.
2. I enable horizontal labels.
3. Email moves beside the control and still names it.

#### Activities

- Retain names when moving labels.

### Example Reflow without discarding drafts

I change the column count. The drafts remain and the Email label still names the same control.

#### Narratives

1. The Form example has horizontal labels and edited Email and Bio drafts.
2. I change the column count.
3. The drafts remain and the Email label still names the same control.

#### Activities

- Reflow without discarding drafts.

### Example Keep the two choices together

I choose a birthday and a red theme color. I turn on “Subscribe our newsletter”.
“Use this color for future events” becomes checked. I clear that box and both choices turn off.
The birthday and color remain unchanged.

### Example Change the title and size

I choose Dr. from Mr., Mrs., Ms. and Dr. Jason Lee stays in Name.
I try XSmall, Small, Medium and Large. The fields resize and keep my edits.

See [all 20 examples](features/03-story.md#scenarios) and [the measured layout](checks/04-acceptance/visuals.md).

## Entities and aggregates

Field draft, label association, and column layout. The gallery connects these entities in the example.

## End

I can check that the drafts remain and the Email label still names the same control.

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
