# LayoutDirection

## Context

I use the component explorer to learn how LayoutDirection works.

## Product goals

- Use the same form when the reading direction changes.
- Reverse the application layout without losing my edits.

## Owner's outcome

As an application user, I want to use the same form when the reading direction changes.

<!-- story-kit-preview-start -->
[![Light theme. Direction, Arabic Form](../../design/explorer-review/reference/light/40-layout-direction.jpg)](../../design/explorer-review/reference/light/40-layout-direction.jpg)

Light theme. Direction, Arabic Form. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

The Arabic Form example is visible below Direction.

## Behaviours

- The same input retains its focus and search term.
- Start padding moves to the right and the chevron points left.

## Examples

### Narratives

1. The Arabic Form example is visible below Direction.
2. Switch the Direction example to right-to-left.
3. The example places the Arabic form controls in right-to-left order.

### Activities

- Select الملف الشخصي and then الإعدادات. Change the name to ليلى and search for كتاب.
- Turn off الإشعارات, set volume to 100 and check تذكرني.
- Change direction twice. Keep the selected tab, edits and search focus.
- Activate حفظ, إلغاء and التالي. None submits, clears or replaces the form.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- LayoutDirection groups the state used in the example. A named form input has focus and contains a search term.

## End

The example places the Arabic form controls in right-to-left order.

## Checks

- [Coverage check](checks/01-coverage/check.md)
- [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The [workbench goal](../../GOAL.md) defines the user outcome.
The linked source defines the reference behavior. The plans remain proposed.

| Feature | Proposed plan |
| --- | --- |
| [Base](features/01-base.md) | [Plan](plans/01-base.md) |
| [Styled component](features/02-styled-component.md) | [Plan](plans/02-styled-component.md) |
| [Story](features/03-story.md) | [Plan](plans/03-story.md) |

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
