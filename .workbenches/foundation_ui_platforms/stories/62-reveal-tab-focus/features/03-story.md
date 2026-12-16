# RevealTabFocus — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [RevealTabFocusStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L124). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/reveal_tab_focus_story.rs#L65).

## Verbs (actions)

- Press Shift+Tab.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- Field 9 receives focus and appears in the inner viewport.

## Invariants

- Revealing a field preserves keyboard focus on that field.

## Scenarios

```gherkin
Rule: Field 9 receives focus and appears in the inner viewport

  Scenario: Field 9 receives focus and appears in the inner viewport
    Given Field 10 has focus inside Nested scroll areas
    When I press Shift+Tab
    Then Field 9 receives focus and appears in the inner viewport
```

```gherkin
Rule: Focus reaches Field 11 and the outer viewport exposes it

  Scenario: Focus reaches Field 11 and the outer viewport exposes it
    Given Field 10 has focus and Field 11 is below the outer viewport
    When I press Tab
    Then Focus reaches Field 11 and the outer viewport exposes it
```

## Gallery acceptance checks

- **Nested scroll areas**. Traverse Fields 1 through 14 forward and backward. Each field is visible when focused, including Fields 5 through 10 inside the nested form. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/reveal_tab_focus_story.rs#L67-L101)

[Section measurements and negative checks](../checks/04-acceptance/visuals.md)

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Nested scroll areas | Numbered labels and inputs identify the focus targets. No dedicated focus icon appears. |

### Light · Nested scroll areas

[![Light · Nested scroll areas](../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)](../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
