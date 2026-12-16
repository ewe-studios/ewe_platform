# Separator — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [SeparatorStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L127). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/separator_story.rs#L42).

## Verbs (actions)

- Inspect the solid and dashed examples.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- Horizontal lines span across content and vertical lines divide adjacent items.

## Invariants

- The separator preserves the order of the adjacent items.

## Scenarios

```gherkin
Rule: Horizontal lines span across content and vertical lines divide adjacent items

  Scenario: Horizontal lines span across content and vertical lines divide adjacent items
    Given The Horizontal and Vertical examples are visible
    When I inspect the solid and dashed examples
    Then Horizontal lines span across content and vertical lines divide adjacent items
```

```gherkin
Rule: The solid line is continuous and the dashed line has repeated gaps

  Scenario: The solid line is continuous and the dashed line has repeated gaps
    Given The Vertical example has Solid and Dashed styles
    When I inspect each line between the adjacent items
    Then The solid line is continuous and the dashed line has repeated gaps
```

## Gallery acceptance checks

- **Horizontal**. Compare solid and dashed horizontal lines with and without labels. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/separator_story.rs#L47-L61)
- **Vertical**. Compare the line direction and dash pattern between adjacent contents. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/separator_story.rs#L64-L75)
- **In Context**. Check the boundary between the surrounding content regions. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/separator_story.rs#L78-L101)

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| In Context | Vertical rules divide Docs, GitHub and Source. Solid and dashed rules separate labels without an icon. |

### Light · Horizontal, Vertical, In Context

[![Light · Horizontal, Vertical, In Context](../../../design/explorer-review/reference/light/61-separator.jpg)](../../../design/explorer-review/reference/light/61-separator.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
