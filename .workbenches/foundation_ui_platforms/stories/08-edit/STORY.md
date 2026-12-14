# Recover a message

I retry an attachment without losing my message.

## Components and Base

[Component and Base catalog](catalog.md) · [All stories](../../catalog.md)

- Component modules include `touch_selection`, `attachment`, `bubble`, `clipboard`, `diff`, `highlighter`, `history`, `message`, `message_scroller`.
- Base modules include `history`, `selectable_text`, `text_boundary`, `text_selection`, `touch_selection`, `undo_history`.

## What I do

1. I write a message and its attachment fails.
2. I retry the attachment.
3. I see one attached file.

## What matters

My draft remains unchanged.
The removed file stays absent.

[Goal](../../GOAL.md) · [Examples](features/01-outcome.md) · [Technical plan](plans/01-outcome.md)

[Host evidence](evidence.md)
