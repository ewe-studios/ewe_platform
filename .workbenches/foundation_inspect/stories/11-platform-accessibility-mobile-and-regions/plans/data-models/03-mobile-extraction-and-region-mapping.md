# Data models for mobile extraction and structured region mapping

This document defines the agreed data models for [Mobile extraction and structured region mapping](../../features/03-mobile-extraction-and-region-mapping.md).
Mobile commands use Unique Device Identifier (UDID) and Android Debug Bridge (ADB) selectors.
Region maps use Unicode Transformation Format 8-bit (UTF-8), JavaScript Object Notation (JSON), and Secure Hash Algorithm 256 (SHA-256) digests.
Obtain explicit owner confirmation of all model definitions and diagrams before writing the technical plan.
After approval, link this file from `plans/technicals/03-mobile-extraction-and-region-mapping/core.md`.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| MobileExtractionRecord | Records mobile platform, target ID, evidence level (1, 2, or 3), command route, and limits | Mobile extractor | L1, L2; Record each evidence level; Extract hierarchy and PNG screenshot |
| MobileTreeNode | Represents one node from an iOS accessibility or Android semantics tree | Mobile extractor | L1, L2; Extract hierarchy and PNG screenshot |
| RegionMapDocument | Tracks comp path, dimensions, regions file digest, output directory, and map findings | Region map inspector | L3; Author and inspect a comp region map |
| MappedRegion | Defines one region's ID, kind, note, single coordinate form, container link, and painted flag | Region map inspector | L3, L4; Author and inspect a comp region map; Detect painted material |

## Model definition for MobileExtractionRecord

- **Identity**: Identified by `(extraction_id, platform, evidence_level)`.
- **Uniqueness**: One record per executed extraction step (source read, tree dump, or PNG screenshot).
- **Lifetime**: Created on extraction execution; referenced in check evidence; immutable once stored.
- **Operations**: Run platform route; record exact command, output path, proof scope, and limits; return `unknown` or `not-applicable` when blocked.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| extraction_id | Unique extraction record identifier | Nonempty string | Yes | None | Reject empty or duplicate ID |
| platform | Native mobile surface | Choice of `ios`, `android`, `swift`, `kotlin`, `react-native`, `flutter` | Yes | None | Reject web surfaces (`web`, `html`) |
| device_id | Explicit Simulator UDID or Android ADB serial, or null for Level 1 | Nonempty string or null | Conditional | Null | Required when `evidence_level` is `2` or `3` on live targets; forbid ambiguous `booted` when multiple simulators run |
| evidence_level | Strict evidence tier | Integer `1`, `2`, or `3` | Yes | None | `1`=source declaration, `2`=accessibility/semantics tree, `3`=rendered screenshot |
| extraction_route | Tool route executed | Choice of `source-read`, `xcode-preview`, `accessibility-inspector`, `xctest-debug-description`, `simctl-screenshot`, `uiautomator-dump`, `adb-screencap`, `compose-semantics`, `rn-inspector`, `flutter-devtools`, `flutter-screenshot` | Yes | None | Must match `platform` and `evidence_level` |
| command_used | Exact command or file read executed | Nonempty string | Yes | None | Reject omitted command on runtime captures |
| output_path | Path to captured Extensible Markup Language (XML), text dump, or Portable Network Graphics (PNG) file | String or null | Conditional | Null | Required for Level 2 tree dumps and Level 3 screenshots |
| status | Extraction outcome | Choice of `pass`, `unknown`, or `not-applicable` | Yes | None | `unknown` if simulator/device/source unavailable; `not-applicable` for native `detect` or web-only rules |
| limit_notes | Explicit bounds on what this level cannot prove | Nonempty array of strings | Yes | None | Must document level boundaries (e.g. Level 2 lacks contrast; Level 3 lacks semantics) |

- **Valid example**: `extraction_id="mob-ios-03"`, `platform="ios"`, `device_id="A1B2C3D4-E5F6-7890-ABCD-1234567890EF"`, `evidence_level=3`, `extraction_route="simctl-screenshot"`, `command_used="xcrun simctl io A1B2C3D4-E5F6-7890-ABCD-1234567890EF screenshot evidence/ios-home.png"`, `output_path="evidence/ios-home.png"`, `status="pass"`, `limit_notes=["Single frame at one appearance and Dynamic Type size"]`.
- **Rejected example**: `evidence_level=1`, `extraction_route="source-read"` claiming proof of `44 pt` tap target or contrast ratio; rejected because Level 1 proves declared values only and never replaces Level 2 or Level 3 evidence.

## Model definition for MobileTreeNode

