# Toolbar gallery example

## Context

The Kit gallery registers [ToolbarStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L148) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit capture, light 81-toolbar](../../../design/explorer-review/reference/light/81-toolbar.jpg)

## Scenarios

```gherkin
Feature: Toolbar gallery example

  Rule: Bold stays pressed and the Market trigger shows the chosen value

    Scenario: Choose a market with Bold pressed
      Given Bold is pressed and the Market list is open
      When I choose a market
      Then Bold stays pressed and the Market trigger shows the chosen value
```

## Verbs (actions)

I choose a market.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I choose a market, Bold stays pressed and the Market trigger shows the chosen value.

## Invariants

Selecting a market preserves the Bold state.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** Confirm New and Save appear in Document. Toggle Bold and verify its pressed state. [toolbar_story.rs:161](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L161-L250)
- **Mixed controls.** Choose a Market value. Confirm the trigger reports it and Order status keeps its value. [toolbar_story.rs:253](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L253-L295)
