# Data models for in-process mobile tree and lossless frame capture

This document defines the agreed data models for [In-process mobile tree and lossless frame capture](../../features/01-in-process-mobile-capture.md).
Captures use Portable Network Graphics (PNG), Secure Hash Algorithm 256 (SHA-256), and native coordinate units.
Visual assertions use Structural Similarity Index Measure (SSIM) and International Commission on Illumination L*a*b* (CIELAB) metrics in Story 10.
Obtain explicit owner confirmation of all model definitions and diagrams before writing the technical plan.
After approval, link this file from `plans/technicals/01-in-process-mobile-capture/core.md`.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| InProcessMobileSession | Tracks feature-gated activation, platform runtime, and capture limits for one running mobile app | Mobile runtime inspector | L1, L2; Capture synchronized tree and lossless PNG; Keep in-process inspection inactive |
| MobileControlTree | Stores one synchronized native view and accessibility hierarchy from iOS or Android | Mobile runtime inspector | L1; Capture synchronized tree and lossless PNG on iOS and Android |
| SynchronizedLosslessFrame | Stores lossless PNG frame bytes reference, dimensions, SHA-256 digest, and pairing ID | Mobile runtime inspector | L1, L3; Accept lossless PNG frame and reject lossy frame in visual assertions |
| IosAccessibilityAuditDiagnostic | Stores one optional iOS 17+ `performAccessibilityAudit` issue or version unavailability | iOS accessibility bridge | L4; Collect iOS accessibility audit diagnostics on iOS 17+ |

## Model definition for InProcessMobileSession

- **Identity**: Identified by `session_id`.
- **Uniqueness**: One active in-process session per running application instance.
- **Lifetime**: Created when the feature-gated library activates; closed on application termination or explicit detach.
- **Operations**: Activate session; request synchronized capture; run optional iOS accessibility audit; close session.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| session_id | Unique in-process session identifier | Nonempty string | Yes | None | Reject empty or duplicate ID |
| platform | Host mobile operating system (OS) | Choice of `ios` or `android` | Yes | None | Reject non-mobile platforms |
| os_version | Runtime OS version string (for example `17.4` or `14`) | Nonempty string | Yes | None | Reject empty version string |
| feature_enabled | Confirms compile-time inspection feature flag is active | Boolean | Yes | None | Reject session start when `false` |
| capture_timeout_ms | Maximum wait time for one synchronized capture in milliseconds | Integer `>= 100` | No | `5000` | Reject values `< 100` |
| max_png_bytes | Maximum accepted lossless PNG payload size in bytes | Integer `>= 1024` | No | `16777216` | Reject oversized frames with typed error |
| state | Lifecycle state of the session | Choice of `inactive`, `active`, `capturing`, or `closed` | Yes | `inactive` | Reject capture requests unless `active` |

- **Valid example**: `session_id="ios-inproc-01"`, `platform="ios"`, `os_version="17.5"`, `feature_enabled=true`, `capture_timeout_ms=5000`, `max_png_bytes=16777216`, `state="active"`.
- **Rejected example**: `feature_enabled=false` attempting to transition to `active`; rejected immediately so release builds stay isolated.

## Model definition for MobileControlTree

- **Identity**: Identified by `(session_id, capture_id)`.
- **Uniqueness**: One `MobileControlTree` per synchronized capture pass.
- **Lifetime**: Built on `@MainActor` (iOS) or the main thread (Android); immutable once serialized.
- **Operations**: Walk native hierarchy; inspect node roles, labels, bounds, and states; pair with `SynchronizedLosslessFrame`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| capture_id | Shared identifier pairing this tree with its lossless PNG frame | Nonempty string | Yes | None | Reject empty or duplicate `capture_id` |
| session_id | Owning `InProcessMobileSession` identifier | Nonempty string | Yes | None | Must reference an active session |
| platform | Source mobile platform | Choice of `ios` or `android` | Yes | None | Must match owning session platform |
| source_api | Native API route used to walk the tree | Choice of `uikit-main-actor` or `android-decorview-main-thread` | Yes | None | Must match `platform` |
| coordinate_unit | Native coordinate unit for node bounds | Choice of `pt` (iOS) or `px` (Android) | Yes | None | Reject mismatched platform unit |
| scale_factor | Display scale factor (points to pixels on iOS, density on Android) | Number `> 0.0` | Yes | None | Reject zero or negative scale |
| captured_at_ms | Monotonic timestamp in milliseconds from injected clock | Integer `>= 0` | Yes | None | Reject negative timestamps |
| root_node_ids | Ordered top-level `UIWindow` or `Window.decorView` root IDs | Nonempty array of strings | Yes | None | Reject empty root list on visible window |
| node_count | Total count of serialized `MobileTreeNode` entries | Integer `>= 1` | Yes | None | Must equal serialized node array length |

- **Valid example**: `capture_id="cap-0042"`, `session_id="ios-inproc-01"`, `platform="ios"`, `source_api="uikit-main-actor"`, `coordinate_unit="pt"`, `scale_factor=3.0`, `captured_at_ms=12450`, `root_node_ids=["win-0"]`, `node_count=38`.
- **Rejected example**: `platform="android"` with `source_api="uikit-main-actor"` or `scale_factor=0.0`; rejected during tree validation.

## Model definition for SynchronizedLosslessFrame

