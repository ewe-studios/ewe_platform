# Toolbar Group gallery example

<!-- shared-kit-start -->
## Kit reference for this shared example

Group New and Save before the vertical divider. Undo and Redo form a second group after the divider.

[Related Kit page](../../24-toolbar/features/03-story.md) · [Page measurements](../../24-toolbar/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![toolbar group in the Kit gallery, 81-toolbar with light theme](../../../design/explorer-review/reference/light/81-toolbar.jpg)

### Default toolbar from left to right

Use three vertical dividers, each 20 pixels tall. Keep four pixels between adjacent controls within each group.
Document has Plus with New, then a disk with Save.
History shows two icon buttons. Their hints read Undo and Redo.
Formatting has B, I and U. Only B starts active.
The final 160-pixel font field starts at Inter. Its choices are Inter, SF Pro, Helvetica and Georgia.

[See the scenarios for Formatting controls keep independent states](#scenario-reference-1).

The Mixed controls toolbar has its own search, market and order status controls.
Refresh and Configure columns sit at the far end after flexible space.
The toolbar example supplies no document effect for New, Save, Undo or Redo.

<!-- shared-kit-end -->

## Context

The [ToolbarStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L148) panel contains the shared ToolbarGroup example. ToolbarGroup has no dedicated Kit panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

See the [related gallery story](../../24-toolbar/STORY.md).

## Scenarios

```gherkin
Feature: Toolbar Group gallery example

  Rule: Italic remains pressed in Formatting

    Scenario: Clear Bold while Italic is pressed
      Given Bold and Italic are both pressed in Formatting
      When I clear Bold
      Then Italic remains pressed in Formatting
```

<a id="scenario-reference-1"></a>

### Kit reference – Formatting controls keep independent states

```gherkin
Rule: Formatting controls keep independent states
Scenario: Keep independent formatting choices
  Given B starts active and I and U start clear
  And I choose Georgia
  When I turn on U
  Then B and U show their active treatment
  And I stays clear
  And the font field still reads Georgia
```

## Verbs (actions)

I clear Bold.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I clear Bold, Italic remains pressed in Formatting.

## Invariants

Clearing Bold preserves Italic.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).
