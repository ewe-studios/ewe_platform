# Empty — Gallery acceptance

## Context

Kit registers EmptyStory. Compare all nine sections in Local and signed Server modes.

## Actions

Choose Clear search. Choose Import sample.

## Scope

Use the [18 gallery cases](../checks/04-acceptance/gallery.feature) for exact text and actions.

## Laws

- L1. Default, Search and Custom content keep separate values.

## Invariants

- I1. A search never changes the project in Default.

## Scenarios

```gherkin
Feature: Empty — Gallery acceptance
  Rule: Each example keeps its own state
    Scenario: Restore results
      Given I open Empty with Archive in Search
      When I choose Clear search
      Then Design system, Website and Mobile app return in order with focus in Search projects…

    Scenario: Keep the query
      Given I open Empty with Archive in Search
      When I choose Import sample
      Then Default says Starter project and Search still contains Archive
```

## Kit sections and images

[Section measurements and visual checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default, Outline and Background | Folder marks the project state. HardDrive marks cloud storage. Bell marks notifications. RotateCw precedes Refresh. |
| Additional examples after scrolling | Plus belongs on the avatar group action. Search leads the search fields. Show Folder on matching rows only and Inbox in Constrained layout. |

### Light · Default, Outline, Background, Avatar heading and description

[![Light · Default, Outline, Background, Avatar heading and description](../../../design/explorer-review/reference/light/29-empty.jpg)](../../../design/explorer-review/reference/light/29-empty.jpg)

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
| Default | Reset example restores the initial actions. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L91-L172) |
| Outline | Upload files opens from the dashed panel. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L175-L209) |
| Background | Refresh remains readable against the background. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L212-L243) |
| Avatar | Leave a message opens Message Alex. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L246-L280) |
| Avatar group | Invite members opens the invitation dialog. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L283-L319) |
| Search | Clear search restores results. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L322-L377) |
| Custom content | The embedded input accepts text. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L380-L415) |
| Constrained layout | Long text wraps without covering the action. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L418-L457) |
| Minimal | Missing media leaves no empty icon. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs#L460-L471) |
