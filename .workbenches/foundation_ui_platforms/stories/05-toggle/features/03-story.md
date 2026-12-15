# Toggle gallery example

## Context

The Kit gallery registers [ToggleStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L147) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit capture, light 80-toggle](../../../design/explorer-review/reference/light/80-toggle.jpg)

## Scenarios

```gherkin
Feature: Toggle gallery example

  Rule: Preview reads clear in the detail panel

    Scenario: Clear Preview and open the detail panel
      Given the gallery is showing Preview pressed
      When I clear Preview and open the detail panel
      Then Preview reads clear in the detail panel
```

## Verbs (actions)

I clear Preview and open the detail panel.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I clear Preview and open the detail panel, Preview reads clear in the detail panel.

## Invariants

Preview and detail read the same Preview value.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** starts with Preview pressed and Favorite off. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L71-L100)
- **Variants.** keep six independent values. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L103-L167)
- **Group.** joins Bold, Italic and Code. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L170-L187)
- **Single selection.** allows one or no choice in each group. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L190-L239)
- **Size.** starts at Medium. Compare XSmall, Small, Medium and Large without changing Preview. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L580-L610)
