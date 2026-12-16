# Rating gallery example

## Context

The Kit gallery registers [RatingStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L122) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Rating gallery example

  Rule: The example still displays two stars

    Scenario: Click its fourth star
      Given the read-only example displays two stars
      When I click its fourth star
      Then the example still displays two stars
```

## Verbs (actions)

I click its fourth star.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I click its fourth star, the example still displays two stars.

## Invariants

Read-only input preserves the rating.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default | Three yellow StarFill symbols precede two Star outlines. Hover colors the stars through the pointer. A click changes the filled count. |
| Disabled and Color | Disabled keeps two green StarFill symbols out of five. Color follows changes in Default. A choice in Color changes only that row. The remaining stars use Star outlines. |

### Light · Default, Disabled, Color

[![Light · Default, Disabled, Color](../../../design/explorer-review/reference/light/56-rating.jpg)](../../../design/explorer-review/reference/light/56-rating.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** Select the fourth star. Confirm four selected stars and the reported value. [rating_story.rs:64](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L64-L83)
- **Disabled.** Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [rating_story.rs:86](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L86-L93)
- **Color.** Compare the color treatment with the default. Change Default and check both rows. Then change Color and check that Default keeps its rating. [rating_story.rs:96](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L96-L102)
