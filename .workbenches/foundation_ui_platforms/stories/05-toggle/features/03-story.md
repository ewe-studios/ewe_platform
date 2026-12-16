# Toggle gallery example

## Context

The Kit gallery registers [ToggleStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L147) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Toggle gallery example

  Rule: Preview becomes unpressed while Star keeps its state

    Scenario: Clear Preview
      Given the gallery is showing Preview pressed
      When I clear Preview
      Then Preview becomes unpressed while Star keeps its state
```

## Verbs (actions)

I clear Preview.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I clear Preview, Preview becomes unpressed while Star keeps its state.

## Invariants

Preview and detail read the same Preview value.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default | The selected Preview text sits before an unselected Star. Activating Star changes its pressed state independently of Preview. |
| Variants | Ghost and Outline each show Bell, Inbox and Check in that order. The six controls start clear. Press one and verify that only its selected treatment changes. |
| Group and Single selection | Bold, Italic and Code are text toggles. Week starts selected. The density choices start clear. |

### Light · Default, Variants, Group, Single selection

[![Light · Default, Variants, Group, Single selection](../../../design/explorer-review/reference/light/80-toggle.jpg)](../../../design/explorer-review/reference/light/80-toggle.jpg)

<!-- end Kit sections -->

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

## Layout and state checks

Follow the [section measurements](../checks/04-acceptance/visuals.md) and all [18 cases](../checks/04-acceptance/gallery.feature).
One Size menu controls all 17 choices. It starts at Medium.
The four sections contain 2, 6, 3 and 6 choices respectively.
Only Preview and Week start pressed. Changing size preserves all values.
Gallery navigation and reset belong to Explorer. Keep those checks separate from the Kit image comparison.
