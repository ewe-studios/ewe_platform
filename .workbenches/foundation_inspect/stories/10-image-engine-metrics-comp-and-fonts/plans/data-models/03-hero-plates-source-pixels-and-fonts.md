# Data models for hero gates, plate production, source-pixel checks, and font matching

This document defines the agreed data models for [Hero gates, plate production, source-pixel checks, and font matching](../../features/03-hero-plates-source-pixels-and-fonts.md).
Assets use Portable Network Graphics (PNG), JavaScript Object Notation (JSON), and Secure Hash Algorithm 1 (SHA-1) verification tags.
Obtain explicit owner confirmation of all model definitions and diagrams before writing the technical plan.
After approval, link this file from `plans/technicals/03-hero-plates-source-pixels-and-fonts/core.md`.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| HeroCheckResult | Holds ink bounds, ink color, text/chrome checks, invented ink, and vetoes | Hero gate | L1; Measure ink box, ink color, text metrics; Detect invented ink |
| PlateAsset | Tracks shipping raster file, reference crop exclusions, provenance, and verdict | Plates gate | L2; Prepare a clean reference crop; Enforce shipping plate width |
| SourcePixelsEvaluation | Records sub-pixel registration, channel variances, correlation, and copy verdict | Source-pixels detector | L3; Reject a resampled or translated comp crop; Avoid false copy positives |
| FontFingerprint | Stores binarized text metrics, 36 normalized shape features, and classes | Font fingerprinter | L4; Extract a 36-feature font fingerprint |
| FontMatchChoice | Captures routed index bucket, ranked candidates, solved size, and SHA-1 stamp | Font ranker | L4; Route font index buckets, apply candidate filters, solve browser sizes |

## Model definition for HeroCheckResult

- **Identity**: Identified by `(region_id, gate_run_id)` for region checks, plus page-level `invented_ink` and `material_vetoes` for the hero viewport.
- **Uniqueness**: One `HeroCheckResult` per hero region evaluated in a hero gate run.
- **Lifetime**: Created during `hero` gate execution; stored in hero gate evidence; immutable once written.
- **Operations**: Create from aligned comp and build crops; read findings, ink metrics, and unwaivable vetoes.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| region_id | Target region identifier from `CompSpec` | Nonempty string | Yes | None | Reject unknown region ID |
| ink_box_comp | Comp crop ink bounding box | `{x,y,w,h}` in crop pixels, or null | Yes | None | Null only when zero pixels exceed `48.0` luma delta from median ground |
| ink_box_build | Build crop ink bounding box | `{x,y,w,h}` in crop pixels, or null | Yes | None | Null when build crop contains no ink |
| ground_color | Heaviest dominant color | `{hex, coverage, lab}` or null | No | Null | Null only when crop lacks valid opaque samples |
| ink_color | First non-ground color with `deltaE > 20.0` | `{hex, coverage, lab}` or null | No | Null | Null when no color differs by > `20.0` |
| cap_delta | Relative cap height difference (`(build - comp) / comp`) | Number rounded to 3 decimals, or null | No | Null | Null when text fallback enters color-only mode |
| invented_ink_cells | Grid cells with comp `< 10.0` and build `> max(12.0, 2.5 * comp)` | Array of `{col, row, label, comp, build}` | Yes | Empty array | Exclude cells whose 8-neighbor comp mean >= `20.0` |
| invented_ink_fraction | Share of 100 cells flagged as invented ink | Number in `[0.0, 1.0]` | Yes | `0.0` | Gate fails if `>= 0.04` or `>= 2` cells reach `22.0` |
| clipped_sides | Sides where comp keeps >= 6 px margin and build is <= 1 px | Array of `left`, `top`, `right`, `bottom` | Yes | Empty array | Evaluated only on `plate` and `image` regions |
| material_vetoes | Unwaivable structural violations | Array of veto codes (`missing-plate`, `clipped-plate`, `invented-ink`, `painted-code`, `inline-svg`) | Yes | Empty array | Never waived by first-viewport acceptance |

- **Units and precision**: `ink_box_*` uses crop-local whole pixels; `cap_delta` rounds to 3 decimals; `invented_ink_cells` round scores to 1 decimal.
- **Valid example**: `region_id="title"`, `cap_delta=-0.095`, `invented_ink_fraction=0.0`, `clipped_sides=[]`, `material_vetoes=[]`.
- **Rejected example**: Attempting to mark `material_vetoes=["clipped-plate"]` as waived by viewport acceptance fails gate validation and keeps the hero gate open.

## Model definition for PlateAsset

