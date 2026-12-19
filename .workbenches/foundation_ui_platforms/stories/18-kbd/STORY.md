# Kbd

## Context

I use Kbd in an application to read which keys form a shortcut.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Kbd to read which keys form a shortcut.

## Owner's outcome

I can read which keys form a shortcut on each supported device.

<!-- story-kit-preview-start -->
[![Light theme. Default, Outlined, Label](../../design/explorer-review/reference/light/38-kbd.jpg)](../../design/explorer-review/reference/light/38-kbd.jpg)

Light theme. Default, Outlined, Label. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Kbd control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. The available hints describe minus, plus and Escape.
2. I obtain their display text.
3. I observe that each hint names its own key and retains its modifier where supplied.

#### Activities

- I obtain their display text.
- I confirm that each hint names its own key and retains its modifier where supplied.

### Example 2

#### Narratives

1. The gallery shows the default keyboard hints.
2. I read the minus, plus and Escape hints in order.
3. I observe that each hint displays its own key and reading them emits no command.

#### Activities

- I read the minus, plus and Escape hints in order.
- I confirm that each hint displays its own key and reading them emits no command.

### Example 3

#### Narratives

1. I open Kbd and read Default, Outlined and Label in order.
2. I compare the two letter shortcuts and Enter across the first two sections.
3. I read Esc, ⌘1–9, ↑↓ and Enter / Tab without changing the application.

#### Activities

- I check the eight plain hints and the three matching outlined hints.
- I check the four literal labels. Only Enter / Tab has a border in Label.
- I compare [the four gallery cases](features/03-story.md#scenarios) with the [measured Kit image](checks/04-acceptance/visuals.md).

## Entities and aggregates

- Kbd holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that each hint displays its own key and reading them emits no command.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | [Coverage](checks/01-coverage/check.md) | during-writing | Check records and source links. |

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

Kbd displays a key or literal text. It binds no command.
The host owns device input. The gallery owns its route and fixture.
See the [source evidence](research/01-source.md).

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
