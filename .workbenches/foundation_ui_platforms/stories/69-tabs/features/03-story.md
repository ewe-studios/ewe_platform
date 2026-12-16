# Tabs — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [TabsStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L142). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L154).

## Verbs (actions)

- Activate Documents. Compare the same position in all seven linked rows.
- Change size and maximum width. Toggle More menu through Options.
- Add, remove, drag and close dynamic tabs. Inspect folder and strip icons separately.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- The selected indicator moves to Documents.

## Invariants

- A rejected action preserves the shared position. An enabled Profile can set position one even in rows with disabled Profile.
- A shorter row has no active item when the shared position exceeds its last index.
- Dynamic Tabs keeps one or more tabs. Drag preserves identity. Close keeps the old position or the last remaining position.
- Only Add Tab allocates the next number. It selects and reveals the new tab.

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

[Measured section layout and manual checks](../checks/04-acceptance/visuals.md)

Run all 24 [gallery examples](../checks/04-acceptance/gallery.feature) locally and through the in-process server.
Compare all eight headings in order. Check 52 initial tabs across the eight strips.
Use XSmall, Small, Medium and Large in order. Medium starts checked.
The More menu lists the complete row in order. A check identifies its current item.
Dynamic Tabs and Filling Space never receive this menu.

- **Tabs**. Check the disabled Profile tab, the visible selection and More menu at a constrained width. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L208-L255)
- **Underline Tabs**. Select another tab and check that the underline follows it. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L258-L277)
- **Pill Tabs**. Compare the selected pill with the disabled Profile pill. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L280-L299)
- **Outline Tabs**. Compare outlines and the selected state. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L302-L321)
- **Segmented Tabs**. Activate a segment and verify its selection appearance. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L324-L339)
- **Folder Tabs**. Use a folder tab action separately from selecting its label. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L342-L390)
- **Dynamic Tabs**. Add and remove a tab. Check the resulting order and active tab after each action. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L393-L466)
- **Filling Space**. Compare the flexible About and Profile widths with the space available. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L469-L484)

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Tabs | ArrowLeft and ArrowRight precede Account. Inbox and Ellipsis follow License. Underline Tabs, Pill Tabs and Outline Tabs use text labels. |
| Segmented Tabs | Bot, Calendar and Map occupy the first three positions before Appearance, Settings, About and License. |
| Folder Tabs | Close follows each label. Plus follows the last folder tab. Scroll to inspect the end of the strip. |
| Dynamic Tabs | BookOpen precedes each tab name. Close follows each name. Check that both symbols stay with the name after reordering. Add Tab and Remove Last use text. |

### Light · Tabs, Underline Tabs, Pill Tabs, Outline Tabs, Segmented Tabs, Folder Tabs, Dynamic Tabs, Filling Space (heading)

[![Light · Tabs, Underline Tabs, Pill Tabs, Outline Tabs, Segmented Tabs, Folder Tabs, Dynamic Tabs, Filling Space (heading)](../../../design/explorer-review/reference/light/75-tabs.jpg)](../../../design/explorer-review/reference/light/75-tabs.jpg)

### Light · Tabs (continued), Underline Tabs, Pill Tabs, Outline Tabs, Segmented Tabs, Folder Tabs, Dynamic Tabs, Filling Space

[![Light · Tabs (continued), Underline Tabs, Pill Tabs, Outline Tabs, Segmented Tabs, Folder Tabs, Dynamic Tabs, Filling Space](../../../design/explorer-review/reference/light/75-tabs-page2.jpg)](../../../design/explorer-review/reference/light/75-tabs-page2.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
