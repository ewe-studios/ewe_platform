# Data models for responsive accessibility, user preferences, and interaction checks

This document defines the agreed data models for [Responsive accessibility, user preferences, and interaction checks](../../features/02-responsive-accessibility-and-preferences.md).
Models separate Cascading Style Sheets (CSS) pixels, points, and density-independent pixels, and link Portable Network Graphics (PNG) evidence frames.
Obtain explicit owner confirmation of all model definitions and diagrams before writing the technical plan.
After approval, link this file from `plans/technicals/02-responsive-accessibility-and-preferences/core.md`.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| TouchTargetMeasurement | Records runtime target bounds, spacing, native unit, and hit-test verification | Responsive auditor | L1; Measure touch targets in distinct host units |
| PreferencePassSnapshot | Captures appearance mode, text scale, reduced motion, clipping, and contrast results | Preference auditor | L2, L3; Test enlarged text scaling; Switch light and dark; Honor reduced motion |
| InteractionPerformanceRow | Tracks one audited interaction or performance category against host budget | Performance auditor | L4; Measure interaction budgets, rapid taps, and runtime errors |
| ReloadCacheDiagnostic | Separates normal and hard reload cache diagnostics and asset versions | Performance auditor | L4; Separate cold, warm, normal reload, and hard reload cache diagnostics |

## Model definition for TouchTargetMeasurement

- **Identity**: Identified by `(run_id, target_id, viewport_or_device)`.
- **Uniqueness**: One measurement per interactive control under one host configuration.
- **Lifetime**: Created from runtime accessibility bounds and live hit tests; immutable once scored.
- **Operations**: Measure bounds and spacing; execute center and edge hit tests; evaluate platform minimum; read result.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| target_id | Interactive control identifier | Nonempty string | Yes | None | Reject empty ID |
| platform | Host platform | Choice of `web`, `ios`, `android`, `macos-gpui`, `linux-gpui-kiri` | Yes | None | Reject unknown platform |
| unit | Native measurement unit | Choice of `css-px`, `pt`, or `dp` | Yes | None | `web` requires `css-px`; `ios` requires `pt`; `android` requires `dp` |
| width | Measured runtime target width in `unit` | Number >= 0.0 | Yes | None | Reject negative values |
| height | Measured runtime target height in `unit` | Number >= 0.0 | Yes | None | Reject negative values |
| spacing_gap | Nearest edge clearance to adjacent target in `unit` | Number >= 0.0 or null | No | Null | Android requires `>= 8.0` dp; Web spacing check uses 24 px circle clearance |
| minimum_required | Platform minimum side length in `unit` | Number (`24.0` or `44.0` CSS px, `44.0` pt, `48.0` dp) | Yes | None | Must match host rule and conformance level |
| hit_test_verified | Whether center and edge hits delivered receipts | Boolean | Yes | None | Must be `true` to pass; declared padding alone fails verification (`unknown` or `fail`) |
| exception_applied | Web Content Accessibility Guidelines (WCAG) exception name if used | String or null | No | Null | Allowed only for documented Web exceptions |
| status | Target check verdict | Choice of `pass`, `fail`, or `unknown` | Yes | None | `unknown` if runtime bounds or hit tests are unavailable |

- **Units and precision**: Never convert or merge `css-px`, `pt`, and `dp` across rows; measurements use floating-point layout units to 2 decimals.
- **Valid example**: `target_id="save-fab"`, `platform="android"`, `unit="dp"`, `width=56.0`, `height=56.0`, `spacing_gap=16.0`, `minimum_required=48.0`, `hit_test_verified=true`, `exception_applied=null`, `status="pass"`.
- **Rejected example**: `platform="ios"`, `unit="css-px"`, `hit_test_verified=false`, `status="pass"`; rejected because iOS must use `pt` and declared CSS/source padding without hit-test verification cannot pass.

## Model definition for PreferencePassSnapshot

