# Textarea · Base behavior

## Context

The headless contract lets a caller write multiple lines or send a chat draft. The base reference defines behavior before the themed component presents it.

<!-- story-kit-preview-start -->
[![Light theme. Textarea, No Wrap, Auto Grow, Spell Check, Auto Grow with No Wrap (heading)](../../../design/explorer-review/reference/light/77-textarea.jpg)](../../../design/explorer-review/reference/light/77-textarea.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Textarea Base behavior

  Rule: The user can insert a line break

    Scenario: Insert a line break
      Given the draft contains First Second and I select the space
      When I press Enter
      Then First and Second appear on separate lines
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Insert a line break | First and Second appear on separate lines. |

## Scope

Own the state and emitted effects needed to insert a line break. The themed component owns drawing and focus appearance.

## Laws

L1. Ordinary Enter inserts one line break at the caret.

## Invariants

I1. Each example has its own draft.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).


L2. Enter submits only a nonblank chat draft. Shift+Enter adds a newline.
L3. Replace Text changes the selection. Insert Text uses the caret.
L4. Deleting a selected reference removes its entire span. Undo restores the reference and its range.

Check the [editing and submission examples](03-story.md#scenarios).
