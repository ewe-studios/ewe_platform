# EditorDiff · Base behavior

## Context

The headless contract lets a caller compare original and modified lines without losing alignment. The reference composes two Editor controls. The comparison behavior has a story-level source entry.

<!-- story-kit-preview-start -->
[![Light theme. Options, Original and Modified editor_preview.rs with center-facing gutters](../../../design/explorer-review/reference/light/27-editor-diff.jpg)](../../../design/explorer-review/reference/light/27-editor-diff.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: EditorDiff Base behavior

  Rule: The user can synchronize vertical scroll

    Scenario: Synchronize vertical scroll
      Given the original and modified editors have vertical offset zero
      When I set Original to a vertical offset of 200 pixels
      Then Modified also has a vertical offset of 200 pixels

  Rule: Source text stays read-only

    Scenario Outline: Protect the progress number
      Given Original shows 72 and Modified shows 84 on line 10
      When I replace the number in <pane> with x
      Then both complete documents retain all 64 lines and the same four differences

      Examples:
        | pane |
        | Original |
        | Modified |

    Scenario: Return from Modified
      Given both panes have moved down 200 pixels and Modified has a horizontal offset
      When I scroll Modified up 200 pixels
      Then both panes return to line 1 with their own horizontal positions
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Synchronize vertical scroll | Modified also has a vertical offset of 200 pixels. |

## Scope

Own the state and emitted effects needed to synchronize vertical scroll. The themed component owns drawing and focus appearance.

## Laws

L1. A vertical scroll change is reflected in the paired editor.

## Invariants

I1. The two source buffers remain distinct.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
