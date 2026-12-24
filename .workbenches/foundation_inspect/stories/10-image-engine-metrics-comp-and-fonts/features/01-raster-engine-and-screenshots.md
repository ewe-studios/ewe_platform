# Feature: Raster engine and browser screenshots

## Context

A **raster image** represents pixel data in 8-bit Red, Green, Blue, Alpha (RGBA) order with positive integer dimensions.
**Area-average shrinking** averages all covered source pixels per channel when both target axes shrink or remain equal.
**Bilinear growing** interpolates the four nearest source pixels per channel when either target axis grows.
**Source-over compositing** blends source pixels over destination pixels using normalized alpha coverage.
A **bitmap label** draws uppercase annotation text using a 5-by-7 pixel glyph table and never replaces measured values.
A **browser screenshot** captures live page pixels as viewport, clip, full-page, stitched-scroll, element, or contrast-pair evidence.
**Portable Network Graphics (PNG)**, **Joint Photographic Experts Group (JPEG)**, and **Graphics Interchange Format (GIF)** are supported image formats.
**Cascading Style Sheets (CSS)** pixels define browser viewport, scroll, and clip coordinates at scale factor 1.
See [Story 10](../STORY.md).

## Domain models

| Model | Purpose | Owner |
| --- | --- | --- |
| Raster image | Holds width, height, 8-bit RGBA pixel bytes, format, source path, and optional PNG text metadata. | Raster engine |
| Pixel rectangle | Defines a clamped integer crop or fill box inside image bounds with at least 1 pixel per axis. | Raster engine |
| Resize operation record | Records source size, output size, scale factors, resampling method, and upscale allowance. | Raster engine |
| Screenshot capture | Stores shot kind, image format, quality, dimensions, unrolled document height, left overflow origin, tile count, and hidden covers. | Screenshot driver |
| Contrast pixel pair | Pairs before-and-after clipped PNG images with glyph pixel differences and computed luminance contrast ratio. | Screenshot driver |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Image decoding reads the file's own bytes, preserves alpha, enforces format and size limits, and returns `unknown` on failure. |
| L2 | Consistency | Raster crop, resize, fit, composite, draw, and annotation labels follow deterministic pixel, rounding, and dimension-evidence rules. |
| L3 | Completeness | Browser screenshots capture viewport, clip, full-page, stitched, element, and contrast-pair shots within explicit safeguards. |
| L4 | Traceability | Every raster and screenshot result preserves source dimensions, output dimensions, capture method, and coordinate origin. |

## Scenarios

