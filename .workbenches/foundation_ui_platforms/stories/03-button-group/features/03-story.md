# Button Group gallery example

<!-- shared-kit-start -->
## Kit reference for this shared example

Use the joined buttons. Keep the outer corners and the shared inner edges distinct from the spaced actions.

[Related Kit page](../../02-button/features/03-story.md) · [Page measurements](../../02-button/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![Horizontal, vertical and selection groups in the second Button image](../../../design/explorer-review/reference/light/10-button-page2.jpg)

The first light and dark images show only the Horizontal group heading. Use them for the preceding sections.

![Button page above the joined controls, 10-button with light theme](../../../design/explorer-review/reference/light/10-button.jpg)

![Button page above the joined controls, 10-button with dark theme](../../../design/explorer-review/reference/dark/10-button.jpg)

### Joined controls on the second Button image

| Section | Frame rows | Order |
| --- | --- | --- |
| Horizontal group | 421–486 | One, Two, Three from left to right |
| Vertical group | 567–696 | One, Two, Three from top to bottom |
| Selection group | 796–861 | Disabled, Loading, Selected, Compact from left to right |

The first two groups share the Disabled and Selected settings. Loading leaves both groups available.
The last group controls the same four settings as Options. It starts with all four clear.
Shadow affects the theme. Multiple selection changes how many choices the last group can retain.

[See the scenarios for Button groups enforce their configured selection mode](#scenario-reference-1).

<!-- shared-kit-end -->

## Context

The [ButtonStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L76) panel contains the shared ButtonGroup example. ButtonGroup has no dedicated Kit panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

See the [related gallery story](../../02-button/STORY.md).

## Scenarios

```gherkin
Feature: Button Group gallery example

  Rule: Only the vertical Three control emits its action

    Scenario: Activate Three in the vertical group
      Given the Button panel shows horizontal and vertical groups
      When I activate Three in the vertical group
      Then only the vertical Three control emits its action
```

<a id="scenario-reference-1"></a>

### Kit reference – Button groups enforce their configured selection mode

```gherkin
Rule: Button groups enforce their configured selection mode
Scenario: Replace the previous choice
  Given Multiple selection is off
  And Compact is active in Selection group
  When I activate Selected
  Then only Selected stays active in the group
  And Options shows Selected checked and Compact clear

Scenario: Keep two choices
  Given Selected is active
  And Multiple selection is on
  When I activate Compact
  Then the group and Options both show Selected and Compact active
  And Disabled and Loading stay clear
```

## Verbs (actions)

I activate Three in the vertical group.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I activate Three in the vertical group, only the vertical Three control emits its action.

## Invariants

Each group's action target identifies its own child.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).
