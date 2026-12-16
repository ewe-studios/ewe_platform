# Resizable — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [ResizableStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L123). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L64).

[Section measurements, source dimensions and open visual checks](../checks/04-acceptance/visuals.md)

## Verbs (actions)

- Drag nested and growing dividers. Hide and restore Left with each growth setting.
- Compact and reset both sides independently.

## Scope

Run all 20 [gallery scenarios](../checks/04-acceptance/gallery.feature) in order of registration with a fresh fixture for each case.

## Laws

- Reset restores either outer pane to 200 pixels. Center absorbs the change.
- Keep the 80-pixel target pending resolution of the [Kit minimum](../research/01-source.md#right-pane-minimum).

## Invariants

- The divider preserves each pane’s configured minimum.

## Scenarios

```gherkin
Rule: The left pane returns to 200 pixels

  Scenario: The left pane returns to 200 pixels
    Given The Programmatic Resize example shows a 100 pixel left pane after Compact left
    When I choose “Reset left → 200”
    Then The left pane returns to 200 pixels
```

```gherkin
Rule: The right pane measures 80 pixels

  Scenario: The right pane measures 80 pixels
    Given The Programmatic Resize example starts with a 200 pixel right pane
    When I choose “Compact right → 80”
    Then The right pane measures 80 pixels
```

## Gallery acceptance checks

- **Nested Panels**. Move a nested divider and compare the two child sizes. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L71-L110)
- **Growing Panel**. Grow the open pane and check that the adjacent pane remains within its size limits. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L113-L134)
- **Flex Behavior**. Toggle the left pane and compare flexible sizing with fixed sizing. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L149-L217)
- **Programmatic Resize**. Exercise each Compact and Reset button. Compare each target pane width with the label. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L224-L296)

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Panel boundaries | Thin dividers separate labeled panes. The photograph shows no icon buttons on the dividers. |

### Light · Nested Panels, Growing Panel

[![Light · Nested Panels, Growing Panel](../../../design/explorer-review/reference/light/57-resizable.jpg)](../../../design/explorer-review/reference/light/57-resizable.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
