# Empty — Gallery acceptance

## Context

Kit registers `EmptyStory` for this component. Use Search as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

No projects found appears for my query. I choose Clear search after a search with no matches. Check that the query clears and the example returns to its reset state.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I choose Clear search after a search with no matches. The query clears and the example returns to its reset state.
- L2. When I choose Clear search with no matching rows, Design system, Website and Mobile app return in order.

## Invariants

- I1. An empty result cannot retain a selected project.

## Scenarios

```gherkin
Feature: Empty — Gallery acceptance
  Rule: An empty result cannot retain a selected project
    Scenario: Recover from an empty search
      Given No projects found appears for my query
      When I choose Clear search after a search with no matches
      Then the query clears and the example returns to its reset state

    Scenario: The search has no results
      Given the search has no results
      When I choose Clear search with no matching rows
      Then Design system, Website and Mobile app return in order
```

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default, Outline and Background | Folder marks the project state. HardDrive marks cloud storage. Bell marks notifications. RotateCw precedes Refresh. |
| Additional examples after scrolling | Plus belongs on the avatar group action. Search leads the search fields. Keep Folder in the search example and Inbox in Constrained layout. |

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
