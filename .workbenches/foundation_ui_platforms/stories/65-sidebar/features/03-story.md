# Sidebar — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [SidebarStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L133). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L433).

## Verbs (actions)

- Choose a nested item.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- The breadcrumb shows the chosen parent and child.

## Invariants

- The selected route retains its identity after a sidebar placement change.

## Scenarios

```gherkin
Rule: The breadcrumb shows the chosen parent and child

  Scenario: The breadcrumb shows the chosen parent and child
    Given The Offcanvas sidebar is open and a nested item is visible
    When I choose a nested item
    Then The breadcrumb shows the chosen parent and child
```

```gherkin
Rule: The same primary destination is selected after reopening

  Scenario: The same primary destination is selected after reopening
    Given The sidebar is collapsed with Icon selected
    When I open it with the toggle
    Then The same primary destination is selected after reopening
```

## Gallery acceptance checks

- **Sidebar options**. Compare the three collapse modes and the placement, opening and children options below. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- **Navigation content**. Check the named route and project actions below. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L151)
- **Icon mode**. Collapse to an icon rail. Its destination stays reachable. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- **Offcanvas mode**. Collapse off screen. The toggle restores the same destination. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- **Fixed mode**. Check that fixed mode keeps the sidebar visible. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- **Right side**. Place the sidebar on the right and check that the selected destination stays the same. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- **Click to open**. Activate a parent and check that its children open when the option is enabled. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- **Dynamic children**. Expand the generated children and check their labels and destinations. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- **Primary items**. Choose a primary item and check the breadcrumb updates. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L550)
- **Nested items**. Choose a nested item and check the breadcrumb shows its parent and child. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L550)
- **Generated child selection**. Select one generated child and check that its name appears in the breadcrumb. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L550)
- **Nested switch**. Toggle the nested switch and check its value without changing the active route. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L550)
- **New project**. Open New project and check that the name prompt appears. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L550)

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Reference image 66-sidebar](../../../design/explorer-review/reference/light/66-sidebar.jpg)
