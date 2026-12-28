# Feature: Hero gates, plate production, source-pixel checks, and font matching

## Context

An **ink box** is the bounding rectangle of pixels differing from the sampled median ground gray by more than 48.0.
**Invented ink** measures detail added on calm comp areas across a 10-by-10 grid without busy neighboring cells.
A **plate** is a clean production raster generated from a reference crop with overlapping code regions excluded.
**Provenance metadata** records the embedded generation prompt or asset origin inside every shipping raster image.
**Source-pixel copy detection** compares registered Red, Green, Blue (RGB) pixels across sub-pixel shifts to reject reused comp crops.
A **font fingerprint** extracts 36 geometric and density features from binarized text lines to measure typeface similarity.
A **font index** stores base-36 packed candidate fingerprints grouped into size buckets (`48`, `14`, `48c`).
A **choice stamp** is a 12-character Secure Hash Algorithm 1 (SHA-1) tag binding a ranked face choice to `font-match`.
See [Story 10](../STORY.md).

## Domain models

| Model | Purpose | Owner |
| --- | --- | --- |
| Hero check result | Collects ink boxes, ground and ink colors, text typography deltas, chrome strip measurements, invented ink cells, and unwaivable vetoes. | Hero gate |
| Plate asset | Tracks a shipping raster path, dimensions, reference crop exclusion audit, embedded provenance, quality scores, and copy-check status. | Plates gate |
| Source-pixels evaluation | Records working dimensions, aspect ratio check, best sub-pixel shift, channel variances, correlation, root mean square error, and copy verdict. | Source-pixels detector |
| Font fingerprint | Holds line count, glyph count, cap height in comp pixels, ink polarity, all-caps flag, upscale flag, classes, and 36 feature values. | Font fingerprinter |
| Font match choice | Records routed index bucket, candidate source, ranked candidates, chosen family and weight, solved pixel size, and verification stamp. | Font ranker |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Hero gate checks measure ink bounds, ink color, typography deltas, chrome rules, invented ink, and plate clipping, and enforce unwaivable material vetoes. |
| L2 | Integrity | Plate production excludes overlapping foreground code regions, embeds provenance metadata, and enforces minimum width and quality thresholds. |
| L3 | Freeze | Source-pixel copy detection and raw-region structure thresholds reject resampled or translated comp crops masquerading as shipping plates. |
| L4 | Determinism | Font fingerprinting, catalog routing, candidate ranking, browser size solving, and stamp verification derive every typeface choice from measured pixel features. |

## Scenarios

