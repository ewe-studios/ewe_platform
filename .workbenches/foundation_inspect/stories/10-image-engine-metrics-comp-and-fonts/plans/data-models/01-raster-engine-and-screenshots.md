# Data models for raster engine and browser screenshots

This document defines the agreed data models for [Raster engine and browser screenshots](../../features/01-raster-engine-and-screenshots.md).
Obtain explicit owner confirmation of all model definitions and diagrams before writing the technical plan.
After approval, link this file from `plans/technicals/01-raster-engine-and-screenshots/core.md`.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| RasterImage | Holds decoded 8-bit Red, Green, Blue, Alpha (RGBA) pixel buffers and metadata | Raster engine | L1, L2; Decode static images; Encode PNG lossless RGBA bytes |
| PixelRectangle | Defines clamped whole-pixel crop, fill, or stroke bounds | Raster engine | L2; Crop and fit images; Composite, fill, stroke, and draw annotation labels |
| ResizeOperationRecord | Captures resize dimensions, scale ratios, and resampling method | Raster engine | L2, L4; Shrink with area averaging and grow with bilinear interpolation |
| ScreenshotCapture | Stores browser shot kind, format, dimensions, scroll origin, and hidden covers | Screenshot driver | L3, L4; Capture viewport, clip, and full-page shots; Recapture scrollers |
| ContrastPixelPair | Pairs before-and-after clipped Portable Network Graphics (PNG) images for contrast measurement | Screenshot driver | L3, L4; Capture element shots and pixel contrast pairs |

## Model definition for RasterImage

- **Identity**: Identified by `source_path` and Secure Hash Algorithm 256 (SHA-256) byte digest for file-backed images, or transient `image_id` for in-memory images.
- **Uniqueness**: Each decoded instance owns one immutable byte buffer for a specific source byte sequence.
- **Lifetime**: Created on byte decode or in-memory allocation, read by transform and metric operations, discarded at end of check run unless encoded to disk.
- **Operations**: Create from file bytes or explicit dimensions; read pixels and text metadata; transform into a new image or encode to PNG; discard.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| image_id | Logical identifier for the raster instance | Nonempty string | Yes | None | Reject empty or whitespace-only identifiers |
| source_path | File path of original image bytes, or null for generated buffers | String or null | No | Null | Reject stale converted paths when original path exists |
| format | Source encoding format | Choice of `png`, `jpeg`, `gif`, `webp`, or `raw` | Yes | None | Reject animated WebP or unsupported formats with `unknown` |
| width | Pixels per row | Integer >= 1 | Yes | None | Reject values < 1 or images exceeding 32 megapixels on review |
| height | Pixel rows | Integer >= 1 | Yes | None | Reject values < 1 or total pixel count > 32,000,000 on review |
| rgba_bytes | Pixel buffer in red, green, blue, alpha order | Byte array of length `width * height * 4` | Yes | None | Reject mismatched byte length or decode errors with `unknown` |
| text_chunks | First Latin-1 keyword-value pairs from PNG `tEXt` chunks | Map of string to string | No | Empty map | Ignore duplicate keywords after first occurrence; missing differs from null |

- **Units and precision**: Width and height are exact whole pixels; each channel uses 8-bit unsigned integers from 0 to 255.
- **Valid example**: `image_id="hero-comp"`, `source_path="comps/hero.png"`, `format="png"`, `width=1440`, `height=900`, `rgba_bytes` length `5184000`, `text_chunks={"impeccable:prompt":"..."}`.
- **Rejected example**: `source_path="comps/anim.webp"`, `format="webp"` where decoder reports animation frames; fails with `unknown` decode error and creates no `RasterImage`.

## Model definition for PixelRectangle