- **Identity**: Identified by `(extraction_id, node_id)`.
- **Uniqueness**: Unique `node_id` within one Level 2 `MobileExtractionRecord`.
- **Lifetime**: Parsed from `XCUIApplication().debugDescription`, `uiautomator dump`, Compose semantics, or Flutter semantics dump; immutable.
- **Operations**: Parse runtime hierarchy; read frames, labels, roles, and states.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| node_id | Unique node identifier within the extraction | Nonempty string | Yes | None | Reject duplicate `node_id` |
| extraction_id | Owning Level 2 `MobileExtractionRecord` ID | Nonempty string | Yes | None | Must reference a `level == 2` extraction |
| role_or_class | Platform element type or widget class | Nonempty string | Yes | None | Reject empty class/role |
| label | Accessibility label or text value | String or null | No | Null | Distinguish explicit null (unlabeled) from absent property |
| content_desc | Android content description or iOS accessibility hint | String or null | No | Null | Null when unset |
| resource_id | Android `resource-id` or iOS `accessibilityIdentifier` / Compose `testTag` | String or null | No | Null | Null when unset |
| bounds | Runtime frame `{x, y, width, height}` | Four numbers (`width >= 0`, `height >= 0`) | Yes | None | Reject negative width or height |
| unit | Native frame unit | Choice of `pt`, `dp`, or `px` | Yes | None | Must match host tree coordinate unit |
| states | Active accessibility states (e.g. `enabled`, `selected`, `focused`) | Array of strings | No | Empty array | Reject non-string array entries |
| children_ids | Ordered child `node_id` list | Array of strings | Yes | Empty array | Must reference existing nodes in the same extraction |

- **Valid example**: `node_id="n-12"`, `extraction_id="mob-and-02"`, `role_or_class="android.widget.Button"`, `label="Continue"`, `content_desc=null`, `resource_id="btn_continue"`, `bounds={x:48,y:1600,width:984,height:144}`, `unit="px"`, `states=["enabled","clickable"]`, `children_ids=[]`.
- **Rejected example**: Attaching a `MobileTreeNode` to a Level 1 (`source-read`) extraction record is rejected because source reads do not produce runtime accessibility trees.

## Model definition for RegionMapDocument

- **Identity**: Identified by `map_id` and `regions_sha256`.
- **Uniqueness**: Each map inspection run writes to a fresh `output_dir`.
- **Lifetime**: Authored as `regions.json`; inspected iteratively via `--inspect-map`; locked into `CompSpec` once verified.
- **Operations**: Author regions; run inspection to generate overlay, crops, and masked comparison sheets; update and re-inspect in a new output directory.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| map_id | Unique identifier for the map revision | Nonempty string | Yes | None | Reject empty ID |
| comp_path | Path to approved comp image | Nonempty string | Yes | None | Must match original comp dimensions |
| comp_width | Original comp width in pixels | Integer >= 1 | Yes | None | Reject dimensions < 1 |
| comp_height | Original comp height in pixels | Integer >= 1 | Yes | None | Reject dimensions < 1 |
| regions_path | Path to `regions.json` file | Nonempty string | Yes | None | Must be valid UTF-8 JSON |
| regions_sha256 | Lowercase SHA-256 of exact `regions.json` bytes | 64-character lowercase hex string | Yes | None | Reject malformed digest |
| output_dir | Fresh directory for overlay, crops, and masked sheets | Nonempty string | Yes | None | Reject reusing an existing populated inspection output directory |
| unresolved_findings | Geometry, occlusion, or painted-material warnings from inspection | Array of strings | Yes | Empty array | Zero findings does not certify crop accuracy |
| status | Inspection state | Choice of `draft`, `inspected`, `ready-for-spec`, or `rejected` | Yes | `draft` | `rejected` when schema or painted-note rules fail |

- **Valid example**: `map_id="map-rev-2"`, `comp_path="comps/hero.png"`, `comp_width=1536`, `comp_height=1024`, `regions_path="regions.json"`, `output_dir="review/map-rev-2"`, `unresolved_findings=[]`, `status="inspected"`.
- **Rejected example**: Re-running `--inspect-map` into an already populated `review/map-rev-1` directory or referencing a downscaled comp width fails validation so stale inspection sheets cannot mask current crops.

## Model definition for MappedRegion