- **Identity**: Identified by `(session_id, capture_id)`.
- **Uniqueness**: Exactly one `SynchronizedLosslessFrame` per `capture_id`.
- **Lifetime**: Captured in the same main-thread render pass as `MobileControlTree`; immutable once stored.
- **Operations**: Capture PNG via `UIGraphicsImageRenderer` or `PixelCopy.request(...)`; verify PNG signature and digest; pass to Story 10 visual assertions.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| capture_id | Shared identifier matching the paired `MobileControlTree` | Nonempty string | Yes | None | Must match an existing tree `capture_id` |
| session_id | Owning `InProcessMobileSession` identifier | Nonempty string | Yes | None | Must reference the same session |
| capture_api | Native lossless capture route | Choice of `ui-graphics-image-renderer` or `android-pixel-copy` | Yes | None | Reject lossy video or Motion JPEG (MJPEG) routes |
| encoding | Pixel encoding format | Literal `image/png` | Yes | None | Reject any encoding other than `image/png` |
| assertion_eligible | Confirms frame may feed Story 10 visual assertions | Literal `true` | Yes | `true` | Must be `true` only for verified lossless PNG |
| width_px | Rendered frame width in physical pixels | Integer `>= 1` | Yes | None | Reject width `< 1` |
| height_px | Rendered frame height in physical pixels | Integer `>= 1` | Yes | None | Reject height `< 1` |
| byte_len | Exact PNG byte length | Integer `>= 1` | Yes | None | Reject if greater than `max_png_bytes` |
| sha256 | Lowercase SHA-256 digest of exact PNG bytes | 64-character lowercase hex string | Yes | None | Reject malformed digest |
| output_path | File path or artifact reference to PNG bytes | Nonempty string | Yes | None | Reject empty path |

- **Valid example**: `capture_id="cap-0042"`, `session_id="and-inproc-02"`, `capture_api="android-pixel-copy"`, `encoding="image/png"`, `assertion_eligible=true`, `width_px=1080`, `height_px=2400`, `byte_len=412890`, `sha256="9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"`, `output_path="captures/cap-0042.png"`.
- **Rejected example**: `encoding="image/jpeg"` or `capture_api="mjpeg-stream"` submitted to `comp-diff`; rejected with a typed lossless-invariant error.

## Model definition for IosAccessibilityAuditDiagnostic

- **Identity**: Identified by `(capture_id, diagnostic_index)`.
- **Uniqueness**: Unique index within one iOS capture pass.
- **Lifetime**: Created only when optional iOS accessibility auditing runs; immutable once recorded.
- **Operations**: Run `XCUIApplication.performAccessibilityAudit` on iOS 17+; record issue details or explicit `unavailable` status.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| capture_id | Paired iOS capture identifier | Nonempty string | Yes | None | Must reference an iOS capture |
| diagnostic_index | Zero-based sequence index in the audit run | Integer `>= 0` | Yes | None | Reject duplicate index for the same `capture_id` |
| availability | OS API support status | Choice of `available` or `unavailable` | Yes | None | Must be `unavailable` when iOS version `< 17.0` |
| audit_type | Apple audit category (such as contrast, hit region, or dynamic type) | String or null | Conditional | Null | Required when `availability == "available"`; null when `unavailable` |
| description | Short human-readable issue summary or unavailability reason | Nonempty string | Yes | None | Reject empty description |
| element_id | Optional `accessibilityIdentifier` or node ID of the affected control | String or null | No | Null | Null when issue is screen-wide or unavailable |

- **Valid example**: `capture_id="cap-0042"`, `diagnostic_index=0`, `availability="available"`, `audit_type="hitRegion"`, `description="Button hit region is smaller than 44 by 44 points"`, `element_id="btn_submit"`.
- **Rejected example**: `availability="available"` on `os_version="16.4"`; rejected because `performAccessibilityAudit` requires iOS 17 or later.

## Relationships and model diagram

```mermaid
erDiagram
    InProcessMobileSession ||--o{ MobileControlTree : captures
    MobileControlTree ||--|| SynchronizedLosslessFrame : "pairs by capture_id"
    MobileControlTree ||--o{ IosAccessibilityAuditDiagnostic : "augments on iOS 17+"
```

Each `InProcessMobileSession` produces zero or more `MobileControlTree` snapshots.
Each `MobileControlTree` pairs with exactly one `SynchronizedLosslessFrame` using the same `capture_id`.
An iOS `MobileControlTree` may attach zero or more `IosAccessibilityAuditDiagnostic` entries; Android captures attach zero.

## State transitions

`MobileControlTree`, `SynchronizedLosslessFrame`, and `IosAccessibilityAuditDiagnostic` are immutable once written.
`InProcessMobileSession` follows a strict lifecycle:

```mermaid
stateDiagram-v2
    [*] --> Inactive : App boots with feature flag
    Inactive --> Active : Initialize bridge on main thread
    Active --> Capturing : Request synchronized capture
    Capturing --> Active : Emit paired tree and lossless PNG
    Capturing --> Active : Timeout or PixelCopy error recorded
    Active --> Closed : Detach session or app exits
    Closed --> [*]
```

A capture failure returns the session to `Active` and leaves prior captures unchanged.
A closed session rejects all further capture requests.

## Compatibility requirements

- `MobileControlTree` nodes must remain convertible to Story 11 `MobileTreeNode` structures so cross-platform accessibility checks share one schema.
- `SynchronizedLosslessFrame` PNG outputs must feed Story 10 `comp-diff`, SSIM, CIELAB palette diff, and font fingerprinting without conversion loss.
- Injected clocks and configurable limits (`capture_timeout_ms`, `max_png_bytes`) must avoid global time calls or hard-coded constants.

## Owner approval

- **Reviewed revision**: Draft 1 (24 December 2026)
- **Decision**: Scope confirmed by owner on 24 December 2026; data model definitions pending explicit owner review before technical planning
- **Date**: 2026-12-24
- **Evidence**: Owner confirmed Story 12 scope on 24 December 2026; awaiting explicit model lock prior to `plans/technicals/`.
