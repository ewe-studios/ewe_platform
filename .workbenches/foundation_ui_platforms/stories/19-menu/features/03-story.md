# Menu gallery example

## Context

The Kit gallery registers [MenuStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L109) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit capture, light 43-menu](../../../design/explorer-review/reference/light/43-menu.jpg)

## Scenarios

```gherkin
Feature: Menu gallery example

  Rule: The action display identifies Rename and the menu closes

    Scenario: Choose Rename
      Given the menu sample has an enabled Rename row
      When I choose Rename
      Then the action display identifies Rename and the menu closes
```

## Verbs (actions)

I choose Rename.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I choose Rename, the action display identifies Rename and the menu closes.

## Invariants

The reported action identifies the chosen row.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Popup Menu.** Confirm Rename is actionable and Delete Permanently is disabled. [menu_story.rs:131](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L131-L292)
- **Context Menu.** Right-click ContextMenu area 1 and verify it opens that area’s menu. [menu_story.rs:295](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L295-L438)
- **Scrollable.** Move focus below the initial viewport and confirm the focused item becomes visible. [menu_story.rs:441](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L441-L515)
