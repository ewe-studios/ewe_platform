# Data models for visual metrics, comp diff, and phase gates

This document defines the agreed data models for [Visual metrics, comp diff, and phase gates](../../features/02-visual-metrics-and-comp-diff.md).
Models use Portable Network Graphics (PNG), Red, Green, Blue, Alpha (RGBA), Secure Hash Algorithm 256 (SHA-256), and Unicode Transformation Format 8-bit (UTF-8) encodings.
Obtain explicit owner confirmation of all model definitions and diagrams before writing the technical plan.
After approval, link this file from `plans/technicals/02-visual-metrics-and-comp-diff/core.md`.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| ApprovedCompRecord | Locks the approved comp file and pixel SHA-256 identity | Comp integrity guard | L2; Refuse measurement when approved comp pixels change |
| CompSpec | Stores measured comp layout, palettes, bands, regions, and source digests | Comp spec engine | L2; Measure a region map and detect painted material |
| CompDiffReport | Records whole-page diff scores, palettes, artifact paths, and gate status | Comp diff engine | L1, L3; Align the build screenshot; Write visual artifacts |
| RegionComparison | Stores per-region score breakdown, verdict, blocking state, ink bounds, and shift | Comp diff engine | L3; Apply shift fallback per region; Write visual artifacts |
| BuildPhaseState | Tracks progression, gate checks, retries, and forced waivers across eight phases | Phase state machine | L4; Enforce spec gate preconditions; Gate hero, plates, and responsive |

## Model definition for ApprovedCompRecord

- **Identity**: Stored at fixed path `.impeccable/build/approved-comp.json` and keyed logically by `pixel_sha256` and `comp_path`.
- **Uniqueness**: One active approved comp record per build workspace.
- **Lifetime**: Created when a comp is approved; read before every spec, plate, hero, and responsive measurement; restored or replaced only by explicit new approval.
- **Operations**: Create with byte copy; read and verify pixel digest; restore edited comp file from kept byte copy. Never mutate `pixel_sha256` silently.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| comp | Original comp file path passed by caller | Nonempty string | Yes | None | Reject missing or non-string path |
| pixelSha256 | SHA-256 of little-endian width, height, and decoded RGBA bytes | 64-character lowercase hexadecimal string | Yes | None | Reject non-hex, wrong length, or pixel mismatch on gate check |
| fileSha256 | SHA-256 of raw file bytes on disk | 64-character lowercase hexadecimal string | Yes | None | Must match byte copy hash on restore |
| copy | Kept byte-copy path `.impeccable/build/approved-comp.<ext>` | Nonempty string | Yes | None | Reject missing or corrupted byte copy (exit code 2 on restore) |
| at | Approval timestamp | International Organization for Standardization (ISO) 8601 string | Yes | None | Reject malformed timestamp |

- **Units and precision**: `pixelSha256` hashes width and height as platform `usize` little-endian bytes followed by row-major RGBA8 bytes.
- **Valid example**: `comp="comps/approved.png"`, `pixelSha256="4a2c..."` (64 hex chars), `fileSha256="9b10..."`, `copy=".impeccable/build/approved-comp.png"`, `at="2026-12-23T18:00:00Z"`.
- **Rejected example**: Modified `comps/approved.png` whose decoded `pixelSha256` differs from record; measurement refuses immediately and leaves `approved-comp.json` and `copy` untouched.

## Model definition for CompSpec

