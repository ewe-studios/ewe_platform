# Table — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [TableStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L141). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs#L64).

## Verbs (actions)

- Compare INV001 in both sections.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- Both show Credit Card and $250.00. Only Bordered labels the Method column.

## Invariants

- Each invoice value remains in its original column.

## Scenarios

```gherkin
Rule: Both show Credit Card and $250.00. Only Bordered labels the Method column

  Scenario: Both show Credit Card and $250.00. Only Bordered labels the Method column
    Given Default shows seven invoices and Bordered repeats the first six
    When I compare INV001 in both sections
    Then Both show Credit Card and $250.00. Only Bordered labels the Method column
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

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default and Bordered | Paid, Pending and Unpaid are outlined text tags in green, amber and red. Bordered omits the status tags. Neither example shows sort symbols. |

### Light · Default, Bordered

[![Light · Default, Bordered](../../../design/explorer-review/reference/light/74-table.jpg)](../../../design/explorer-review/reference/light/74-table.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

Use the [section measurements and visual checks](../checks/04-acceptance/visuals.md) with all eleven gallery scenarios.
Run each scenario locally and through the in-process server.
