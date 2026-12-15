# Tabs — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [TabsStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L142). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L154).

## Verbs (actions)

- Activate Documents.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- The selected indicator moves to Documents.

## Invariants

- One enabled tab stays selected throughout a rejected activation.

## Scenarios

```gherkin
Rule: The selected indicator moves to Documents

  Scenario: The selected indicator moves to Documents
    Given Account is selected in the Tabs example
    When I activate Documents
    Then The selected indicator moves to Documents
```

```gherkin
Rule: One tab appears after the existing tabs

  Scenario: One tab appears after the existing tabs
    Given The Dynamic Tabs section has several tabs
    When I choose Add Tab
    Then One tab appears after the existing tabs
```

## Gallery acceptance checks

- **Tabs**. Check the disabled Profile tab, the visible selection and More menu at a constrained width. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L208-L255)
- **Underline Tabs**. Select another tab and check that the underline follows it. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L258-L277)
- **Pill Tabs**. Compare the selected pill with the disabled Profile pill. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L280-L299)
- **Outline Tabs**. Compare outlines and the selected state. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L302-L321)
- **Segmented Tabs**. Activate a segment and verify its selection appearance. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L324-L339)
- **Folder Tabs**. Use a folder tab action separately from selecting its label. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L342-L390)
- **Dynamic Tabs**. Add and remove a tab. Check the resulting order and active tab after each action. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L393-L466)
- **Filling Space**. Compare the flexible About and Profile widths with the space available. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L469-L484)

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Reference image 75-tabs-page2](../../../design/explorer-review/reference/light/75-tabs-page2.jpg)
- [Reference image 75-tabs](../../../design/explorer-review/reference/light/75-tabs.jpg)
