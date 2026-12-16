# GridLayout — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [GridLayoutStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L97). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/grid_layout_story.rs#L304).

## Verbs (actions)

- Choose Reset layout.

## Scope

Run all 19 linked cases in both delivery modes. The two grids have independent state.

## Laws

- The original card bounds return.

## Invariants

- Cards occupy distinct cells when collision prevention is enabled.

## Scenarios

```gherkin
Rule: The original card bounds return

  Scenario: The original card bounds return
    Given The editable Dashboard contains a card that has moved
    When I choose Reset layout
    Then The original card bounds return
    And the report shows the selected tile if it still exists
```

```gherkin
Rule: The Dashboard cards occupy separate rows in one column

  Scenario: The Dashboard cards occupy separate rows in one column
    Given The Dashboard example has more than one card across
    When I enable One column
    Then The Dashboard cards occupy separate rows in one column
```

## Gallery acceptance checks

- **Dashboard**. Check Vertical, Horizontal and Free separately. Verify collision prevention, the One column arrangement, and Reset layout independently. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/grid_layout_story.rs#L312-L356)
- **Drag Handle**. Drag from the handle and verify the card moves. Start outside the handle and verify the card stays in place. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/grid_layout_story.rs#L359-L385)

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Grid controls | A corner grip resizes editable tiles. Drag Handle restricts moving to the header. The story specifies no separate named drag icon. |

### Light · Dashboard, Drag Handle

[![Light · Dashboard, Drag Handle](../../../design/explorer-review/reference/light/31-gridlayout.jpg)](../../../design/explorer-review/reference/light/31-gridlayout.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

[Section measurements, card content and visual rejection checks](../checks/04-acceptance/visuals.md)