- **Identity**: Identified by `region_id` and `file_path` (default `assets/plates/<id>.png`).
- **Uniqueness**: One shipping plate file per raster `plate`, `image`, or `texture` region in `CompSpec`.
- **Lifetime**: Prepared as a reference crop, generated externally with prompt provenance, verified by `plates` gate, and shipped with the build.
- **Operations**: Prepare reference crop; embed prompt or origin metadata; validate size, copy status, and quality score.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| region_id | Owning raster region identifier | Nonempty string | Yes | None | Reject non-raster region kinds (`text`, `control`, `chrome`, `band`) |
| kind | Raster region kind | Choice of `plate`, `image`, or `texture` | Yes | None | Must match `CompSpec` region kind |
| file_path | Shipping plate asset path | Nonempty string | Yes | `assets/plates/<id>.png` | Fail if file missing or undecodable |
| background_mode | Transparency rule for generation | Choice of `transparent`, `opaque`, or `auto` | Yes | `auto` | Transparent cutouts must preserve alpha without baked checkerboards |
| width | Shipping plate width in pixels | Integer >= 1 | Yes | None | Non-texture plates must satisfy `width >= min(1536, region_px_w * 1.5)` |
| height | Shipping plate height in pixels | Integer >= 1 | Yes | None | Reject values < 1 |
| reference_crop_path | Path to masked reference crop PNG | Nonempty string | Yes | None | Reference crop never replaces `file_path` |
| excluded_pixels | Count of foreground code pixels masked in reference | Integer >= 0 | Yes | None | Fail reference prep if `remaining_pixels == 0` |
| total_pixels | Total pixels in region crop (`px_w * px_h`) | Integer >= 1 | Yes | None | Must satisfy `excluded_pixels < total_pixels` |
| embedded_provenance | Prompt or origin text read from PNG `tEXt` chunk | Nonempty string | Yes | None | Fail if missing provenance or if `impeccable:crop-of` marker is present |
| score | Overall `score_pair` score against reference | Number in `[0.0, 1.0]` | Yes | None | Texture effective score >= `0.4`; plate/image overall >= `0.4` |
| structure_score | Structure score against reference (and raw region check) | Number in `[0.0, 1.0]` | Yes | None | Fail if `< 0.4` against reference or `>= 0.95` against raw region |
| asset_hash | Digest of shipping plate bytes | 64-character lowercase hexadecimal string | Yes | None | Reject mismatch against verified asset on disk |

- **Units and precision**: Dimensions are exact whole pixels; scores round to 4 decimals in reports.
- **Valid example**: `region_id="hero-plate"`, `kind="plate"`, `file_path="assets/plates/hero-plate.png"`, `width=2048`, `height=1365`, `excluded_pixels=12400`, `total_pixels=921600`, `embedded_provenance="Recreate..."`, `score=0.83`, `structure_score=0.79`.
- **Rejected example**: `file_path="assets/plates/hero-plate.png"` carrying `impeccable:crop-of` text metadata or `width=800` when `region_px_w=1000` (`800 < 1500`); plates gate refuses with explicit reason and records failure.

## Model definition for SourcePixelsEvaluation

- **Identity**: Identified by `(reference_path, candidate_path)` pair inside a plates gate copy check.
- **Uniqueness**: One immutable evaluation record per `(reference or raw region, candidate plate)` comparison.
- **Lifetime**: Computed during plates gate verification; recorded in audit evidence; immutable.
- **Operations**: Evaluate pair; read shift, variance, correlation, error, and boolean verdict.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| reference_path | Path to raw region or masked reference crop | Nonempty string | Yes | None | Reject undecodable image |
| candidate_path | Path to shipping plate candidate | Nonempty string | Yes | None | Reject undecodable image |
| working_width | Normalized comparison width | Integer equal to `32` (or `0` if skipped pre-check) | Yes | `32` | Fixed at 32 when both inputs >= 16x16 and aspect within 3% |
| working_height | Clamped proportional height | Integer `16..64` | Yes | None | Computed as `clamp(round(32 / ratio), 16, 64)` |
| best_shift_x | Optimal sub-pixel x offset in eighths of a pixel | Number in `[-1.0, 1.0]` step `0.125`, or null | No | Null | Null when no shift passes variance floor `324.0` |
| best_shift_y | Optimal sub-pixel y offset in eighths of a pixel | Number in `[-1.0, 1.0]` step `0.125`, or null | No | Null | Null when no shift passes variance floor `324.0` |
| correlation | Best Red, Green, Blue (RGB) pixel correlation across passing shifts | Number in `[-1.0, 1.0]` or null | No | Null | Null when all shifts fail variance check `< 324.0` |
| rms_error | Root mean square per-channel error at best shift | Number `>= 0.0` or null | No | Null | Null when all shifts fail variance check `< 324.0` |
| is_copy | Final transformed-copy decision | Boolean | Yes | `false` | `true` iff `correlation >= 0.995` AND `rms_error <= 7.0` |