```gherkin
Feature: Raster engine and browser screenshots

  Rule: Image decoding reads the file's own bytes, preserves alpha, enforces format and size limits, and returns unknown on failure

    Scenario: Decode static images from live bytes while preserving alpha and PNG text metadata
      Given a valid PNG file with an 8-byte signature, transparency data, and Latin-1 text chunks
      And valid static JPEG, GIF, and WebP image files
      When I decode each image directly from its raw file bytes
      Then the engine expands each decoded raster to 8-bit RGBA bytes without caching stale conversions
      And the PNG decode preserves alpha values and extracts the first value for each text keyword

    Scenario: Reject corrupt bytes, animated WebP, or oversized review images with unknown status
      Given an image input that is corrupt, lacks a valid PNG signature, contains animated WebP frames, or exceeds 32 megapixels
      When a review check attempts to decode the image
      Then decoding fails explicitly and the check returns status "unknown" instead of "pass"

    Scenario: Encode PNG lossless RGBA bytes with optional text metadata
      Given an in-memory 8-bit RGBA raster image and key-value text pairs
      When I encode the raster image to PNG bytes and decode it again
      Then the re-decoded pixels match the original RGBA bytes and preserve the text metadata

  Rule: Raster crop, resize, fit, composite, draw, and annotation labels follow deterministic pixel, rounding, and dimension-evidence rules

    Scenario: Crop and fit images with clamped bounds and half-up rounding
      Given a source raster image and a fractional crop rectangle or maximum fit bounds
      When I apply crop or fit with upscaling disabled
      Then crop rounds each edge toward positive infinity, clamps within image bounds, and returns at least 1 pixel per axis
      And fit clones the image when both scale ratios are at least 1 and otherwise resizes proportionally

    Scenario: Shrink with area averaging and grow with bilinear interpolation
      Given a source raster image resized to smaller target dimensions or larger target dimensions
      When I resize the image to the target width and height
      Then the engine uses area averaging when both axes shrink or stay equal
      And the engine uses bilinear sampling when either axis grows and truncates stored channels modulo 256

    Scenario: Composite, fill, stroke, and draw annotation labels with exact blend rules
      Given destination and source RGBA images, a target rectangle, and label text
      When I run source-over blit, paint-blend rectangle fill, four-edge rectangle stroke, and bitmap label drawing
      Then blit applies standard source-over alpha compositing while fill overwrites at full alpha or blends color and max alpha below full alpha
      And label drawing renders uppercase 5-by-7 glyphs at 6-times-scale horizontal advance inside a padded box

  Rule: Browser screenshots capture viewport, clip, full-page, stitched, element, and contrast-pair shots within explicit safeguards

    Scenario: Capture viewport, clip, and full-page shots within CSS pixel caps
      Given a live browser page with known viewport dimensions and document scroll size
      When I capture a viewport PNG, a clipped PNG, and a full-page JPEG at default quality 82
      Then clip capture normalizes negative extents, rounds coordinates, and captures beyond the viewport only on an owned page
      And full-page capture enforces the 4096-pixel width cap, 12000-pixel height cap, and left overflow origin

    Scenario: Recapture scrollers, wide overflow, and blank tails using stitched viewport tiles
      Given a page with an inner scroll container, virtualized content, wide horizontal overflow, or a blank tail taller than two viewports
      When full-page capture detects that one-shot beyond-viewport capture is incomplete
      Then the driver stitches viewport PNG tiles up to a maximum of 240 tiles and hides repeating fixed or sticky chrome after tile one
      And the driver restores original scroll positions and falls back to the one-shot image if scrolling stalls or tiles exceed 240

    Scenario: Capture element shots and pixel contrast pairs without blocking findings on skipped shots
      Given flagged elements past the fold and text over a gradient or image backdrop
      When I capture element viewport JPEGs and a contrast-pair PNG set
      Then element capture shares shots across visible neighbors up to 40 captures, hides covering fixed chrome, and records hidden covers
      And the contrast pass captures before and after clips up to 320 pixels tall and identifies glyph pixels with summed RGBA delta at least 10

  Rule: Every raster and screenshot result preserves source dimensions, output dimensions, capture method, and coordinate origin

    Scenario: Record full dimension and provenance metadata in the evidence envelope
      Given completed raster resize, full-page stitch, and element screenshot operations
      When the engine emits the evidence envelope for each operation
      Then raster evidence records source path, source dimensions, output dimensions, method, and extracted PNG text keys
      And screenshot evidence records capture method, quality, image dimensions, unrolled document height, left origin, and element rectangles
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Decode image | Entity | A check opens an image path or byte buffer. | Validates format and limits, produces an 8-bit RGBA raster, or returns `unknown`. |
| Transform raster | Behaviour | A check crops, resizes, fits, blits, fills, strokes, or labels pixels. | Produces an updated raster using deterministic rounding, resampling, and blend rules. |
| Capture screenshot | Behaviour | A browser scan requests viewport, clip, full-page, stitched, element, or contrast images. | Executes browser capture with caps, scroll restore, chrome hiding, and geometry metadata. |

## Scope

This feature owns byte-level image decoding and encoding, pixel manipulation primitives, annotation glyph labels, and browser screenshot acquisition.
It depends on a file byte reader for rasters and an active browser driver for live page captures.
It excludes visual comparison scoring, comp specification parsing, font fingerprinting, and cross-origin pixel access.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Image decoding always reads from the file's own bytes and never reuses a stale converted copy. |
| I2 | Review-image failure returns `unknown` and never falls back to `pass`. |
| I3 | Shrink resize always uses area averaging and grow resize always uses bilinear interpolation. |
| I4 | Annotation labels are visual markers only and never replace measured pixel values. |
| I5 | Stitched captures restore original document and container scroll positions before returning. |
