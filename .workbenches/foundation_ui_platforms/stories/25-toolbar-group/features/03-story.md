# Toolbar Group gallery example

## Context

The [ToolbarStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L148) panel contains the shared ToolbarGroup example. ToolbarGroup has no dedicated Kit panel.

[Source evidence](../research/01-source.md)

[Kit capture, light 81-toolbar](../../../design/explorer-review/reference/light/81-toolbar.jpg)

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