- **Identity**: Identified within one parent `RasterImage` by its rounded and clamped `(x, y, width, height)` tuple.
- **Uniqueness**: Value object scoped to a single crop, fill, stroke, or clip call.
- **Lifetime**: Computed on demand during a pixel operation and recorded in operation evidence.
- **Operations**: Compute via half-up edge rounding and clamping; read bounds. Immutable once computed.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| x | Left origin in whole pixels | Integer >= 0 and <= source width | Yes | None | Clamp negative values to 0 |
| y | Top origin in whole pixels | Integer >= 0 and <= source height | Yes | None | Clamp negative values to 0 |
| width | Clamped width in pixels | Integer >= 0 (crop output allocates >= 1) | Yes | None | Clamp right edge to `[x, source_width]` |
| height | Clamped height in pixels | Integer >= 0 (crop output allocates >= 1) | Yes | None | Clamp bottom edge to `[y, source_height]` |

- **Units and precision**: Input floating coordinates round via `floor(v + 0.5)` separately for `x`, `y`, `x + w`, and `y + h` before clamping.
- **Valid example**: Source `100x100`, requested `(-5.0, 10.4, 30.6, 20.5)` clamps to `x=0`, `y=10`, `width=26`, `height=21`.
- **Rejected example**: Non-finite floating coordinate (`NaN` or infinity) rejects the operation with an invalid-geometry error and leaves the source image unchanged.

## Model definition for ResizeOperationRecord

- **Identity**: Identified by `operation_id` within an operation audit trail.
- **Uniqueness**: One immutable record per executed `resize` or `fit` call.
- **Lifetime**: Created when `resize` or `fit` finishes; retained in check evidence.
- **Operations**: Create on completion; read for audit and parity verification. Immutable.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| operation_id | Unique audit key for the resize step | Nonempty string | Yes | None | Reject duplicate or empty key |
| source_image_id | Identifier of the input `RasterImage` | Nonempty string | Yes | None | Reject unknown image reference |
| output_image_id | Identifier of the output `RasterImage` | Nonempty string | Yes | None | Reject unknown image reference |
| source_width | Input image width in pixels | Integer >= 1 | Yes | None | Must match source image width |
| source_height | Input image height in pixels | Integer >= 1 | Yes | None | Must match source image height |
| target_width | Output image width in pixels | Integer >= 1 | Yes | None | Rounded and clamped to at least 1 |
| target_height | Output image height in pixels | Integer >= 1 | Yes | None | Rounded and clamped to at least 1 |
| method | Resampling algorithm chosen | Choice of `clone`, `area-average`, or `bilinear` | Yes | None | Must be `area-average` iff `sx >= 1` and `sy >= 1` (when sizes differ) |
| allow_upscale | Whether `fit` allowed growth past source size | Boolean | No | `false` | Reject non-boolean explicit values |

- **Units and precision**: `sx = source_width / target_width` and `sy = source_height / target_height` use 64-bit floating-point arithmetic; stored channels truncate modulo 256.
- **Valid example**: `source_width=1536`, `source_height=1024`, `target_width=768`, `target_height=512`, `method="area-average"`, `allow_upscale=false`.
- **Rejected example**: `source_width=400`, `source_height=200`, `target_width=200`, `target_height=300` claiming `method="area-average"` fails validation because one axis grows (`sy < 1`); evidence record is rejected and no output is emitted.

## Model definition for ScreenshotCapture

