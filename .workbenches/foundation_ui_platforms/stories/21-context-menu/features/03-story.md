# Context Menu gallery example

<!-- shared-kit-start -->
## Kit reference for this shared example

Open the context menu with a secondary click. The resting page shows its trigger only.

[Related Kit page](../../19-menu/features/03-story.md) · [Page measurements](../../19-menu/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![context menu in the Kit gallery, 43-menu with light theme](../../../design/explorer-review/reference/light/43-menu.jpg)

### Symbols by state

Checked rows use [Check](../../../design/kit-icons/check.svg). External destinations can show [ExternalLink](../../../design/kit-icons/external-link.svg).
Use [ChevronRight](../../../design/kit-icons/chevron-right.svg) for submenus in left-to-right layouts and [ChevronLeft](../../../design/kit-icons/chevron-left.svg) in right-to-left layouts.

Kit source under `crates/component/src` — `menu/popup_menu.rs`.

### Right-click regions

Use the [three region menus and their results](../../19-menu/features/03-story.md#context-menu).
The first region contains two lines. Both lines and the space between them open the same menu.
The two lower regions have separate borders and identical short menus.

[See the scenarios for Numbered context commands remain available in nested menus](#scenario-reference-1).

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="Check"> | Check | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/external-link.svg" width="24" height="24" alt="ExternalLink"> | ExternalLink | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-right.svg" width="24" height="24" alt="ChevronRight"> | ChevronRight | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-left.svg" width="24" height="24" alt="ChevronLeft"> | ChevronLeft | 24 × 24 | 2 |

</details>

<!-- shared-kit-end -->

## Context

The [MenuStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L109) panel contains the shared ContextMenu example. ContextMenu has no dedicated Kit panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

See the [related gallery story](../../19-menu/STORY.md).

## Scenarios

```gherkin
Feature: Context Menu gallery example

  Rule: The area 1 menu closes and emits no action

    Scenario: Dismiss the area 1 menu
      Given the context menu for area 1 is open
      When I press Escape
      Then the area 1 menu closes and emits no action
```

<a id="scenario-reference-1"></a>

### Kit reference – Numbered context commands remain available in nested menus

```gherkin
Rule: Numbered context commands remain available in nested menus
Scenario: Use the deepest numbered command
  Given I open Settings, More, Even More and Deepest from the first region
  When I choose Leaf 2
  Then the result reads "You have clicked info: 2"
  And neither lower region offers Settings
```

## Verbs (actions)

I press Escape.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I press Escape, the area 1 menu closes and emits no action.

## Invariants

Dismissal leaves the target without an action result.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).
