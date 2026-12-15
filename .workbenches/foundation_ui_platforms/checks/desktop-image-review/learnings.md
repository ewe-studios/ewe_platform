# Desktop Image findings

## 15 December 2026

The [gallery](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L101) registers one Image panel.
Its [single example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/image_story.rs#L48-L68) loads a remote Scalable Vector Graphics (SVG) file named `sdk.svg`.
The [section helper](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L445) adds a heading and description.
The example centers the image in a rounded frame with a one-point border.
The toolbar zoom control belongs to the panel shell. The image has no input action.

The [Explorer plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) keeps demonstration data local.
The [Image panel](../../../../backends/foundation_ui/examples/component_explorer/src/panels/image.rs) explains the substitution.
It uses the existing [search icon](../../../../backends/foundation_ui/examples/component_explorer/web/explorer-media/search.svg) through the public Picture control.
Both modes resolve the same bundled file through the [desktop asset list](../../../../backends/foundation_ui/examples/component_explorer/src/media_files.rs).

The chart browser already keeps the full alternative text for the failed image.
The earlier prefix check could pass with a missing description.
The [new checks](progress.md) compare the visible description and accessible image label with the full expected text.

File resolution and layout do not prove remote retrieval or painted pixels.
Keep remote retrieval open. Compare light and dark captures at both widths for the border, corners and visible image.
Verify screen reader output separately from the accessibility tree.