- **Identity**: Identified by `(capture_id, target_url, kind, method)` inside a browser inspection run.
- **Uniqueness**: Unique `capture_id` per emitted artifact path (`evidence/full-page.jpeg`, `evidence/element-*.jpeg`, or working tile).
- **Lifetime**: Created after scroll settle and encoding; read by `comp-diff`, contrast, and audit reporters; deleted when working tile or retained as evidence.
- **Operations**: Create from browser pixels; read metadata and bytes; delete working tiles after stitching.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| capture_id | Unique identifier for this capture | Nonempty string | Yes | None | Reject empty or duplicate IDs |
| kind | Screenshot capture category | Choice of `viewport`, `clip`, `full-page`, `stitched`, or `element` | Yes | None | Reject unknown shot kind |
| format | Encoded byte format | Choice of `png` or `jpeg` | Yes | None | `viewport` and `clip` must be `png`; `full-page`, `stitched`, and `element` must be `jpeg` |
| quality | Joint Photographic Experts Group (JPEG) encoding quality | Integer `0..100`, or null for PNG | Conditional | `82` for JPEG; null for PNG | Clamp values above 100 to 100; reject explicit quality on PNG |
| width | Image width in Cascading Style Sheets (CSS) pixels | Integer `1..4096` for full-page/stitched; `>= 1` otherwise | Yes | None | Reject width > 4096 on full-page/stitched |
| height | Image height in CSS pixels | Integer `1..12000` for full-page/stitched; `>= 1` otherwise | Yes | None | Reject height > 12000 on full-page/stitched |
| document_height | Unrolled page height in CSS pixels | Integer `>= height` | Yes | None | Reject negative or smaller than `height` |
| origin_x | Document x-coordinate of left image edge | Integer (0 or negative for right-to-left overflow) | Yes | `0` | Reject non-integer values |
| method | Full-page acquisition method | Choice of `beyond-viewport`, `stitched`, or null for non-full-page | Conditional | None | Required when `kind` is `full-page` or `stitched` |
| tile_count | Number of viewport PNG tiles stitched | Integer `1..240`, or null when not stitched | No | Null | Abort stitch and keep `beyond-viewport` if > 240 |
| selector | Target selector for element shots, or null | String or null | Conditional | Null | Required when `kind` is `element`; max 40 element shots per scan |
| element_rect | `[x, y, width, height]` inside element shot | Array of 4 numbers or null | Conditional | Null | Required when `kind` is `element` |
| hidden_covers | Selectors of fixed overlays hidden during shot | Array of strings | No | Empty array | Missing differs from explicit empty array when covers were checked |
| artifact_path | Relative storage path for the encoded file | Nonempty string | Yes | None | Reject path traversal outside evidence directory |

- **Permission and capture rules**: On an attached user browser page, `clip` must never resize the window. On an owned page, capture may expand beyond the viewport.
- **Valid example**: `capture_id="shot-01"`, `kind="stitched"`, `format="jpeg"`, `quality=82`, `width=1440`, `height=5400`, `document_height=5400`, `origin_x=0`, `method="stitched"`, `tile_count=6`, `hidden_covers=[]`, `artifact_path="evidence/full-page.jpeg"`.
- **Rejected example**: `kind="stitched"`, `tile_count=245`, `format="jpeg"`; stitch aborts at 240 tiles, restores scroll position, and retains the `beyond-viewport` capture unchanged.

## Model definition for ContrastPixelPair

- **Identity**: Identified by `(selector, before_path, after_path)` within a visual contrast pass.
- **Uniqueness**: One pair per evaluated text element over a non-uniform backdrop.
- **Lifetime**: Created during pixel contrast evaluation; read for luminance calculation; retained in evidence if finding fails.
- **Operations**: Capture pair; diff pixels; compute contrast ratio; discard or archive. Immutable after capture.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| selector | Flagged text element selector | Nonempty string | Yes | None | Reject empty selector |
| clip_rect | Clamped CSS pixel clip rectangle | `PixelRectangle` with `width <= viewport_width` and `height <= 320` | Yes | None | Cap height at 320 pixels and width at viewport width |
| before_path | Path to PNG with text painted normally | Nonempty string | Yes | None | Reject missing or undecodable PNG |
| after_path | Path to PNG with text hidden transparently | Nonempty string | Yes | None | Must match exact dimensions of `before_path` |
| glyph_delta_threshold | Minimum summed RGBA channel delta for glyph pixels | Integer `>= 1` | Yes | `10` | Reject values <= 0 |
| ratio | Measured Web Content Accessibility Guidelines (WCAG) luminance ratio, or null | Number `>= 1.0` or null | No | Null | Null indicates `unknown` when no glyph pixels separate |
| threshold | Required minimum contrast ratio | Number (`4.5` or `3.0`) | Yes | None | Reject non-positive thresholds |

