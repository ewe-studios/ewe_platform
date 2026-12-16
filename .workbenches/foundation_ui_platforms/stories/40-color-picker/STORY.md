# ColorPicker

## Context

I use ColorPicker to preview a color and commit it only by choosing it. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me preview a color and commit it only by choosing it.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can preview a color and commit it only by choosing it and verify the result in the component gallery.

## Start

I open the ColorPicker example or its shared host in the gallery.

## Behaviours

- Separate hover from selection.
- Restore the selected swatch after preview.
- Commit a color in the picker example.

## Examples

### Example Separate hover from selection

I move away from red. The committed color remains blue.

#### Narratives

1. Blue is committed and red is the hover preview.
2. I move away from red.
3. The committed color remains blue.

#### Activities

- Separate hover from selection.

### Example Restore the selected swatch after preview

I leave the swatch. The trigger shows blue again.

#### Narratives

1. A red swatch preview is active over committed blue.
2. I leave the swatch.
3. The trigger shows blue again.

#### Activities

- Restore the selected swatch after preview.

### Example Commit a color in the picker example

I select the previewed swatch. Selection updates the committed swatch once.

#### Narratives

1. Theme Color previews a swatch that differs from its committed value.
2. I select the previewed swatch.
3. Selection updates the committed swatch once.

#### Activities

- Commit a color in the picker example.

## Entities and aggregates

Committed color, swatch, and temporary preview. The gallery connects these entities in the example.

## End

I can check that selection updates the committed swatch once.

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
