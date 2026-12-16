# Progress — Gallery acceptance

## Context

Kit registers `ProgressStory` for this example. See the [source record](../research/01-source.md).

The bar and circle share the value and loading state. The gallery offers no cancellation action.

## Scenarios

```gherkin
Feature: Compare upload and analysis progress

  Rule: The bar and circle share the value and loading state. The gallery offers no cancellation action

    Scenario: B3 — I press Play
      Given Loading is off and Value shows 75%
      When I press Play
      Then Both indicators restart at zero and advance in two percentage point steps to 100%

    Scenario: B4 — I enable Loading
      Given The two indicators show 25%
      When I enable Loading
      Then Both indicators animate and the status labels read “Calculating…” and “Preparing analysis…”
```

## Scope

Use the [full gallery scenarios](../checks/04-acceptance/gallery.feature) for the remaining sections, values and interactions.

## Invariants

The bar and circle share the value and loading state. The gallery offers no cancellation action.

## Kit sections and images

[Page and toolbar](../checks/04-acceptance/visuals.md#page-and-toolbar) · [Upload](../checks/04-acceptance/visuals.md#upload) · [Circular](../checks/04-acceptance/visuals.md#circular)

Open at Medium and 25% with Loading off. Use all fourteen gallery cases in both modes.
The two scenarios above summarize Play and Loading.

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Header | Play appears after Options as an outlined triangle. Activate it to reset progress to zero and advance to 100 percent. Check marks the matching Value preset and the enabled Loading option. |
| Upload and Circular | The bar and ring display the same percentage. Loading hides the center number. Upload keeps the percentage and transfer amount. |

### Light · Upload, Circular

[![Light · Upload, Circular](../../../design/explorer-review/reference/light/53-progress.jpg)](../../../design/explorer-review/reference/light/53-progress.jpg)

<!-- end Kit sections -->

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Upload | The bar tracks the reported upload value. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L150-L194) |
| Circular | The circle exposes the same percentage as the bar. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L195-L239) |
| Toolbar and catalog | Play advances the value without changing the selected size. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L44-L149) |
