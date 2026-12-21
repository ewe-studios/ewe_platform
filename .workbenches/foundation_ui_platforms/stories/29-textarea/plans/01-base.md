# Plan for Textarea · Base behavior

This revision awaits owner approval. Product work stays on hold. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the draft contains First Second and I select the space.
2. I press Enter.
3. Verify that First and Second appear on separate lines.

Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.

## Proposed work

1. Verify selection replacement and caret positions with mixed scripts.
2. Keep draft changes separate from chat submission. Check whitespace, Shift+Enter and one trimmed message.
3. Check token deletion, undo and saved ranges. Preserve the draft during image paste.
