# DescriptionList · Gallery story

## Context

The Kit registers [DescriptionListStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L88) for DescriptionList. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: DescriptionList Gallery story

  Rule: The user can compare layout options

    Scenario: Compare layout options
      Given the description list shows a Markdown value and a separator
      When I change the column layout
      Then the value remains beside its label in reading order and the separator starts a new row
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare layout options | The value remains beside its label in reading order and the separator starts a new row. |

## Scope

Own the example setup and observation needed to compare layout options. The base and themed features own reusable behavior.

## Laws

L1. Changing appearance preserves the reading order.

## Invariants

I1. A separator remains distinct from term-value entries.

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Reference behavior.** Open. The toolbar changes size, vertical layout, and borders. Exercise the applicable controls and assert the described result. [description_list_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L133)
- **Reference behavior.** Open. The list uses three columns with data-driven Markdown labels, values, spans, and separators. Exercise the applicable controls and assert the described result. [description_list_story.rs:146](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L146)
- **Vertical layout.** Open. Apply this option and compare layout and accessible label/value order. [description_list_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L133)
- **Bordered layout.** Open. Apply this option and compare layout and accessible label/value order. [description_list_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L133)
- **Size change.** Open. Apply this option and compare layout and accessible label/value order. [description_list_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L133)
- **Markdown labels.** Open. Verify this data-driven entry renders in the correct place. [description_list_story.rs:146](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L146)
- **Markdown values.** Open. Verify this data-driven entry renders in the correct place. [description_list_story.rs:146](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L146)
- **Column spans.** Open. Verify this data-driven entry renders in the correct place. [description_list_story.rs:146](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L146)
- **Separators.** Open. Verify this data-driven entry renders in the correct place. [description_list_story.rs:146](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L146)
- **Panel controls.** Open. Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L107)
