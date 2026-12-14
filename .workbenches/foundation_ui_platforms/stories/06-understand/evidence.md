# Browse visual information evidence

[Story](STORY.md) · [Scenarios](features/01-outcome.md) · [Technical plan](plans/01-outcome.md)

The Explorer uses a shared Picture and carousel state. Each item shows its description before its image.
The assets are four small raster charts made from the Explorer's sample data. The missing image has no asset.
The chart case changes the Tuesday count and its description together.

| Scenario | Application check |
| --- | --- |
| I see the second image | Advance to the line chart and return to the first chart. |
| I can read a description and continue browsing | Keep the second chart selected when its source is unavailable. Keep its description visible. |
| Continue after an image fails | Advance from the failed second chart to the third chart and return. |

The Rust checks inspect image keys, descriptions and positions. Headless Chromium passes all three cases in both delivery modes. It checks successful image decoding and the browser alternate name after a real load failure.
Both modes pass a repeat with the caption above the image and its bounds inside the browser viewport.
The captures show the description and navigation together when the image fails.
Native asset loading, pager controls, focus and spoken descriptions remain open pending live host checks.
