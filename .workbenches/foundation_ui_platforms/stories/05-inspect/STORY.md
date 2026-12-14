# Find a row in a long list

I can leave a row and find it again in a long collection.

## Components and Base

[Component and Base catalog](catalog.md) · [All stories](../../catalog.md)

- Component modules include `index_path`, `virtual_list`, `empty`, `list`, `pagination`, `scroll`, `table`, `tree`.
- Base modules include `auto_scroll`, `index_path`, `list_settings`, `overscroll`, `pagination`, `scroll_bounce`, `scrollable_mask`, `scrollbar`, `table`, `tree`, `virtual_list`.

## What I do

1. I select row 50 in a long list.
2. I scroll to the top and return to the selection.
3. Row 50 is selected.

## What matters

My next move goes to row 51.
I see an empty message and no selection.

[Goal](../../GOAL.md) · [Examples](features/01-outcome.md) · [Technical plan](plans/01-outcome.md)

[Host evidence](evidence.md)
