# Feature: Marker — Story

## Context

This example tracks the status text and busy state. Kit registers `MarkerStory` for this panel. Compare the spinner with the moving text highlight. Check the information symbol, centered notice, Retry and Open draft.

## Scenarios

```gherkin
Feature: Read a delivery status

  Rule: The caller supplies the adjacent action

    Scenario: B4 — I inspect the failed delivery notice
      Given the Alignment section contains a delivery failure
      When I inspect the failed delivery notice
      Then Retry appears beside the failure text

    Scenario: B5 — I inspect Delivered
      Given the Alignment section is open
      When I inspect Delivered
      Then the status sits at the trailing edge
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I inspect the failed delivery notice | Retry appears beside the failure text |
| B5 | I inspect Delivered | the status sits at the trailing edge |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. The caller supplies the adjacent action.

## Invariants

I1. Loading decoration never replaces the message.
I2. Repeating an observation leaves the status text and busy state unchanged.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Alignment and Status | Info leads the centered encryption notice. Green CircleCheck leads Online. A small Spinner precedes Alice is typing…. Bell leads Unread notifications. Red Info leads the failure. |
| With icon and Loading styles | Info leads Conversation details updated. Star leads Pinned for your team. No icon is required has none. Loading messages… spins. Thinking shimmers. Info remains before 正在探索 4 个文件…. |
| Separator and Border | Star leads Pinned messages between lines. Info leads 3 unread messages above the border. |
| Links and buttons and Custom style | Info leads the documentation link. Star leads the saved draft before Open draft. Pinned message uses Star in the accent foreground. |

### Light · Variants, Alignment, Status, With icon, Loading styles

[![Light · Variants, Alignment, Status, With icon, Loading styles](../../../design/explorer-review/reference/light/44-marker.jpg)](../../../design/explorer-review/reference/light/44-marker.jpg)

<!-- end Kit sections -->

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/06-visuals.md#marker) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and signed Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 Variants | Compare the plain notice, Earlier messages and Unread messages. Only the last has a bottom edge. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L61-L78) |
| 02 Alignment | Read the centered failure notice. Retry stays beside it and Delivered sits at the end. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L81-L118) |
| 03 Status | Compare Online, typing, unread and failure notices. Each retains its own status text. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L121-L149) |
| 04 With icon | Compare the update and pinned notices with the plain notice. Only the first two include symbols. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L152-L169) |
| 05 Loading styles | Compare spinner and moving highlight examples. The information symbol stays visible with its highlighted text. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L172-L214) |
| 06 Shimmer settings | Run the single highlight. It stops after one sweep. The disabled example remains still. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L217-L268) |
| 07 Separator | Read Today and Pinned messages. Divider lines separate the labels from adjacent content. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L271-L289) |
| 08 Border | Inspect the notices with bottom edges. The first identifies three unread messages. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L292-L310) |
| 09 Links and buttons | Find the documentation link and the saved draft. Open draft appears beside the draft message. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L313-L341) |
| 10 Custom style | Inspect Pinned message. A star appears inside the rounded notice. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L344-L356) |

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Section measurements and limits](../checks/04-acceptance/visuals.md) · [Light Kit image](../../../design/explorer-review/reference/light/44-marker.jpg)

Run all 13 [gallery cases](../checks/04-acceptance/gallery.feature) in both modes.
Compare ten sections and 34 rows. Keep Retry with the failed send only.
The Status failure has no action. Neither button has a Kit callback.
The loading examples appear together. Exclude Project files, Start loading and reset controls from detail.