- **Identity**: Stored at `.impeccable/build/spec.json`, bound to `comp` and `compSha256`.
- **Uniqueness**: One measured spec per build directory; every region inside `regions` has a unique `id`.
- **Lifetime**: Created by `comp-spec` measurement; updated by `font-match` with `type` bindings; validated by `spec` and downstream gates.
- **Operations**: Create from comp and regions input; read by gates and diff; update region `type` field only through `font-match`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| tool | Generator identifier | String equal to `comp-spec` | Yes | None | Reject unknown tool marker |
| version | Schema version | Integer equal to `1` | Yes | None | Reject unsupported version |
| comp | Path to measured comp image | Nonempty string | Yes | None | Must match build state `comp` and approved comp record |
| compSha256 | Pixel SHA-256 of measured comp | 64-character lowercase hexadecimal string | Yes | None | Must equal `ApprovedCompRecord.pixelSha256` |
| compSize | Comp pixel dimensions | Object `{width: integer >= 1, height: integer >= 1}` | Yes | None | Reject dimensions < 1 |
| aspect | Comp aspect ratio (`width / height`) | Number rounded to 4 decimals | Yes | None | Must equal `round_fixed(width / height, 4)` |
| orientation | Comp orientation class | Choice of `landscape` (`width >= height`) or `portrait` | Yes | None | Reject `square` or unknown values |
| regionsSource | Regions file path and exact UTF-8 byte digest | Object `{path: string, sha256: 64-hex string}` | Conditional | None | Required when measured with `--regions`; fail gate if file missing or hash changed |
| palette | Top 5 dominant comp colors | Array of `{hex: string, coverage: number}` | Yes | None | Coverage rounded to 4 decimals |
| bands | Horizontal row edges with `strength > 0.2` | Array of `{y: number, strength: number}` | Yes | Empty array | `y` in `(0, 1)`, `strength` in `(0.2, 1.0]` |
| regions | Measured region entries | Nonempty array of region objects | Yes | None | Reject empty list, duplicate `id`, missing coordinate form, or all-`band` map |
| draft | Marks scaffolding-only auto draft | Boolean | No | Absent (`false`) | `spec` gate refuses when `true` |

- **Region validation rules**: Each region specifies `id`, `kind`, `note`, and one coordinate form (`grid`, `box`, or `pixelBox`). Code regions above 25 percent area fail unless `container: true`. Optional fields such as `flags`, `surface`, `type`, `coverBox`, and `clipped` stay omitted when inapplicable.
- **Valid example**: `version=1`, `comp=".impeccable/mocks/comp.png"`, `compSize={width:1536,height:1024}`, `orientation="landscape"`, `regions=[{id:"masthead",kind:"chrome",box:{x:0,y:0,w:1,h:0.06},px:{x:0,y:0,w:1536,h:61}}]`.
- **Rejected example**: Region `id="panel"`, `kind="chrome"`, `box={x:0,y:0,w:0.8,h:0.5}` (`0.40 > 0.25`) without `container: true`; spec measurement refuses and writes no `spec.json`.

## Model definition for CompDiffReport

- **Identity**: Stored at `<out_dir>/report.json` (with untouched pre-gate copy at `<out_dir>/raw-report.json` during phase gates).
- **Uniqueness**: One report per `comp-diff` or gate invocation output directory.
- **Lifetime**: Created on diff execution; read by gates and human reviewers; immutable once written.
- **Operations**: Create from comp and build image comparison; read scores, palettes, and artifact links.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| check | Check identifier | String `comp-diff` | Yes | None | Must equal `comp-diff` |
| target | Path to compared build image | Nonempty string | Yes | None | Return `unknown` if target cannot decode |
| status | Overall check status | Choice of `pass`, `fail`, or `unknown` | Yes | None | Return `unknown` when measurements cannot run |
| inputs | Comp path, build path, width, height, and alignment mode | Object `{comp, build, width, height, align}` | Yes | `align="top"` | Reject unknown alignment mode |
| images | Whole-image metric scores | Object `{overall, structure, color, colorIntersection, paletteMatch, detail, detailRaw, detailAdded, bands}` | Yes | None | All scores rounded to 4 decimals in `[0, 1]` |
| evidence | Paths to `sideBySide`, `heatmap`, and `regions` directory | Object with relative paths | Yes | None | Must point to existing generated PNG artifacts |
| regions | Per-region `RegionComparison` array | Array of `RegionComparison` | Yes | Empty array | One entry per non-band region |
| interpretation | Gate context name when run by a gate | Choice of `hero-gate`, `responsive-gate`, or absent | No | Absent | Omitted on standalone `comp-diff` |
| rawReport | Path to pre-gate `raw-report.json` | String or absent | No | Absent | Present whenever gate writes `interpretation` with available measurements |
| measurementsAvailable | Whether pixel metrics executed | Boolean | Conditional | Absent | Required (`true` or `false`) in gate reports |