- **Identity**: Identified by `(pass_id, platform, device_or_viewport)`.
- **Uniqueness**: One snapshot per unique `(appearance_mode, text_scale_setting, reduced_motion_enabled)` test matrix cell.
- **Lifetime**: Created after toggling host preferences and capturing layout tree and screenshot; immutable.
- **Operations**: Apply host preferences; capture screenshot and bounds; evaluate clipping, contrast, and motion fallback.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| pass_id | Unique preference pass identifier | Nonempty string | Yes | None | Reject empty ID |
| platform | Tested host surface | Choice of `web`, `ios`, `android`, `macos-gpui`, `linux-gpui-kiri` | Yes | None | Reject unknown platform |
| appearance_mode | Active color scheme | Choice of `light` or `dark` | Yes | None | Reject unknown appearance |
| text_scale_setting | Active font scaling label or factor | Nonempty string (e.g. `default`, `font_scale=1.3`, `AXLarge`) | Yes | None | Must reflect actual applied device or browser setting |
| reduced_motion_enabled | Whether reduced motion is active | Boolean | Yes | `false` | Reject non-boolean values |
| clipped_controls | Control IDs truncated or overlapping at this scale | Array of strings | Yes | Empty array | Any non-empty list fails text-scaling pass |
| contrast_failures | Control IDs failing contrast in this appearance | Array of strings | Yes | Empty array | Any non-empty list fails theme pass |
| motion_preserved_state | Whether state update and hierarchy stay visible under reduced motion | Boolean | Conditional | `true` | Required when `reduced_motion_enabled` is `true`; fails if `false` |
| screenshot_path | Relative path to rendered frame PNG | Nonempty string or null | No | Null | Required when claiming rendered visual proof |
| status | Preference check verdict | Choice of `pass`, `fail`, or `unknown` | Yes | None | `unknown` when simulator/device setting or frame capture could not run |

- **Valid example**: `pass_id="pref-android-dark-130"`, `platform="android"`, `appearance_mode="dark"`, `text_scale_setting="font_scale=1.3"`, `reduced_motion_enabled=true`, `clipped_controls=[]`, `contrast_failures=[]`, `motion_preserved_state=true`, `screenshot_path="evidence/android-dark-130.png"`, `status="pass"`.
- **Rejected example**: `appearance_mode="dark"`, `screenshot_path=null`, `status="pass"` claiming rendered dark-mode contrast; rejected because contrast without a rendered screenshot must be `unknown`.

## Model definition for InteractionPerformanceRow

- **Identity**: Identified by `(category, host_condition, revision)`.
- **Uniqueness**: One row per `(category, host_condition)` combination in an audit report.
- **Lifetime**: Created from raw performance traces and driver receipts; retained alongside raw data files; immutable.
- **Operations**: Collect workload trace; compute statistics; compare against host budget; emit row.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| category | Audited user-impact category | One of `interaction-area`, `rapid-interaction`, `response-time`, `startup-and-reload`, `resource-consumption`, `sustained-interaction`, `runtime-errors` | Yes | None | Reject unknown category |
| host_condition | Exact host, browser/device version, build mode, and warm/cold state | Nonempty string | Yes | None | Reject missing condition description |
| platform | Host platform | Choice of `web`, `ios`, `android`, `macos-gpui`, `linux-gpui-kiri` | Yes | None | Reject unknown platform |
| command_used | Exact command that produced the trace | Nonempty string | Yes | None | Reject missing command |
| exit_code | Process exit code | Integer | Yes | None | Non-zero exit requires failure or `unknown` explanation |
| sample_count | Number of measured samples | Integer >= 0 | Yes | None | `0` forces `unknown` or `not-applicable` |
| p95_ms | 95th-percentile latency in milliseconds, or null | Number >= 0.0 or null | No | Null | Missing differs from `0.0`; required for timing rows |
| max_ms | Maximum latency in milliseconds, or null | Number >= 0.0 or null | No | Null | Required when `p95_ms` is present |
| timeout_count | Number of timed-out operations | Integer >= 0 | Yes | `0` | Reject negative counts |
| state_correct | Whether final UI state matched last requested input | Boolean | Yes | None | Row fails if `false` even when `p95_ms` is within budget |
| budget_rule | Approved project budget statement | Nonempty string | Yes | None | Reject unstated budget |
| result | Audit row outcome | Choice of `pass`, `fail`, `unknown`, or `not-applicable` | Yes | None | `unknown` if measurements missing; `not-applicable` requires explicit reason |
| raw_values_path | Relative path to raw timing or trace artifact | Nonempty string or null | Conditional | Null | Required when `result` is `pass` or `fail` |

- **Units and precision**: Latencies are measured in milliseconds (`ms`) on one monotonic clock where supported.
- **Valid example**: `category="response-time"`, `host_condition="Local browser, warm profile, 100 selections"`, `sample_count=100`, `p95_ms=118.0`, `max_ms=129.0`, `timeout_count=0`, `state_correct=true`, `budget_rule="<= 120 ms p95"`, `result="pass"`, `raw_values_path="evidence/response-100.json"`.
- **Rejected example**: `category="rapid-interaction"`, `p95_ms=45.0`, `state_correct=false`, `result="pass"`; rejected because dropped or misordered final selection violates behavior correctness regardless of timing.

