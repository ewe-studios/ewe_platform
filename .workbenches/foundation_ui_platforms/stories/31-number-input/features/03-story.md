# NumberInput · Gallery story

## Context

The Kit registers [NumberInputStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L115) for NumberInput. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: NumberInput Gallery story

  Rule: The user can exercise the range example

    Scenario: Exercise the range example
      Given the Range field is at its upper bound of 10
      When I click its increment control
      Then the field stays at 10 and emits no value change
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Exercise the range example | The field stays at 10 and emits no value change. |

## Scope

Own the example setup and observation needed to exercise the range example. The base and themed features own reusable behavior.

## Laws

L1. A disabled increment does not make decrement unavailable.

## Invariants

I1. A rejected step emits no value change.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| All number fields | Minus sits to the left and Plus to the right of the centered number. Both fade in Disabled. At 10 in Range only Plus fades. |
| Suffix | An extra-small Info button sits immediately before Plus beside Unsized Integer. |

### Light · Default, Disabled, Suffix, Range, Number format, Custom style

[![Light · Default, Disabled, Suffix, Range, Number format, Custom style](../../../design/explorer-review/reference/light/49-numberinput.jpg)](../../../design/explorer-review/reference/light/49-numberinput.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Default.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [number_input_story.rs:214](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L214-L218)
- **Disabled.** Open. Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [number_input_story.rs:221](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L221-L229)
  - [ ] **Source settings.** Compare these details in the visual review.
- **Suffix.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [number_input_story.rs:232](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L232-L241)
  - [ ] **Source settings.** Compare these details in the visual review.
  - [x] **Suffix audit.** The reference Info control has no action. The Explorer displays help.
- **Range.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [number_input_story.rs:244](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L244-L248)
- **Number format.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [number_input_story.rs:251](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L251-L255)
- **Custom style.** Open. Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [number_input_story.rs:258](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L258-L268)
- **Panel audit.** Recorded as verified. Six fields cover the reference actions. The independent quantity preview retains the original Explorer example. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L206)
