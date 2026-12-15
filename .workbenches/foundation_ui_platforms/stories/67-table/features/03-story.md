# Table — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [TableStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L141). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs#L64).

## Verbs (actions)

- Compare INV001 in both sections.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- Both show Credit Card and $250.00 in their Method and Amount columns.

## Invariants

- Each invoice value remains in its original column.

## Scenarios

```gherkin
Rule: Both show Credit Card and $250.00 in their Method and Amount columns

  Scenario: Both show Credit Card and $250.00 in their Method and Amount columns
    Given The Default and Bordered sections show the same invoices
    When I compare INV001 in both sections
    Then Both show Credit Card and $250.00 in their Method and Amount columns
```

```gherkin
Rule: The footer displays $2,250.00 at the right edge

  Scenario: The footer displays $2,250.00 at the right edge
    Given The Default section lists seven invoices
    When I inspect the footer
    Then The footer displays $2,250.00 at the right edge
```

## Gallery acceptance checks

- **Default**. Check the Status span, seven invoice rows and right edge total. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs#L98-L134)
- **Bordered**. Check six rows, alternate shading and the Method column with no Status column. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs#L137-L171)

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Reference image 74-table](../../../design/explorer-review/reference/light/74-table.jpg)