- **Units and precision**: Shift step is `0.125` working pixels; `rms_error` uses 0–255 channel units; variance floor is `324.0`.
- **Valid example**: `reference_path="crops/hero.png"`, `candidate_path="assets/plates/hero.png"`, `working_width=32`, `working_height=21`, `best_shift_x=0.25`, `best_shift_y=-0.125`, `correlation=0.997`, `rms_error=4.1`, `is_copy=true`.
- **Rejected example**: Input image `12x12` (< 16x16) or aspect difference `0.05` (> 0.03) cannot establish copy match; returns `is_copy=false` with null correlation and logs pre-check skip.

## Model definition for FontFingerprint

- **Identity**: Identified by `(region_id, crop_sha256)` for comp regions or `(candidate_family, weight, font_size_px)` for rendered specimens.
- **Uniqueness**: Deterministic 36-feature measurement for a given crop pixel buffer and options.
- **Lifetime**: Created by `font-match --measure` or browser specimen capture; serialized in compact form inside `CompSpec` region `type.comp`.
- **Operations**: Measure crop; serialize compact 16-key form or full 36-feature vector; compute distance against index or rendered candidates.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| lines | Kept text line count after isolation and optional upscale | Integer >= 1 | Yes | None | Less than 1 valid line means no separable lettering |
| glyphs | Count of segmented big glyphs | Integer >= `min_glyphs` (default `3`) | Yes | None | Reject fingerprint below `min_glyphs` |
| capHeightPx | Mean line cap height in original comp pixels | Number `>= 4.0` rounded to 1 decimal | Yes | None | Return no lettering if `< 4.0`; refuse ranking if `< 10.0` |
| inkIsDark | Whether ink pixels are darker than ground | Boolean | Yes | None | Derived from Otsu histogram count |
| upsampled | Whether bilinear upscale (`<= 4x`) ran for `cap < 24.0` | Boolean | Yes | `false` | Must be `false` if re-measure fell back to scale 1 |
| allCaps | Whether majority of measured lines lack an x-height | Boolean | Yes | `false` | True iff `all_caps_lines * 2 > cap_n` |
| isolatedFrom | Maximum dropped line count during cluster isolation | Integer >= 0 | Yes | `0` | Omitted in 16-key compact JSON; preserved in full fingerprint |
| weight | Median ink density (`densTall`, else `densX`) | Number rounded to 4 decimals, or null | Yes | None | Explicit `null` when both `densTall` and `densX` are absent |
| features | 36 ordered typographic measurements (`advance`..`wq75`) | Map of 36 feature keys to number (rounded to 4 decimals) or explicit `null` | Yes | None | Absent measurements must be explicit `null` (never `0` and never `___`, except `gap=0` and empty `vprof` bins) |
| widthClass | Derived width category | Choice of `compressed`, `condensed`, `normal`, `wide` | Yes | `normal` | Computed from `advX`, `advTall`, `advance` thresholds |
| weightClass | Derived weight category | Choice of `light`, `regular`, `medium`, `bold`, `black` | Yes | `regular` | Computed from `densTall`, `densX`, `stemW`, `weight` thresholds |

- **Units and precision**: `capHeightPx` uses original comp pixels rounded to 1 decimal. Normalized features divide by `cap` and round to 4 decimals. Missing features (`null`) remain distinct from measured zeros (`gap: 0.0`).
- **Valid example**: `lines=3`, `glyphs=34`, `capHeightPx=41.6`, `inkIsDark=true`, `upsampled=false`, `allCaps=true`, `weight=0.42`, `widthClass="normal"`, `weightClass="regular"`.
- **Rejected example**: Fingerprint with `capHeightPx=8.5` submitted to `--rank`; ranking refuses below the 10-pixel minimum cap height floor and leaves `type.chosen` unwritten.

## Model definition for FontMatchChoice

