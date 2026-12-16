# LayoutDirection — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [LayoutDirectionStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L106). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L75).

## Verbs (actions)

- Switch the Direction example to right-to-left.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- The example places the Arabic form controls in right-to-left order.

## Invariants

- Direction changes preserve the original field values.

## Scenarios

```gherkin
Rule: The example places the Arabic form controls in right-to-left order

  Scenario: The example places the Arabic form controls in right-to-left order
    Given The Arabic Form example is visible below Direction
    When I switch the Direction example to right-to-left
    Then The example places the Arabic form controls in right-to-left order
```

```gherkin
Rule: The option stays checked after the change

  Scenario: The option stays checked after the change
    Given The Arabic Form Remember option is checked
    When I switch direction
    Then The option stays checked after the change
```

## Gallery acceptance checks

- **Direction**. Switch direction and check the name of the toggle changes to offer the opposite direction. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L83-L114)
- **Arabic Form**. Compare the action order, search prefix and Next arrow. Check that switching direction preserves the Remember option. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L117-L199)

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Arabic Form | Search occupies the input prefix. The Next action uses ChevronRight in left-to-right layout and ChevronLeft in right-to-left layout. Mirror placement with the global direction. |

### Light · Direction, Arabic Form

[![Light · Direction, Arabic Form](../../../design/explorer-review/reference/light/40-layout-direction.jpg)](../../../design/explorer-review/reference/light/40-layout-direction.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