- **Units and precision**: `clip_rect` uses whole CSS pixels; `ratio` rounds to 2 decimals or preserves exact float for boundary comparison.
- **Valid example**: `selector="p.card"`, `clip_rect={x:40,y:120,width:320,height:48}`, `before_path="evidence/contrast-p-card-before.png"`, `after_path="evidence/contrast-p-card-after.png"`, `glyph_delta_threshold=10`, `ratio=2.4`, `threshold=4.5`.
- **Rejected example**: `before_path` is `320x48` and `after_path` is `320x50`; pixel diff rejects the mismatched pair with `unknown` status and emits no contrast ratio.

## Relationships and model diagram

```mermaid
erDiagram
    RasterImage ||--o{ PixelRectangle : bounds
    RasterImage ||--o{ ResizeOperationRecord : "source or output"
    ScreenshotCapture ||--|| RasterImage : "decodes into"
    ContrastPixelPair ||--|| PixelRectangle : "clips via"
    ContrastPixelPair ||--|{ ScreenshotCapture : "uses two PNG clips"
```

- Each `PixelRectangle` clamps against one parent `RasterImage` (zero or more rectangles per image).
- Each `ResizeOperationRecord` references one source `RasterImage` and one output `RasterImage`.
- Each `ScreenshotCapture` decodes directly from its own encoded bytes into a `RasterImage` when inspected. Never delete a `RasterImage` source path while an active capture references it.
- Each `ContrastPixelPair` owns one capped `PixelRectangle` and exactly two `clip` PNG `ScreenshotCapture` files (`before` and `after`) with identical dimensions.

## State transitions

`RasterImage`, `PixelRectangle`, `ResizeOperationRecord`, and `ContrastPixelPair` are immutable value records once created; modifying pixels always produces a new `RasterImage`.
`ScreenshotCapture` follows a bounded acquisition lifecycle for full-page and stitched shots:

```mermaid
stateDiagram-v2
    [*] --> Planned : Measure viewport and scroll bounds
    Planned --> BeyondViewportCaptured : Capture single JPEG
    BeyondViewportCaptured --> Verified : Normal geometry and no blank tail
    BeyondViewportCaptured --> Stitching : Inner scroller, overflow, or blank tail
    Stitching --> Stitching : Capture PNG tile up to 240 and scroll
    Stitching --> Verified : Foot reached and scroll restored
    Stitching --> FallbackKept : Tiles > 240 or scroll stalled
    FallbackKept --> Verified : Restore scroll and keep one-shot capture
    Planned --> FailedUnknown : Unreadable page or tile dimension mismatch
```

- If `Stitching` stalls (zero scroll progress) or exceeds 240 tiles, it cancels tiling, restores original scroll offsets, and keeps the earlier `BeyondViewportCaptured` image unchanged.
- Any PNG/WebP/JPEG decode failure transitions directly to `unknown` status without emitting a passing result.

## Compatibility requirements

- Existing check reports that read `width`, `height`, `origin_x`, `document_height`, and `method` must continue to resolve CSS pixel coordinates without scale drift.
- Re-decoding an encoded PNG must always yield bit-identical 8-bit RGBA channels and preserved `tEXt` metadata keys across encoder updates.
- Any addition of future formats (such as AV1 Image File Format) must preserve the `unknown` failure rule on corrupt or unsupported inputs.

## Owner approval

- **Reviewed revision**: Draft 1 (23 December 2026)
- **Decision**: Pending owner review
- **Date**: 2026-12-23
- **Evidence**: Awaiting explicit owner confirmation before technical planning.
