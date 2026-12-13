# Keep the Gallery thumbnail under the pointer

[Issue 2225](https://github.com/ewe-studios/ewe_platform/issues/2225) affects the [Gallery story](../../stories/03-browse-image-gallery/STORY.md).
A notification can disappear while the user selects a thumbnail.

## Evidence

On 14 December 2026, headless Google Chrome on macOS ran the Local and Remote checks.
Each check opens a new Gallery with 12 Server images.
The test controls the notification timer before opening the page.
It scrolls to the last thumbnail and moves the test pointer over it.
It then advances the timer by the configured message duration.

The previous browser renderer replaced the whole Gallery when the notification disappeared.
Both checks failed. The recorded horizontal position changed from 1,100 to 1,455 pixels.
The window width was 1,440 pixels.

When only the notification disappears, the browser now removes the named `#toast` element.
The test checks the same thumbnail bounds and the identity of the current image.
It clicks the original point at 90 percent of the width and 85 percent of the height.
It verifies the selected thumbnail, title and decoded image.

## Focused checks

Build the Gallery web assets in the assigned worktree. Use an installed Google Chrome browser.

```sh
export PRIMAL_TEST_HEADFUL=0
export PRIMAL_TEST_CHROMIUM_BIN='/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
export EWE_GALLERY_WASM_DIR="$PWD/.gallery-acceptance.local/rusqlite-gallery/pkg-notification"
bash backends/foundation_ui_native/examples/ui_gallery/web/build.sh "$EWE_GALLERY_WASM_DIR"
cargo test --locked --offline --profile uat -p ui_gallery --features browser-tests --test gallery_spec -- \
  thumbnail_stays_under_pointer select_an_image_beyond_the_first_visible_thumbnails \
  next_is_unavailable_at_the_last_image dismiss_a_message_by_selecting_it \
  let_a_message_disappear_on_its_own --test-threads=1
```

All ten checks passed in 37.62 seconds.
Clippy passed with warnings denied for the WebAssembly library, browser acceptance tests and performance tests.

## Performance coverage

The existing `gallery_performance` test reports a separate `thumbnail-alternating` distribution.
Each sample selects Forest from Coast and then returns to Coast through a second thumbnail.
The test cycles through the center, four corners, four edges and the source badge.
It measures each click until the browser reports a decoded, visible image on an animation frame.
The measurement includes browser automation overhead. The test checks the title and selected thumbnail after timing.
At the default 20 samples, each mode provides 40 measurements.
