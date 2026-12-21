# DescriptionList gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs)

Compare the [measured sections](visuals.md) in Local and signed Server modes.
Check one summary with eight pairs and one empty separator.
Run the description_list desktop cases. Record visual checks separately.

- [View 1](../../../../design/explorer-review/reference/light/22-descriptionlist.jpg)

## Desktop verification on 21 December 2026

The macOS run uses revision `6a06b7a5a`, the Button platform text support from `c534b03e3` and the DescriptionList changes.
It uses the original sidebar. Each case starts a new headless desktop.

Before the correction, three cases failed in each mode.
The detail showed the file preview and Reset. Its frame started at x281. The sidebar selection had no status.

| Mode | Gallery cases | File preview workflows | Combobox opening |
| --- | ---: | ---: | ---: |
| Local | 20 passed | 4 passed | 1 passed |
| Signed Server | 20 passed | 4 passed | 1 passed |

Two additional route checks passed. One checks file order across layouts. One opens and closes each visual component.
One native check passed for default and custom link underlines. All 53 checks passed.
Strict Clippy passed for the desktop Explorer tests and native desktop language tests.

The [gallery cases](../../features/03-story.md#scenarios) check eight pairs, three paragraphs, six bold terms and one empty separator.
They check all four sizes, independent Vertical and Bordered changes, and one request for the repository address.
The [layout check](visuals.md) uses a 1141 × 1399 window and the platform text renderer.
It verifies a centered 720 × 382 Medium frame at x338 and y216 within one pixel.
A separate 1141 × 420 check scrolls the summary and confirms the status stays visible.

The [driver](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/description_list/infra/drivers/desktop/geometry.rs) measures the rows, label positions and paint.
The [outcome steps](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/description_list/dsl/layout.rs) compare saved observations with the reference.

### Open visual check

The first window captures showed wrapped toolbar labels, a blue panel and a blue repository link.
These captures predate the corrections. The session lock prevented new captures.
Compare both final windows with the [light reference](../../../../design/explorer-review/reference/light/22-descriptionlist.jpg) when the desktop is available.

## Explicit actions for [issue 2843](https://github.com/ewe-studios/ewe_platform/issues/2843)

The initial scan found three missing actions. A full sequence check found ten more premature results.
The [scenario file](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/description_list/spec.rs) now shows the action before the first result.
Twelve examples open the card explicitly. The file preview example reads the file positions before it changes the layout.

All 21 scenario bodies satisfy the step order. All previous outcome calls remain in order.
The focused macOS run uses revision `136911f12` with the step correction.
Twelve affected cases pass in each mode. The file preview integration also passes. This gives 25 registrations without skips.
Formatting and strict Clippy pass. The correction changes no product code or visual baseline.
