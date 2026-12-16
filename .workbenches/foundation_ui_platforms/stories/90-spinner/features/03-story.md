# Spinner — Gallery acceptance

## Context

Kit registers `SpinnerStory` for this component. Use Icon and Easing as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

Default and Icon are visible. I compare Default with Icon during loading. Check that Default shows Loader and both Icon examples show LoaderCircle.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I compare Default with Icon during loading. Default shows Loader and both Icon examples show LoaderCircle.
- L2. When the animation repeats, the two circles keep their distinct colors.

## Invariants

- I1. The two Icon examples share one shape.

## Scenarios

```gherkin
Feature: Spinner — Gallery acceptance
  Rule: The two Icon examples share one shape
    Scenario: Recognize an ongoing task
      Given Default and Icon are visible
      When I compare Default with Icon during loading
      Then Default shows Loader and both Icon examples show LoaderCircle

    Scenario: Both Icon examples are rotating
      Given both Icon examples are rotating
      When the animation repeats
      Then the two circles keep their distinct colors
```

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default, Color and Custom size | Loader rotates as radial strokes. Color shows blue then green. Custom size uses a fixed 64-pixel Loader. |
| Icon and Easing | LoaderCircle forms a broken ring in foreground then cyan. Easing shows three Loader symbols with linear, bouncing ease-in-out and quintic ease-out motion. |

### Light · Default, Color, Custom size, Icon, Easing

[![Light · Default, Color, Custom size, Icon, Easing](../../../design/explorer-review/reference/light/70-spinner.jpg)](../../../design/explorer-review/reference/light/70-spinner.jpg)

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
| Default | Loading starts with one rotating symbol. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L64-L67) |
| Color | Color changes without changing the status. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L70-L74) |
| Custom size | The custom symbol uses its requested size. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L77-L80) |
| Icon | LoaderCircle replaces the default symbol. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L83-L96) |
| Easing | Changing easing preserves continuous rotation. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L99-L119) |
