# Table gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/table_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/74-table.jpg)

Use [the section measurements](visuals.md) for the light comparison.
Run the Table acceptance module in local and in-process server modes.
Record each failure and each check that needs visual inspection. No dark Table capture exists in the reference set.

## Desktop observations

The proposed driver uses named targets. For example, table-default-row-4-method identifies the fourth payment cell.
A suffix of -text identifies the text bounds inside a cell. A suffix of -tag identifies the status outline.
The driver checks named rectangles within one logical pixel at the reference viewport.
It checks the requested invoice widths in a separate scenario.
Missing targets leave the corresponding result open. Record the actual target and measurement before claiming a match.
Use [the manual checks](visuals.md#manual-evidence-still-required) for details outside these observations.
