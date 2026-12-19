# Kbd behavior

## Context

The base control specifies the Kbd result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![Light theme. Default, Outlined, Label](../../../design/explorer-review/reference/light/38-kbd.jpg)](../../../design/explorer-review/reference/light/38-kbd.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Kbd behavior

  Rule: Each hint names its own key and retains its modifier where supplied

    Scenario: Obtain their display text
      Given the available hints describe minus, plus and Escape
      When I obtain their display text
      Then each hint names its own key and retains its modifier where supplied
```

## Verbs (actions)

I obtain their display text.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I obtain their display text, each hint names its own key and retains its modifier where supplied.

## Invariants

Formatting preserves each supplied modifier and key.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).

## Formatting examples

Read the complete key names in source order. A chord combines a key with its modifiers.

| Host | Eight formatted hints |
| --- | --- |
| Mac | ⇧⌘P, ⌃⌘T, ⌘-, ⌘+, ⎋, ⌫, /, ⏎ |
| Windows and Linux | Shift+Win+P, Ctrl+Win+T, Win+-, Win++, Esc, Backspace, /, Enter |

Read Esc, ⌘1–9, ↑↓ and Enter / Tab as literal text on all hosts.
Reject a lost modifier, a changed dash or a split choice. Formatting never invokes a command.
