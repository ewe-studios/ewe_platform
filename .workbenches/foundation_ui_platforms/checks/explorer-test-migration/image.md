# Image test migration

[Image story 104](../../stories/104-image/STORY.md) defines the chart descriptions, navigation and failure recovery.
The [24 shared scenarios per mode](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/image/desktop.rs) check the outcomes.
The [renderer checks](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/image_simulated_desktop.rs) check assets, bounds and accessibility.

| Original desktop test | Shared acceptance evidence | Renderer evidence |
| --- | --- | --- |
| [`vector_example_centers_the_bundled_image_inside_the_detail`](https://github.com/ewe-studios/ewe_platform/blob/a543cfb5ca5946c8a94f26e98718448fc74cc376/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/image_review.rs#L35) | Check the Remote SVG heading and the help text that identifies the local file. | Resolve `desktop-media/search.svg` and check that it exists. Check one Image role named Blue magnifying glass. Check the viewport, widths, height, image size, centers and vertical order at both viewport sizes. |
| [`failed_chart_retains_its_description_across_pointer_and_keyboard_navigation`](https://github.com/ewe-studios/ewe_platform/blob/a543cfb5ca5946c8a94f26e98718448fc74cc376/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/image_review.rs#L138) | Check each position and its full visible description. Check pointer and keyboard input, both ends, failure persistence, Back, the search and focus, the preview label, reopening, Retry and Reset. | Check exact image sources, path availability and one exposed role and label for each expected item at every original chart observation. Preserve the original input sequence and pointer reachability checks. |
| [`named_image_preview_carries_its_state_through_detail_and_back`](https://github.com/ewe-studios/ewe_platform/blob/b6f92fda5bf0a5c7775d44ed5abaa9b2011a54f9/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/mod.rs#L91) | Check the filtered gallery, preview failure, pointer opening, detail recovery and return. Check the restored filter and focus. | Resolve the initial preview path to `desktop-media/visits.png`. Check the missing path and exact source after failure. Open with the pointer at the Image chevron center. Check detail sources after opening, Retry and Reset. Check the returned preview source. |

## Shared scenarios

| Original test | Registered scenario range |
| --- | --- |
| Vector | `wide_detail_explains_the_local_vector_example` through `narrow_detail_explains_the_local_vector_example` |
| Detail charts | `opening_detail_shows_the_first_chart` through `revisiting_the_second_chart_after_reset_shows_it_available` |
| Gallery preview | `filtering_components_keeps_the_image_card_and_hides_button` through `back_restores_search_focus_and_the_reset_chart_preview` |

## Vector measurements

The renderer checks run at 1320 × 1000 and 640 × 760 points.
The frame stays inside the detail viewport horizontally. It is at most 480 points wide and at least as wide as the image.
It is exactly 480 points wide in the wide layout and 180 points high at both sizes.
The 96-point square image and frame have the same center.
The heading ends before or at the help text. The help ends before or at the frame. The frame ends before or at the chart.

## Chart renderer sequence

| Original observation | Image | Expected file | Local path |
| --- | --- | --- | --- |
| Open | 1 | `visits.png` | Available |
| Previous at the first image, with Enter and pointer | 1 | `visits.png` | Available |
| Next with the pointer | 2 | `trend.png` | Available |
| Fail with the pointer | 2 | `unavailable.png` | Missing |
| Next with Enter | 3 | `shares.png` | Available |
| Next at the last image, with Enter and pointer | 3 | `shares.png` | Available |
| Previous with the pointer | 2 | `unavailable.png` | Missing |
| Previous with Enter | 1 | `visits.png` | Available |
| Next with Enter | 2 | `unavailable.png` | Missing |
| Back and reopen | 2 | `unavailable.png` | Missing |
| Retry | 2 | `trend.png` | Available |
| Fail and Reset | 1 | `visits.png` | Available |
| Next with Enter after Reset | 2 | `trend.png` | Available |

Each source starts with `/explorer-media/`. Each observation expects one Image role with the full current description.
The failed image label starts with `Image unavailable.` and includes that chart's description.
Each observation also expects one Button named Previous and one named Next.

## Mac verification

The three original tests pass on the Mac with an Apple Silicon processor.
The tests ran in both delivery modes before any registrations moved.
A second run exercised all 54 tests together. All 54 passed in 300.45 seconds.

The controlled run rejects 51 wrong observations at the expected assertions.
All 48 acceptance cases reject changes to the vector title, gallery visibility, focus, preview description or chart description.
The renderer cases reject a frame height of 181 points, reversed path availability and a different preview file.
Two additional probes reject wrong Image role counts for the vector and the chart.
The Rust sources match their original bytes after each probe.

After retirement, 51 Image cases pass in six processes.
The longest process takes 176.35 seconds.
Discovery lists 1,072 tests. It includes 24 Local cases, 24 in-process Server cases and three renderer cases.
Discovery reports zero former Image registrations.
Rust formatting, local links, and the full and focused story coverage checks pass.

## Scope

The simulated desktop uses the Local application and the in-process Server service.
The vector fixture uses the bundled Scalable Vector Graphics (SVG) search image.
Kit uses a remote file named `sdk.svg`. File resolution and bounds do not verify remote retrieval, paint, borders or corner radius.
Live signed Server, native desktop, browser, Apple mobile, Android and Kit visual evidence remain pending.
See the [desktop review](../desktop-image-review/progress.md) for the earlier run and separate checks.
