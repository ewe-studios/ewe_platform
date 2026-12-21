# Collapsible

## Context

I use the component explorer to learn how Collapsible works.

## Product goals

- Reveal details without giving up the surrounding page.
- Make this result observable. Its options become visible below the trigger.

## Owner's outcome

As an application user, I want to reveal details without giving up the surrounding page.

<!-- story-kit-preview-start -->
[![Light theme. Basic, Row trigger, Bottom trigger, Settings, Row actions](../../design/explorer-review/reference/light/16-collapsible.jpg)](../../design/explorer-review/reference/light/16-collapsible.jpg)

Light theme. Basic, Row trigger, Bottom trigger, Settings, Row actions. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

The page shows Basic, Row trigger, Bottom trigger, Settings, Row actions, Nested and Profile in order.
Notification settings, API Keys, components and Profile start open.
The order, password answer, usage breakdown and ui folder start closed.

## Behaviours

Each trigger changes one panel. A hidden child keeps its state.
Billing, Add key and More leave the panels and their contents unchanged.

## Examples

### Narratives

1. I enable Email notifications. I close Settings and open it again. Push and Email remain checked. SMS remains clear.
2. I open ui. I close components. Only main.rs remains. I reopen components and find the same three files under ui.

### Activities

- Compare the order summary, question and usage card before and after expansion.
- Check all three notification checkboxes and each key action.
- Open both folders independently. Collapse Profile and check that JL and @huacnlee remain.

## Entities and aggregates

Seven examples share eight independent disclosure states. Settings owns three independent checkbox values.

## End

The visible details match each trigger. Closing a panel hides its details and keeps its summary.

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
