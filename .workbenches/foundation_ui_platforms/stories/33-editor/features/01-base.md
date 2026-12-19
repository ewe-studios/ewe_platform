# Editor · Base behavior

## Context

The headless contract lets a caller revise a document and recover the previous text. The base reference defines behavior before the themed component presents it.

<!-- story-kit-preview-start -->
[![Light theme. Code, Decorations, Completions and Options toolbar, Code example](../../../design/explorer-review/reference/light/28-editor.jpg)](../../../design/explorer-review/reference/light/28-editor.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Editor Base behavior

  Rule: The user can undo a text edit

    Scenario: Undo a text edit
      Given the latest edit changed print() to print(x)
      When I undo the edit
      Then the document contains print() again
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Undo a text edit | The editor restores print(). |

## Scope

Own the state and emitted effects needed to undo a text edit. The themed component owns drawing and focus appearance.

## Laws

L1. Undo restores the previous text state.

## Invariants

I1. Font changes add no text edit to undo history.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
