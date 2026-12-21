# Link

## Context

I use Link to follow an available link and leave unavailable links inactive. The [workbench goal](../../GOAL.md) covers the same workflow across platforms.

## Product goals

- Let me follow an available link and leave unavailable links inactive.
- Keep the same outcome in Local and signed Server modes where the gallery supports them.

## Owner's outcome

I can follow an available link and leave unavailable links inactive and verify the result in the component gallery.

<!-- story-kit-preview-start -->
[![link in the Kit gallery, 09-bubble-page2 with light theme](../../design/explorer-review/reference/light/09-bubble-page2.jpg)](../../design/explorer-review/reference/light/09-bubble-page2.jpg)

link in the Kit gallery, 09-bubble-page2 with light theme. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

I open the Link example or its shared host in the gallery.

## Behaviours

- Route an enabled link once.
- Differentiate a disabled link.
- Exercise a shared documentation link.

## Examples

### Example Route an enabled link once

I activate it with Enter. The opener receives /docs once.

#### Narratives

1. Documentation points to /docs.
2. I activate it with Enter.
3. The opener receives /docs once.

#### Activities

- Route an enabled link once.

### Example Differentiate a disabled link

I press Tab from the previous focus stop. The link shows its disabled state and is omitted from keyboard stops.

#### Narratives

1. Documentation is disabled.
2. I press Tab from the previous focus stop.
3. The link shows its disabled state and is omitted from keyboard stops.

#### Activities

- Differentiate a disabled link.

### Example Exercise a shared documentation link

I activate the link by keyboard once. The opener receives https://gpui-kit.com/ once.

#### Narratives

1. The Bubble example shows Open the component documentation.
2. I activate the link by keyboard once.
3. The opener receives https://gpui-kit.com/ once.

#### Activities

- Exercise a shared documentation link.

## Entities and aggregates

Link name, destination, and opener. The gallery connects these entities in the example.

## End

I can check that the opener receives https://gpui-kit.com/ once.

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
