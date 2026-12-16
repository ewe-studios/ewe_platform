# Icon — Identify a command by its symbol

## Context

Kit registers `IconStory` for this panel.
The example tracks the action name and glyph.

## Product goals

I can identify a command by its symbol in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can identify a command by its symbol. A symbol change preserves the command name.

## Start

The Search command has an inline symbol.

## Behaviours

- B1. I replace the symbol. The command retains its Search name.
- B2. I read the command without its symbol. The name still identifies Search.
- B3. I compare the search symbol with its colored copy. The same shape appears in two colors.
- B4. I inspect Search and Searching. I can distinguish the action from its busy state.
- B5. I open Custom Size. I can read the size label 10.

## Examples

### Example 1 — Identify a command by its symbol

#### Narratives

1. I replace the symbol.
2. I check that the command retains its Search name.

#### Activities

- I inspect Search and Searching.
- I confirm that I can distinguish the action from its busy state.

### Example 2 — I read the command without its symbol

Search has a name and a symbol.

#### Narratives

1. I read the command without its symbol.
2. I check that the name still identifies Search.

#### Activities

- I read the command without its symbol.
- Check that the name still identifies Search.

## Entities and aggregates

The Icon example groups the action name and glyph. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

A symbol change preserves the command name. The busy example remains distinct from the available command.

## Checks

[01 Coverage](checks/01-coverage/check.md) runs during-writing.
It checks records. Product verification needs separate evidence.

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The application owns the data. The gallery owns its examples. The theme controls presentation only.
[Source index](research/01-source.md) · [Workbench goal](../../GOAL.md)

- [Base](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Story](features/03-story.md) · [Proposed plan](plans/03-story.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
