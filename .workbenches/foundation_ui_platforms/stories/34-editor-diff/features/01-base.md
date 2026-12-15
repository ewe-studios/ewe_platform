# EditorDiff · Base behavior

## Context

The headless contract lets a caller compare original and modified lines without losing alignment. The reference composes two Editor controls. The comparison behavior has a story-level source entry.

## Scenarios

```gherkin
Feature: EditorDiff Base behavior

  Rule: The user can synchronize vertical scroll

    Scenario: Synchronize vertical scroll
      Given the original and modified editors have vertical offset zero
      When I set Original to a vertical offset of 200 pixels
      Then Modified also has a vertical offset of 200 pixels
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
