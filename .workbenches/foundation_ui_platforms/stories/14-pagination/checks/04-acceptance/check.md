# Pagination gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/51-pagination.jpg)

Use the [section measurements and remaining manual checks](visuals.md).
Run the [live cases](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/pagination/spec.rs) in Local and signed Server modes.
Run the [selection and focus cases](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/pagination/navigation/spec.rs) in Local and in-process Server modes.
Record the first wrong value, item, position or count for each failure. Keep runtime results pending until execution.
The image digest alone cannot prove a match.

The live suite also covers the [Default gap menu](../../features/03-story.md#layout-and-state-checks).
The driver expects separate named headings, captions, controls, icons, size choices, menu items and page summaries.
These names describe the proposed observation contract. The current two-row example lacks that contract.
The menu uses the first omitted page and exclusive end in its name. The right gap at page five uses `pagination-default-ellipsis-7-10`.