- **Units and precision**: `images` scores round to 4 decimals; work widths are fixed at `256` (structure), `512` (detail), `384` (diff map), and `128` (bands).
- **Valid example**: `check="comp-diff"`, `status="fail"`, `images={overall:0.71,structure:0.82,color:0.74,detail:0.61,bands:0.68}`, `evidence={sideBySide:"review/side-by-side.png",heatmap:"review/heatmap.png",regions:"review/regions/"}`.
- **Rejected example**: Undecodable `build/hero.png`; report emits `status="unknown"` with `measurementsAvailable=false` and produces no passing score.

## Model definition for RegionComparison

- **Identity**: Identified by `id` inside a parent `CompDiffReport.regions` array.
- **Uniqueness**: Unique `id` within the parent report.
- **Lifetime**: Created during `comp-diff`; optionally annotated with gate blocking fields before persisting `report.json`.
- **Operations**: Score comp crop against shifted or unshifted build crop; annotate gate verdict; read.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| id | Region identifier matching `CompSpec` | Nonempty string | Yes | None | Reject unknown region ID |
| x, y, w, h | Normalized region bounds | Four numbers in `[0, 1]` | Yes | None | Reject negative width or height |
| kind | Region kind | String (`plate`, `image`, `texture`, `text`, `control`, `chrome`) or null | Yes | None | Must match `CompSpec` kind |
| score | Region metric scores | Score object with 9 numeric fields | Yes | None | Weights must sum to `1.0` for region kind |
| verdict | Final verdict string | Choice of `match`, `drift`, `contradicted`, `missing`, or `displaced` | Yes | None | `displaced` allowed only in responsive gate |
| inkBox | Crop-local ink rectangles `{comp, build}` | Object with `{x,y,w,h}` or `null` per side | Yes | None | `null` when crop has no pixels differing by > 48.0 from median ground |
| offset | Shift applied to build crop | Object `{dx: integer, dy: integer}` | Yes | `{dx:0,dy:0}` | Must equal global `best_shift` or `{dx:0,dy:0}` |
| blocking | Whether region blocks gate pass | Boolean or null, or absent | No | Absent | Added only during gate interpretation |
| blockingReasons | Gate failure messages for this region | Array of strings | No | Absent | Omitted when empty |
| rawVerdict | Pre-gate verdict before gate override | String | No | Absent | Preserved when gate modifies `verdict` |

- **Units and precision**: `x, y, w, h` are unitless fractions; `inkBox` uses crop-local whole pixels; `offset` uses comp pixels.
- **Valid example**: `id="masthead"`, `kind="chrome"`, `verdict="match"`, `score={overall:0.8167,...}`, `inkBox={comp:{x:0,y:0,w:768,h:102},build:{x:0,y:0,w:768,h:102}}`, `offset={dx:0,dy:0}`.
- **Rejected example**: Region reports `offset={dx:15,dy:-4}` when global `best_shift` is `(40, 0)`; invalid because per-region offset only uses global shift or `(0, 0)`.

## Model definition for BuildPhaseState