## Model definition for ReloadCacheDiagnostic

- **Identity**: Identified by `(target_url, reload_kind, asset_version, run_id)`.
- **Uniqueness**: Separate rows for `normal-reload` and `hard-reload` (never combined, and never mixed with standalone `HEAD` probes).
- **Lifetime**: Captured during browser reload profiling; retained in performance evidence; immutable.
- **Operations**: Record browser network reload entry; read cache headers, sizes, and loaded version.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| target_url | Loaded resource Uniform Resource Locator (URL) | Nonempty string | Yes | None | Reject empty URL |
| reload_kind | Browser reload method | Choice of `normal-reload`, `hard-reload`, or `head-probe` | Yes | None | Keep `head-probe` strictly separate from browser load rows |
| cache_source | Where bytes came from | Choice of `network`, `disk-cache`, `memory-cache`, `service-worker`, or `unknown` | Yes | None | Reject empty cache source |
| http_status | Hypertext Transfer Protocol (HTTP) response status | Integer `100..599` | Yes | None | Reject invalid status codes |
| cache_policy | Effective `Cache-Control` policy string | String or null | No | Null | Null indicates no explicit cache header |
| validators | `ETag` and `Last-Modified` validator strings | Object `{etag: string or null, last_modified: string or null}` | Yes | `{etag:null,last_modified:null}` | Preserve exact header values |
| wire_bytes | Compressed bytes transferred over wire | Integer >= 0 | Yes | None | Reject negative byte counts |
| decoded_bytes | Uncompressed payload bytes | Integer >= 0 | Yes | None | Reject negative byte counts |
| asset_version | Loaded build or asset revision tag | Nonempty string | Yes | None | Flag stale version mismatch across reload |

- **Valid example**: `target_url="http://localhost:8080/app.wasm"`, `reload_kind="normal-reload"`, `cache_source="disk-cache"`, `http_status=200`, `wire_bytes=0`, `decoded_bytes=842100`, `asset_version="rev-abc123"`.
- **Rejected example**: Merging a `head-probe` result into a `normal-reload` row to claim browser load cache freshness fails diagnostic validation and leaves the reload row marked `unknown`.

## Relationships and model diagram

```mermaid
erDiagram
    TouchTargetMeasurement }o--|| PreferencePassSnapshot : "measured under"
    PreferencePassSnapshot ||--o{ InteractionPerformanceRow : "informs budget audit"
    InteractionPerformanceRow ||--o{ ReloadCacheDiagnostic : "details startup and reload"
```

- Every `TouchTargetMeasurement` links to a host scale and appearance state captured by `PreferencePassSnapshot`.
- `InteractionPerformanceRow` records of category `startup-and-reload` reference one or more `ReloadCacheDiagnostic` rows separating normal and hard reloads.

## State transitions

`TouchTargetMeasurement`, `PreferencePassSnapshot`, `InteractionPerformanceRow`, and `ReloadCacheDiagnostic` are immutable measurement records once written.
A preference audit cycle moves through distinct host configurations before restoring initial device settings:

```mermaid
stateDiagram-v2
    [*] --> BaselineRead : Record initial device theme and scale
    BaselineRead --> PreferenceApplied : Toggle dark mode, scale, or reduced motion
    PreferenceApplied --> Measured : Capture bounds, frames, and timing traces
    Measured --> Restored : Restore baseline device settings
    PreferenceApplied --> Unknown : Setting command fails or device detaches
    Restored --> [*] : Emit immutable snapshots and rows
```

- Baseline device settings (`uimode night`, `font_scale`, Simulator appearance) are always restored before completing the pass.

## Compatibility requirements

- Host target rules (`24` or `44` CSS px on Web, `44` pt on iOS, `48` dp on Android) stay parameterized per platform. Future conformance tiers extend cleanly without mixing units.
- Existing `interaction-and-performance.md` table rows map directly to `InteractionPerformanceRow` fields without dropping raw trace links.

## Owner approval

- **Reviewed revision**: Draft 1 (23 December 2026)
- **Decision**: Pending owner review
- **Date**: 2026-12-23
- **Evidence**: Awaiting explicit owner confirmation before technical planning.
