# Scroll — Story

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

- [Reference image 59-scrollbar](../../../design/explorer-review/reference/light/59-scrollbar.jpg)