- **Identity**: Identified by `id` inside `RegionMapDocument`.
- **Uniqueness**: Unique `id` per region within `regions.json`.
- **Lifetime**: Created in `regions.json`; evaluated during `--inspect-map` and `comp-spec` measurement; linked into `CompSpec`.
- **Operations**: Define single coordinate box; assign kind and optional container linkage; measure painted pixels.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| id | Stable region identifier | Nonempty string | Yes | None | Reject empty or duplicate IDs |
| kind | Semantic or raster classification | One of `plate`, `image`, `texture`, `text`, `control`, `chrome`, `band` | Yes | None | Reject unknown kind |
| note | Human description of visible region content | Nonempty string (`>= 8` trimmed chars for `band`) | Yes | None | Refuse painted-material words in `note` on `text`, `control`, or `chrome` unless `codeDrawn` is `true` |
| coord_form | Coordinate representation used | Choice of `grid`, `box`, or `pixelBox` | Yes | None | Reject regions supplying zero or more than one coordinate field |
| grid_span | Coarse 10-by-10 span (`A0:J9`) | String matching `^[A-Ja-j][0-9]:[A-Ja-j][0-9]$` or null | Conditional | Null | Present iff `coord_form == "grid"` |
| norm_box | Normalized fractions `{x,y,w,h}` in `[0, 1]` | Object or null | Conditional | Null | Present iff `coord_form == "box"`; must span >= 1 comp pixel |
| pixel_box | Whole-pixel bounds `{x,y,w,h}` within comp frame | Object or null | Conditional | Null | Present iff `coord_form == "pixelBox"`; reject out-of-frame bounds |
| parent_id | Enclosing `container: true` region ID, or null | String or null | No | Null | Must reference an existing region with `is_container == true` |
| is_container | Marks layout container exceeding 25% area | Boolean | No | `false` | Containers never replace children or transfer approval |
| code_drawn | Explicit override allowing painted words in code note | Boolean | No | `false` | Does not suppress `painted-pixels` flag review |
| painted_flag | Whether 64-by-64 window read painted material | Boolean | Yes | `false` | Set `true` when any clause holds: `(colours>=18, soft>=0.44)`, `(colours>=28, soft>=0.38)`, or `colours>=60` |
| painted_colours | Off-segment 4-bit color bin count in winning window | Integer >= 0 or null | No | Null | Null when crop < 2 px or < 64 valid 2x2 samples survive `skip` |
| painted_soft | Mid-tone pixel share in busy 8-by-8 blocks | Number in `[0.0, 1.0]` or null | No | Null | Null when window not scored |

- **Valid example**: `id="hero-copy"`, `kind="text"`, `note="Headline and summary stack"`, `coord_form="grid"`, `grid_span="A1:E4"`, `parent_id="hero-panel"`, `is_container=false`, `code_drawn=false`, `painted_flag=false`.
- **Rejected example**: Region supplying both `grid="A1:E4"` and `box={x:0,y:0.1,w:0.5,h:0.3}`, or `kind="chrome"` with `note="Watercolor illustration backdrop"` and `code_drawn=false`; rejected immediately before writing inspection artifacts.

## Relationships and model diagram

```mermaid
erDiagram
    MobileExtractionRecord ||--o{ MobileTreeNode : "captures at Level 2"
    RegionMapDocument ||--|{ MappedRegion : defines
    MappedRegion ||--o{ MappedRegion : "contains via parentId"
```

- Only a Level 2 `MobileExtractionRecord` owns `MobileTreeNode` children; Level 1 and Level 3 extractions have zero tree nodes.
- Each `RegionMapDocument` owns one or more `MappedRegion` entries; container `MappedRegion` entries group child regions via `parent_id` without replacing child crops.

## State transitions

`MobileExtractionRecord` and `MobileTreeNode` are immutable evidence captures.
`RegionMapDocument` follows an iterative authoring and inspection lifecycle:

```mermaid
stateDiagram-v2
    [*] --> Draft : Author regions.json against comp
    Draft --> Rejected : Duplicate ID, mixed coordinate form, or painted note without codeDrawn
    Draft --> Inspected : Write overlay, crops, and masked sheets in fresh dir
    Inspected --> Draft : Refine bounds or reclassify painted-pixels regions
    Inspected --> ReadyForSpec : Owner or author confirms map geometry
    ReadyForSpec --> [*] : Hand off to comp-spec measurement
```

- Every map edit returns to `Draft` and requires a fresh `output_dir` for the next `Inspected` pass. Inspection crops stay marked comp-derived and never ship as plates.

## Compatibility requirements

- Existing `regions.json` inputs using any single coordinate form (`grid`, `box`, or `pixelBox`) must remain valid for `comp-spec --regions`.
- Painted-material detection thresholds (`PAINTED_WINDOW=64`, clauses `(18, 0.44)`, `(28, 0.38)`, `(60, 0)`, ink distance `> 48`, off-segment `> 24`) must stay unchanged across map inspections.
- Mobile extraction records must remain compatible with the common `CheckResult` envelope across `ios`, `android`, `swift`, `kotlin`, `react-native`, and `flutter`.

## Owner approval

- **Reviewed revision**: Draft 1 (23 December 2026)
- **Decision**: Pending owner review
- **Date**: 2026-12-23
- **Evidence**: Awaiting explicit owner confirmation before technical planning.
