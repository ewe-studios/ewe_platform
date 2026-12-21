# Plan for Kbd behavior

The original plan records approval on 15 December 2026. The revised checks await review. Product work remains paused.

## Implementation

- Set up the fixture so the available hints describe minus, plus and Escape.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that each hint names its own key and retains its modifier where supplied.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that each hint names its own key and retains its modifier where supplied.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Formatting examples

Read the complete key names in source order. A chord combines a key with its modifiers.

| Host | Eight formatted hints |
| --- | --- |
| Mac | ⇧⌘P, ⌃⌘T, ⌘-, ⌘+, ⎋, ⌫, /, ⏎ |
| Windows and Linux | Shift+Win+P, Ctrl+Win+T, Win+-, Win++, Esc, Backspace, /, Enter |

Read Esc, ⌘1–9, ↑↓ and Enter / Tab as literal text on all hosts.
Reject a lost modifier, a changed dash or a split choice. Formatting never invokes a command.
