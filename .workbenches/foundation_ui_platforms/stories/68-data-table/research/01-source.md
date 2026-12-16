# DataTable source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/table/data_table.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/05-collections.md#datatable).

The gallery registers [DataTableStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L86). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/data_table_story.rs#L1314).

## Questions and answers (Q&A)

- **What should the example show?** The target cell enters the viewport.
- **What else should the check observe?** Export the current data and compare the header and row values in the comma-separated values file.
- **What is the record status?** These source observations support proposed checks.

## Stock example

The delegate handles identifier sorting. Only Symbol, Chg, Chg% and Price expose sort marks.
The Price branch leaves the records in place. Symbol descending compares symbols.
The initial controls use 5000 records and no extra columns. Each extra column precedes Price.
The two group rows extend Shares & Rankings and Rankings.
The stock renderer prints two price decimals. The export uses three.
See the [measured reference sections](../checks/04-acceptance/visuals.md).

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/20-datatable.jpg)
- [Dark Kit capture](../../../design/explorer-review/reference/dark/20-datatable.jpg)
