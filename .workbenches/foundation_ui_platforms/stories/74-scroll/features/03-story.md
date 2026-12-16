# Scroll — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use the scroll area below Options. Short has five rows but still extends beyond the viewport horizontally.

[Related Kit page](../../63-scrollbar/features/03-story.md) · [Page measurements](../../63-scrollbar/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![scroll in the Kit gallery, 59-scrollbar with light theme](../../../design/explorer-review/reference/light/59-scrollbar.jpg)
<!-- shared-kit-end -->

## Context

Follow a visible example from the component explorer.

The Kit gallery has no dedicated Scroll registration. Use the [shared ScrollbarStory example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs).

## Verbs (actions)

- Scroll upward.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- The vertical position changes and the right edge stays visible.

## Invariants

- Scrolling leaves the perpendicular offset unchanged.

## Scenarios

```gherkin
Rule: The vertical position changes and the right edge stays visible

  Scenario: The vertical position changes and the right edge stays visible
    Given The shared Scrollbar example is at the bottom-right corner
    When I scroll upward
    Then The vertical position changes and the right edge stays visible
```

```gherkin
Rule: The content stays at its initial position

  Scenario: The content stays at its initial position
    Given The Short data set fits a viewport on one axis
    When I try to scroll along that axis
    Then The content stays at its initial position
```

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