- **Identity**: Stored at `.impeccable/build/state.json`.
- **Uniqueness**: One active build state per build workspace.
- **Lifetime**: Created on `build-phase start`; updated on phase gate evaluation, retry, force waiver, or finish; archived on completion.
- **Operations**: Start build; record note; evaluate gate; advance phase (normal or forced); finish build.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| tool | State owner identifier | String equal to `build-phase` | Yes | None | Reject mismatched tool string |
| version | State format version | Integer equal to `2` | Yes | None | Reject unsupported state versions |
| startedAt | Build start timestamp | ISO 8601 string | Yes | None | Reject empty timestamp |
| comp | Approved comp path or null | String or null | Yes | None | Null only when starting in `comps` round |
| direction | Seed reference or `none` | `seed:<16 hex chars>`, `none`, or null | Yes | None | Never store raw seed key |
| breakpoint | Target viewport `<w>x<h>` | String matching `<int>x<int>` or null | No | Derived from comp dimensions | Reject invalid dimension string |
| phase | Currently active phase | One of `comps`, `spec`, `plates`, `hero`, `sections`, `motion`, `responsive`, `review` | Yes | `spec` with comp, else `comps` | Must reference an entry in `phases` |
| phases | Map of all eight phase records | Object with exact 8 keys in order | Yes | Initialized entries | Each entry has `status` (`pending`, `open`, `skipped`, `closed`), `openedAt`, `closedAt`, `attempts`, `notes`, `gate`, `forced` |
| finish | Completion summary or null | Object or null | Yes | Null | Populated only after final phase closes |

- **Permission and transition rules**: `advance --force` requires an explicit user-quoted `reason` string stored inside `forced`; silent gate waivers are rejected.
- **Valid example**: `version=2`, `phase="spec"`, `comp="comps/hero.png"`, `phases.comps.status="skipped"`, `phases.spec.status="open"`, `phases.spec.attempts=0`, `finish=null`.
- **Rejected example**: Calling `advance` on `hero` phase when `gate.ok=false` and `--force` omits `reason`; advance fails and `phase` remains `"hero"`.

## Relationships and model diagram

```mermaid
erDiagram
    ApprovedCompRecord ||--|| CompSpec : "locks identity for"
    ApprovedCompRecord ||--o| BuildPhaseState : "anchors comp path in"
    CompSpec ||--o{ CompDiffReport : "supplies regions to"
    CompDiffReport ||--|{ RegionComparison : contains
    BuildPhaseState ||--o{ CompDiffReport : "records gate summary from"
```

- `ApprovedCompRecord` owns the canonical `pixelSha256` that both `CompSpec` and `BuildPhaseState` must match before any gate runs.
- `CompSpec` owns the region definitions (`id`, `kind`, `px`, `box`); `CompDiffReport` generates one `RegionComparison` per non-band region.
- Deleting or moving the approved comp copy breaks `ApprovedCompRecord` verification and blocks downstream `CompDiffReport` gate advancement until restored.

## State transitions

```mermaid
stateDiagram-v2
    [*] --> comps : Start without comp
    [*] --> spec : Start with approved comp (comps skipped)
    comps --> spec : Comp approved and locked
    spec --> plates : Spec gate passes
    plates --> hero : All plate widths, provenance, and scores pass
    hero --> sections : Hero score >= 0.72 and zero material vetoes
    sections --> motion : Sections reviewed
    motion --> responsive : Motion verified
    responsive --> review : Responsive >= 0.65 or 3 failed attempts trigger review
    review --> [*] : Build finished
```

- Each phase transitions `pending` -> `open` -> `closed` (or `skipped` for `comps` when starting with an approved comp).
- A failed gate increments `attempts`, writes `gate` (`ok: false`, `reasons`), and keeps the phase `open`.
- A forced advance writes `forced` (`at`, `reason`, `reasons`) and closes the phase only when a quoted reason is supplied.

## Compatibility requirements

- Existing specs with `version: 1` and build states with `version: 2` must deserialize deterministically without altering `pixelSha256` or `regionsSource.sha256` calculations.
- Future gate additions must preserve the untouched `<out_dir>/raw-report.json` alongside gate-interpreted `<out_dir>/report.json`.
- Any update to metric constants requires updating golden parity digests after explicit owner approval.

## Owner approval

- **Reviewed revision**: Draft 1 (23 December 2026)
- **Decision**: Pending owner review
- **Date**: 2026-12-23
- **Evidence**: Awaiting explicit owner confirmation before technical planning.
