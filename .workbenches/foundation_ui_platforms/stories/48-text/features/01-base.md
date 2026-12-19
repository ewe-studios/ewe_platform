# Text · Base behavior

## Context

The headless contract lets a caller read and copy rich text without changing characters. The base reference defines behavior before the themed component presents it.

<!-- story-kit-preview-start -->
[![text in the Kit gallery, 22-descriptionlist with light theme](../../../design/explorer-review/reference/light/22-descriptionlist.jpg)](../../../design/explorer-review/reference/light/22-descriptionlist.jpg)

Shared Kit page. The image shows the surrounding gallery context. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Text Base behavior

  Rule: The user can preserve document text and link target

    Scenario: Preserve document text and link target
      Given a Markdown document links notes{1}.txt to /files/notes
      When I read its parsed content
      Then the label contains the braces and the destination stays /files/notes
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Preserve document text and link target | The label contains the braces and the destination stays /files/notes. |

## Scope

Own the state and emitted effects needed to preserve document text and link target. The themed component owns drawing and focus appearance.

## Laws

L1. Parsing preserves literal braces in the visible link name.

## Invariants

I1. Display style does not change the link destination.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
