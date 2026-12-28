---
status: completed
completed: 2026-12-24
---

# Measure images, compare comps, verify hero plates, and match fonts

## Context

- A **raster image** stores pixel data in 8-bit Red, Green, Blue, Alpha (RGBA) order with explicit width and height.
- A **screenshot capture** records a live browser viewport, clip, full page, stitched scroll, or flagged element.
- **Structural Similarity Index Measure (SSIM)** scores structural match across blurred grayscale image windows.
- **International Commission on Illumination L\*a\*b\* (CIELAB)** color space measures perceptual distance between dominant palette colors.
- An **approved comp** is the fixed visual reference image locked by its pixel Secure Hash Algorithm 256 (SHA-256) digest.
- A **comp spec** maps named comp regions, palettes, horizontal bands, and measured typography into a build contract.
- A **plate** is a generated shipping raster asset recreated from a reference crop with foreground code elements excluded.
- **Source-pixel detection** identifies a resampled or slightly shifted comp crop masquerading as a shipping plate.
- A **font fingerprint** measures 36 typographic shape features from binarized text lines to rank candidate typefaces.
- **Cascading Style Sheets (CSS)** defines browser pixel units, layout boxes, and element styling.
- **Joint Photographic Experts Group (JPEG)**, **Portable Network Graphics (PNG)**, and **Graphics Interchange Format (GIF)** are supported image formats.

## Rust runtime

The confirmed asynchronous Rust runtime is `Valtron`, confirmed by the owner on 23 December 2026.
Asynchronous Rust tests use `#[valtron::test]`.

## Goal

[Inspect the running interface](../../GOAL.md).

## Outcome

As an application author, I decode, resize, crop, annotate, and capture browser screenshots from live bytes without losing alpha or hiding decode errors.
I measure structural similarity, color distance, detail energy, and horizontal bands to diff builds against a locked comp across ordered phase gates.
I verify hero viewport quality, enforce plate provenance and non-copy rules, and match typefaces from measured pixel fingerprints.

## Example

I launch a comp-led build with an approved PNG comp image.
The engine locks the comp's pixel SHA-256 digest and writes a spec with region boxes, palettes, and detail energy.
When a build screenshot cannot decode, the check returns `unknown` instead of `pass`.

Next, I run `comp-diff` against the build screenshot.
The diff aligns the build, checks shifted overlap structure, scores each region, and writes side-by-side, heatmap, and region-pair images.
When the build fails the hero gate with invented ink or a clipped plate, the gate refuses to advance.

Then I prepare a reference crop for the hero plate by masking overlapping text controls and embedding the generation prompt.
The plates gate rejects a resized comp crop using source-pixel registration and accepts a clean high-resolution plate.
Finally, `font-match` fingerprints the headline crop, routes the catalog bucket, solves rendered font size, and stamps the chosen face.

## Activities and narratives

### Activity 1: Decode rasters and capture browser screenshots

1. I decode PNG, JPEG, GIF, and static WebP files from their own bytes and preserve the alpha channel.
2. I return `unknown` immediately when an image file is corrupt, animated WebP, or above the 32-megapixel limit.
3. I apply crop, area-average shrink, bilinear grow, source-over blit, paint-blend fill, stroke, and bitmap annotation labels.
4. I capture viewport, clip, full-page, stitched-scroll, element, and contrast-pair screenshots with full geometry metadata.

### Activity 2: Compute visual metrics, diff builds, and enforce phase gates

1. I compute Rec. 709 grayscale, box blur, shifted SSIM, CIELAB dominant colors, detail energy grids, diff maps, and horizontal bands.
2. I measure an approved comp into a locked spec with regions, palettes, surface checks, and painted-material flags.
3. I align a build capture against the locked comp and generate `comp-diff` reports, side-by-side sheets, heatmaps, and region pairs.
4. I advance the eight-phase build pipeline only when numeric gate thresholds pass or an explicit quoted waiver is recorded.

### Activity 3: Verify hero gates, produce plates, reject copied crops, and match fonts

1. I run hero checks for ink bounds, ink color, typography deltas, chrome rules, invented ink, and plate edge clipping.
2. I generate reference crops with foreground code exclusions, embed provenance metadata, and score shipping plates against width and quality floors.
3. I reject resampled or translated comp crops using sub-pixel source-pixel registration and raw structure thresholds.
4. I extract 36-feature font fingerprints, route index buckets, solve candidate sizes in the browser, and write stamped font choices.

## Features

- [Raster engine and browser screenshots](features/01-raster-engine-and-screenshots.md)
- [Visual metrics, comp diff, and phase gates](features/02-visual-metrics-and-comp-diff.md)
- [Hero gates, plate production, source-pixel checks, and font matching](features/03-hero-plates-source-pixels-and-fonts.md)

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | Research approval | during-writing | Confirm owner approval for every research note before planning. |
| 02 | Documentation and style check | during-writing | Verify links, domain language, and Simplified Technical English (STE). |
| 03 | Pixel and metric parity | after-feature | Verify raster, metric, fingerprint, and hash outputs against golden checksums. |
| 04 | Specification lock | after-feature | Freeze confirmed features, data models, technical plans, and acceptance tests together. |
| 05 | Gate and capture verification | after-story | Prove screenshot stitching, comp diff artifacts, plate provenance, and font matching end-to-end. |