```gherkin
Feature: Hero gates, plate production, source-pixel checks, and font matching

  Rule: Hero gate checks measure ink bounds, ink color, typography deltas, chrome rules, invented ink, and plate clipping, and enforce unwaivable material vetoes

    Scenario: Measure ink box, ink color, text metrics, and chrome strip deviations at the hero gate
      Given aligned comp and build crops for text, control, and chrome regions in the hero viewport
      When the hero gate runs ink box, ink color, text region, and chrome strip checks
      Then text checks report cap height deltas above 0.22, line count shifts, pitch or tracking changes, weight shifts, and ink color deltaE above 22.0
      And chrome strip checks compare detected horizontal rule rows or ink box heights when height is at most 0.35 times width

    Scenario: Detect invented ink on calm ground and reject clipped plates or material vetoes
      Given comp and build hero screenshots evaluated for invented ink and plate clipping
      When invented ink scans the 10-by-10 grid at width 512 and plate clip checks margin margins
      Then cells with comp detail below 10.0, build detail above max(12.0, 2.5 times comp), and calm neighbors flag when fraction reaches 0.04 or 2 cells reach 22.0
      And missing plates, clipped plates flush within 1 pixel of an original 6-pixel margin, invented ink, painted code, and large inline vector graphics never waive via viewport acceptance

  Rule: Plate production excludes overlapping foreground code regions, embeds provenance metadata, and enforces minimum width and quality thresholds

    Scenario: Prepare a clean reference crop with foreground exclusions and embedded provenance
      Given a raster region in the comp spec overlapped by non-container text or control regions
      When I generate the reference crop and plate prompt for that region
      Then the engine fills overlapping non-container code boxes with the region ground color, audits excluded pixels, and fails if zero visible pixels remain
      And every shipping plate embeds its exact prompt or sourced origin string and never carries a crop-of marker

    Scenario: Enforce shipping plate width and kind-specific quality verdicts
      Given a generated plate asset aligned and composited over the region ground color
      When the plates gate validates plate dimensions and scores against the reference crop
      Then non-texture plates narrower than min(1536, 1.5 times region pixel width) fail immediately
      And textures must meet 0.4 effective score while plates and images fail on structure below 0.4, overall below 0.4, or added detail above 0.45 on calm comps

  Rule: Source-pixel copy detection and raw-region structure thresholds reject resampled or translated comp crops masquerading as shipping plates

    Scenario: Reject a resampled or translated comp crop via source-pixel registration
      Given a reference crop or raw region and a candidate plate at least 16 by 16 pixels within 3 percent aspect ratio
      When source-pixels smooths reduced grids and searches one-eighth-pixel shifts from -1 to +1 pixel
      Then any shift with variance at least 324.0 per channel that reaches correlation 0.995 and root mean square error at most 7.0 triggers a copy refusal
      And any non-texture plate scoring structure 0.95 or higher against the raw region also fails as a copied crop

    Scenario: Avoid false copy positives on flat fields or independent recolored assets
      Given two flat uniform fields with channel variance below 324.0 or a regenerated asset with distinct strokes
      When source-pixels evaluates the pair
      Then low-variance shifts are skipped and the asset is not flagged as a transformed copy

  Rule: Font fingerprinting, catalog routing, candidate ranking, browser size solving, and stamp verification derive every typeface choice from measured pixel features

    Scenario: Extract a 36-feature font fingerprint with Otsu binarization, cluster isolation, and small-cap upscaling
      Given a text region crop from a comp with separable lettering
      When font-match binarizes pixels, extracts line metrics, segments glyphs, and isolates the dominant line cluster
      Then crops with cap height between 4 and 24 pixels upscale bilinearly by min(4, ceil(24 / cap)) and report cap height in original comp pixels
      And absent features serialize as explicit null values while measured zero gaps and profile bins remain numeric zeros

    Scenario: Route font index buckets, apply candidate filters, solve browser sizes, and stamp the chosen face
      Given a measured comp fingerprint with cap height at least 10 pixels and a packed font index or fallback shortlist
      When font-match routes to 48c, smallest numeric, or largest numeric bucket and ranks non-text-filtered entries
      Then entries lacking the routed bucket are skipped without cross-bucket fallback and candidates sort deterministically by gross and z-score distance
      And browser rendering solves font size in two passes and writes the 12-character SHA-1 stamp verified by the spec gate
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Run hero checks | Behaviour | A build enters the hero gate after diff scoring. | Measures ink boxes, colors, text deltas, chrome rules, invented ink, and plate clipping, enforcing material vetoes. |
| Produce plate reference | Entity | A raster region prepares for asset generation. | Crops region pixels, masks overlapping code controls, audits remaining area, and builds the prompt. |
| Score plate asset | Behaviour | The plates gate inspects a shipping raster file. | Checks width, provenance metadata, source-pixel copy match, raw structure, and quality bars. |
| Fingerprint text | Entity | `font-match` measures a text region crop. | Binarizes lettering, extracts lines and glyphs, computes 36 normalized features, and assigns width and weight classes. |
| Rank and stamp face | Behaviour | `font-match` selects a typeface for a measured region. | Routes bucket, distances candidates, solves pixel size in a browser, and writes a stamped choice. |

## Scope

This feature owns hero-gate sub-checks, plate reference preparation and validation, sub-pixel copy detection, and font fingerprinting and ranking.
It relies on the raster primitives from Feature 01 and the comp spec and metrics from Feature 02.
It excludes browser screenshot stitching mechanics, mobile extraction, and general 62-rule source audits.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Material vetoes at the hero gate never pass through a first-viewport acceptance waiver. |
| I2 | A comp crop is reference evidence only and never ships as a production plate. |
| I3 | Source-pixel copy constants (`0.995` correlation, `7.0` error, `324.0` variance, `3%` aspect) never change. |
| I4 | Font matching never picks a face from memory without measuring, never ranks below 10 pixels cap height, and always writes a verifiable stamp. |
