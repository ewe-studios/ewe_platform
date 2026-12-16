# TitleBar — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use the title strip above the gallery. The Introduction content below the strip belongs to the selected page.

[Related Kit page](../../98-welcome/features/03-story.md) · [Page measurements](../../98-welcome/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![title bar in the Kit gallery, 01-introduction with light theme](../../../design/explorer-review/reference/light/01-introduction.jpg)

### Symbols in the example

The drawings below use a common preview size. The Kit image gives the final proportions.

| Symbol | Placement and state |
| --- | --- |
| <img src="../../../design/kit-icons/settings-2.svg" width="24" height="24" alt="settings-2"> | The settings menu uses two horizontal sliders. |
| <img src="../../../design/kit-icons/github.svg" width="24" height="24" alt="github"> | The repository link uses the solid Github silhouette. |
| <img src="../../../design/kit-icons/bell.svg" width="24" height="24" alt="bell"> | The notification action uses the bell at the right edge. |

<!-- shared-kit-end -->

## Context

Follow a visible example from the component explorer.

The Kit gallery has no dedicated TitleBar registration. Use the [gallery shell](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/title_bar.rs).

## Verbs (actions)

- Drag the empty title-bar space.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- The window moves and its title stays visible.

## Invariants

- Starting a window move preserves the title.

## Scenarios

```gherkin
Rule: The window moves and its title stays visible

  Scenario: The window moves and its title stays visible
    Given The Kit gallery shell displays a draggable title bar
    When I drag the empty title-bar space
    Then The window moves and its title stays visible
```

```gherkin
Rule: The window begins its close operation once

  Scenario: The window begins its close operation once
    Given The desktop gallery shell has a native close control
    When I activate Close once
    Then The window begins its close operation once
```

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).
