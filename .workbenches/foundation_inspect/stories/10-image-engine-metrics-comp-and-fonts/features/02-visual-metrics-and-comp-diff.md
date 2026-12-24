# Feature: Visual metrics, comp diff, and phase gates

## Context

**Structural Similarity Index Measure (SSIM)** compares local window luminance, contrast, and structure on blurred grayscale rasters.
**International Commission on Illumination L\*a\*b\* (CIELAB)** defines perceptual color distance (`deltaE`) using standard Red, Green, Blue (sRGB) linearization and D65 white-point conversion.
A **detail grid** summarizes edge gradient energy per spatial cell to measure visual richness and detect added texture.
**Horizontal bands** detect strong row-to-row color edges and merge adjacent edges along normalized height.
An **approved comp** is a locked reference composition identified by its pixel Secure Hash Algorithm 256 (SHA-256) digest.
A **comp spec** records measured region coordinates, palettes, surface properties, region-source SHA-256 digest, and typography bindings.
**Comp diff** aligns a build screenshot to the approved comp and scores overall and regional match.
It writes Portable Network Graphics (PNG) and JavaScript Object Notation (JSON) artifacts.
A **phase gate** validates prerequisites and numeric thresholds before advancing an eight-phase build workflow.
Images use 8-bit Red, Green, Blue, Alpha (RGBA) pixels, and difference maps measure Red, Green, Blue (RGB) distance.
See [Story 10](../STORY.md).

## Domain models

| Model | Purpose | Owner |
| --- | --- | --- |
| Approved comp record | Links the comp path to its pixel SHA-256 digest, file SHA-256 digest, byte copy path, and approval timestamp. | Comp integrity guard |
| Comp spec | Stores comp dimensions, orientation, palette, bands, region definitions, region-source digest, and optional font bindings. | Comp spec engine |
| Comp diff report | Captures overall and component scores, palettes, region verdicts, artifact paths, and gate interpretation flag. | Comp diff engine |
| Region comparison | Records one region's kind, normalized box, weighted score, raw and gate verdicts, blocking reasons, ink boxes, and applied shift offset. | Comp diff engine |
| Build phase state | Tracks current phase, per-phase status, attempt counts, notes, gate summaries, and explicit force records across eight phases. | Phase state machine |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Precision | Visual comparison metrics compute grayscale, structural similarity, CIELAB color distance, detail energy, diff maps, and horizontal bands using fixed constants and work widths. |
| L2 | Freeze | The approved comp pixel identity and region-source file digest remain locked against silent edits during every measurement and gate check. |
| L3 | Traceability | Comp diff aligns the build, scores regions with kind weights and verdicts, and writes side-by-side, heatmap, and region-pair evidence. |
| L4 | Ordering | Build phase gates enforce numeric thresholds, specification completeness, and explicit force records across all eight phases. |

## Scenarios

