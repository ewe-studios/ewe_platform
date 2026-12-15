# Diff — Gallery acceptance

## Context

Kit registers `DiffStory` for this component. Use Unified and Split as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

I selected lines after jumping to the second change. I copy the selection. Check that the copied text matches those source lines without gutter numbers.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I copy the selection. The copied text matches those source lines without gutter numbers.
- L2. When I load an unchanged file, Previous change and Next change are both disabled.

## Invariants

- I1. The current range belongs to the displayed file.

## Scenarios

```gherkin
Feature: Diff — Gallery acceptance
  Rule: The current range belongs to the displayed file
    Scenario: Find the next change
      Given I selected lines after jumping to the second change
      When I copy the selection
      Then the copied text matches those source lines without gutter numbers

    Scenario: The first file has changes
      Given the first file has changes
      When I load an unchanged file
      Then Previous change and Next change are both disabled
```

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 24-diff](../../../design/explorer-review/reference/light/24-diff.jpg)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Reference behavior. Samples | The sample list exposes eleven file cases. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Reference behavior. Controls | Navigation and search retain the active file. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L216) |
| Reference behavior. Options | Display options leave source text intact. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Pull request. | Changed ranges follow the pull request order. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Added file. | Added lines appear on the new side. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Deleted file. | Deleted lines appear on the original side. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Unicode. | Non-English characters survive copying. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Long lines. | The end of a long line remains reachable. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Large file. | Jumping reaches a late change without losing alignment. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Renamed file. | Old and new file names remain distinct. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Missing final newline. | The missing newline marker stays separate from the source. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| File mode. | The changed mode appears in the header. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Merge conflict. | Conflicting alternatives remain distinct. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Source file. | An unchanged source disables both change commands. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Unified. | Both sides share a single ordered view. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L216) |
| Split. | Corresponding lines align across columns. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L216) |
| Previous change. | The earlier change becomes current. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L216) |
| Next change. | The following change becomes current. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L216) |
| Search. | The matching text becomes visible. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L216) |
| Context. | The selected number of surrounding lines appears. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Expand or collapse. | Hidden context expands and collapses without changing edits. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Word highlight. | Only edited words carry emphasis. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Character highlight. | The edited characters carry emphasis. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Whole-line highlight. | The whole changed line carries emphasis. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Hunk separator. | A separator distinguishes adjacent change groups. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Change indicator. | The indicator identifies additions and deletions. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Tint. | The background changes without changing source text. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Emphasis. | The selected intensity changes only the visual contrast. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Wrap. | Long text wraps without inserting source line breaks. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Panel-level audit | Check the initial state after resetting the panel. I selected two words in the input by touch. I choose Copy. The clipboard receives the final two words once. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs) |