- **Identity**: Stored on a `text` region's `type.chosen` object inside `CompSpec`, keyed by `(region_id, family, weight, fontSizePx, source, stamp)`.
- **Uniqueness**: One stamped choice per ranked `text` region.
- **Lifetime**: Created by `font-match --rank`; validated by `spec` gate via `choice_stamped`; updated only by re-running `font-match --rank`.
- **Operations**: Route size bucket; filter and distance candidates; solve rendered size in 2 passes; compute SHA-1 stamp; verify stamp.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| region_id | Measured text region identifier from `CompSpec` | Nonempty string | Yes | None | Reject crop paths or unknown region IDs |
| routed_bucket | Selected index size bucket | Choice of `48c`, or numeric bucket key (e.g. `14`, `48`) | Yes | None | `48c` if `allCaps` and `cap >= 22.0`; smallest numeric if `< 22.0`; else largest numeric; never fall back across buckets |
| family | Winning typeface family name | Nonempty string without colons | Yes | None | Reject non-text barcode/dingbat/effect families unless explicitly allowed |
| weight | Winning font weight | Number (e.g. `100..900`) | Yes | None | Must match candidate row weight |
| fontSizePx | Solved integer pixel font size | Integer >= 8 | Yes | None | Derived from `round(capHeightPx / 0.70)` (catalog) or two-pass browser solver |
| source | Candidate origin tag | Choice of `index`, `shortlist`, or `catalog` | Yes | None | `catalog` when no browser rendered specimens |
| estimatedSize | Marks no-browser estimated font size | Boolean | Conditional | Absent | `true` only when `source == "catalog"` |
| stamp | Verification tag | 12-character lowercase hexadecimal SHA-1 prefix | Yes | None | Must equal first 12 hex chars of SHA-1 of `font-match:<region>:<family>:<weight>:<fontSizePx>:<source>` |
| fp | Compact fingerprint of winning rendered specimen | `FontFingerprint` (16-key compact shape) | Conditional | Absent | Present on browser-rendered `index` or `shortlist` runs |

- **Permission and integrity rules**: Hand-editing `family`, `weight`, or `fontSizePx` in `spec.json` invalidates `stamp` and causes `gate_spec` to refuse advancement.
- **Valid example**: `region_id="title"`, `routed_bucket="48c"`, `family="Inter"`, `weight=500`, `fontSizePx=59`, `source="index"`, `stamp="3f2a9c1d0e4b"`.
- **Rejected example**: Hand-typed `{family:"Inter",weight:500,fontSizePx:60,source:"index",stamp:"000000000000"}`; `choice_stamped` fails verification and blocks `spec` gate advancement.

## Relationships and model diagram

```mermaid
erDiagram
    HeroCheckResult }o--|| PlateAsset : "vetoes missing or clipped"
    PlateAsset ||--|{ SourcePixelsEvaluation : "verified for copy via"
    FontFingerprint ||--o| FontMatchChoice : "drives bucket and ranking for"
```

- `HeroCheckResult` inspects rendered hero crops and references `PlateAsset` readiness to enforce unwaivable material vetoes.
- Each non-texture `PlateAsset` runs `SourcePixelsEvaluation` against both its raw comp region and its masked reference crop before passing the plates gate.
- Each `FontFingerprint` with `capHeightPx >= 10.0` produces at most one active `FontMatchChoice` per `font-match --rank` execution.

## State transitions

`HeroCheckResult`, `SourcePixelsEvaluation`, and `FontFingerprint` are immutable measurement records derived from fixed pixel inputs.
`PlateAsset` transitions through a strict verification gate lifecycle:

```mermaid
stateDiagram-v2
    [*] --> ReferencePrepared : Mask overlapping code regions and audit
    ReferencePrepared --> ProvenanceEmbedded : Generate asset and embed prompt or origin
    ProvenanceEmbedded --> CopyChecked : Run source-pixels and raw structure checks
    CopyChecked --> Refused : Copy detected, crop-of marker, or width < floor
    CopyChecked --> Scored : Not a comp crop and width passes
    Scored --> Accepted : Meets kind score and calm-detail bars
    Scored --> Refused : Below 0.4 bar or calm added detail > 0.45
```

- A refused `PlateAsset` blocks the `plates` gate and preserves the earlier `ReferencePrepared` crop without modifying the comp.

## Compatibility requirements

- Packing and unpacking base-36 vectors in `font-index.json` must preserve the exact 36-feature order (`advance` through `wq75`) and `___` missing token.
- Adding new `NON_TEXT_FAMILY` exclusions must not alter existing `candidates_s6` parity order on text fixtures.
- Existing `font-match` SHA-1 stamp calculation must remain unchanged so previously stamped `spec.json` files pass `gate_spec`.

## Owner approval

- **Reviewed revision**: Draft 1 (23 December 2026)
- **Decision**: Pending owner review
- **Date**: 2026-12-23
- **Evidence**: Awaiting explicit owner confirmation before technical planning.
