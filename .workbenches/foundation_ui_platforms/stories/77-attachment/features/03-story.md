# Attachment — Gallery acceptance

## Context

Kit registers `AttachmentStory` for this component. Use Composer as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

Photo.png is retrying in Composer after a network error. I remove it before completion. Check that the file leaves the draft and the text stays editable.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I remove it before completion. The file leaves the draft and the text stays editable.
- L2. When the removed file reports success late, the file stays absent and no success announcement occurs.

## Invariants

- I1. A late result cannot restore a removed file.

## Scenarios

```gherkin
Feature: Attachment — Gallery acceptance
  Rule: A late result cannot restore a removed file
    Scenario: Remove a failed upload safely
      Given photo.png is retrying in Composer after a network error
      When I remove it before completion
      Then the file leaves the draft and the text stays editable

    Scenario: I remove the file during retry
      Given I remove the file during retry
      When the removed file reports success late
      Then the file stays absent and no success announcement occurs
```

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[dark 05-attachment](../../../design/explorer-review/reference/dark/05-attachment.jpg) · [light 05-attachment-page2](../../../design/explorer-review/reference/light/05-attachment-page2.jpg) · [light 05-attachment](../../../design/explorer-review/reference/light/05-attachment.jpg)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Composer | A failed photo offers Retry while a rejected one only offers removal. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L84-L145) |
| Lifecycle | A retry keeps one file entry. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L148-L199) |
| Preview card | Open targets the file in the preview. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L202-L232) |
| Sizes | The same filename remains identifiable at each size. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L235-L257) |
| Custom style | The styled tile preserves its file state. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L260-L298) |
| Panel-level audit | Check the initial state after resetting the panel. I selected two words in the input by touch. I choose Copy. The clipboard receives the final two words once. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs) |