```gherkin
Feature: Visual metrics, comp diff, and phase gates

  Rule: Visual comparison metrics compute grayscale, structural similarity, CIELAB color distance, detail energy, diff maps, and horizontal bands using fixed constants and work widths

    Scenario: Compute grayscale conversion, edge-replicated box blur, and shifted SSIM structure score
      Given two RGBA images compared at work width 256
      When the metric pipeline converts pixels over white using Rec. 709 luma, applies radius-2 clamped blur, and searches shifts
      Then shifted SSIM crops overlap regions without padding and recomputes full non-overlapping windows
      And structure score returns the best window SSIM across the shift grid clamped between 0 and 1

    Scenario: Compute CIELAB dominant color palettes and combined color score
      Given comp and build RGBA images with alpha pixels at or above 16
      When the pipeline builds 4096-bin histograms at step 2 and clusters dominant colors at step 3 with CIELAB join threshold 14.0
      Then palette match scores each comp dominant color against the nearest build color with a 25.0 deltaE falloff
      And color score equals 0.35 times histogram intersection plus 0.65 times palette match

    Scenario: Compute detail grids, RGB diff maps, and merged horizontal bands
      Given comp and build images evaluated for detail, diff heatmap, and horizontal bands
      When the engine computes the 12-by-8 detail grid at width 512, the RGB diff map at width 384, and bands at width 128
      Then detail score penalizes added cells exceeding 1.8 times comp detail and 3.0 above the 1.5 floor
      And band score merges edges closer than 0.02 and matches bands within 0.04 tolerance using 0.6 recall plus 0.4 precision

  Rule: The approved comp pixel identity and region-source file digest remain locked against silent edits during every measurement and gate check

    Scenario: Refuse measurement when approved comp pixels change and restore the locked copy
      Given an approved comp byte copy and pixel SHA-256 record
      And the comp image on disk is modified so its pixel SHA-256 digest changes
      When any measurement or gate runs against that comp or a caller runs comp restoration
      Then measurement refuses before scoring and restoration moves the edited file aside as evidence before restoring the approved bytes

    Scenario: Measure a region map and detect painted material, surface rules, and snap-to-ink bounds
      Given an approved comp and a valid regions input with stable identifiers, kinds, and single coordinate forms
      When comp spec measures regions, palettes, detail energy, and surface properties
      Then it records the exact region-source SHA-256 digest and refuses uncontainerized code regions larger than 25 percent of comp area
      And it flags painted-pixels in 64-by-64 windows on code regions and snaps grid text boxes only when area shrinks at least 6 percent without losing over 5 percent of ink

  Rule: Comp diff aligns the build, scores regions with kind weights and verdicts, and writes side-by-side, heatmap, and region-pair evidence

    Scenario: Align the build screenshot, apply shift fallback per region, and assign verdicts
      Given an approved comp spec and a build screenshot aligned using top, cover, or stretch mode
      When comp diff computes global best shift at width 256 and evaluates every region with kind-specific weights
      Then a nonzero global shift falls back to zero offset on any region whose unshifted crop scores higher and reaches match
      And each region receives one verdict from match, drift, contradicted, or missing according to the nine verdict rules

    Scenario: Write side-by-side, heatmap, and region-pair visual artifacts with bitmap labels
      Given a completed comp diff evaluation for a comp and build pair
      When the diff writes output artifacts to the review directory
      Then it writes report JSON, side-by-side PNG, build-overlaid heatmap PNG, and per-region pair PNGs
      And every artifact uses the aligned build without shifting and annotates verdicts using the 5-by-7 bitmap label rules

  Rule: Build phase gates enforce numeric thresholds, specification completeness, and explicit force records across all eight phases

    Scenario: Enforce spec gate preconditions and font-match stamp verification
      Given a build state in the spec phase referencing a comp spec
      When the spec gate evaluates spec existence, approved comp identity, region-source digest, non-band regions, and lead text stamps
      Then it rejects draft specs, stale region digests, empty or clipped raster regions, and hand-typed font choices lacking a valid stamp

    Scenario: Gate hero, plates, and responsive phases and record explicit forced waivers
      Given an active eight-phase build workflow advancing through plates, hero, and responsive gates
      When a gate evaluates against minimum bars of 0.4 for plates, 0.72 for hero, and 0.65 for responsive
      Then failing gates refuse advancement while preserving the untouched raw diff report alongside the gate report
      And a forced advance requires an explicit reason record and responsive caps failed auto-retries at 3 before presenting first-viewport review
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Measure metrics | Behaviour | Two images enter structural, color, detail, diff-map, or band comparison. | Computes deterministic scores using fixed work widths, 32-bit float intermediate stages, and constant thresholds. |
| Lock approved comp | Entity | A comp round approves a reference image. | Saves byte copy, computes file and pixel SHA-256 digests, and blocks altered pixels. |
| Measure comp spec | Behaviour | A caller supplies a comp and region map. | Validates coordinate forms, measures palettes, energy, surfaces, and painted flags, and writes spec JSON. |
| Diff build | Behaviour | A caller compares a build capture against a locked comp. | Aligns capture, scores overall and regional match, determines verdicts, and writes PNG and JSON artifacts. |
| Advance phase gate | Behaviour | A caller requests transition to the next build phase. | Verifies gate preconditions and thresholds, records gate outcomes, or logs an explicit force waiver. |

## Scope

This feature owns mathematical comparison metrics, comp specification measurement, approved comp locking, `comp-diff` evaluation and rendering, and eight-phase gate state progression.
It builds on the raster engine and screenshot captures from Feature 01.
It excludes hero ink/chrome/invented-ink checks, plate prompt generation, source-pixel copy math, and font ranking details.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | SSIM constants, Rec. 709 luma weights, sRGB/CIELAB thresholds, and kind score weights never change. |
| I2 | Every region defines exactly one coordinate form from `grid`, `box`, or `pixelBox`. |
| I3 | Approved comp pixel SHA-256 hashes width, height, and decoded RGBA bytes in order and never moves silently. |
| I4 | A gate failure always refuses advancement unless a quoted force record logs the waived reasons. |
