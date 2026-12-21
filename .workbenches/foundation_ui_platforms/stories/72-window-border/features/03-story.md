# WindowBorder — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

The outer window belongs to the desktop host. A client image alone cannot establish the outer resize area.

[Related Kit page](../../98-welcome/features/03-story.md) · [Page measurements](../../98-welcome/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

### Frame dimensions by host

Kit gives a client-drawn frame a one-pixel border on each free edge.
On Linux the default outer shadow space measures 20 pixels per free edge. Other hosts use zero shadow space.
A system-drawn frame receives no extra Kit border inset.
The default resize region extends four pixels on each side of the visible frame edge.
Use the corner direction when the pointer lies in two adjacent free resize regions.

A tiled edge has no outer inset. Both corners that touch it become square.
Free corners keep the theme radius. A zero theme radius leaves all corners square.

[See the scenarios for Left tiling changes one side of the Linux window](#scenario-reference-1).

<!-- shared-kit-end -->

## Context

Follow a visible example from the component explorer.

The Kit gallery has no dedicated WindowBorder registration. Use the [shared desktop window frame](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/window_border.rs).

## Verbs (actions)

- Tile the left edge.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- The tiled edge loses its outer inset.

## Invariants

- A tiled edge has no outer inset.

## Scenarios

```gherkin
Rule: The tiled edge loses its outer inset

  Scenario: The tiled edge loses its outer inset
    Given The desktop host uses a window border with an untiled left edge
    When I tile the left edge
    Then The tiled edge loses its outer inset
```

```gherkin
Rule: Width increases and height stays fixed

  Scenario: Width increases and height stays fixed
    Given A supported desktop window has a free right edge
    When I drag the right edge to the right
    Then Width increases and height stays fixed
```

<a id="scenario-reference-1"></a>

### Kit reference – Left tiling changes one side of the Linux window

```gherkin
Rule: Left tiling changes one side of the Linux window
Scenario: Tile only the left side on Linux
  Given the application draws its own border with rounded free corners
  When I tile the left edge
  Then the left shadow space disappears
  And both left corners become square
  And the free right corners retain the theme radius
```

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).
