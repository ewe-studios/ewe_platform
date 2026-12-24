# Data models for live cross-platform validation application

This document defines the domain data models for [Live cross-platform validation application](../../features/04-live-cross-platform-validation-app.md).
Owner approval is pending before technical exploration begins.
After owner approval, link this document from `plans/technicals/04-live-cross-platform-validation-app/core.md`.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| Validation state | Represents one runnable live state in the validation application | Validation application | L1, L2, I2 |
| Live snapshot pair | Links immutable pre-edit and post-edit snapshots for replay comparison | Rule evaluator | L2, I1 |
| Release audit record | Records release-mode verification of traffic, channels, markers, and accessibility | Validation harness | L4, I3 |

## Model definition for Validation state

A validation state uses the composite key `(platform, state_name)` for one running validation application instance.
It lives for the duration of a validation run on a real host application (never a mocked substitute).
The validation application initializes its view state, updates from `failing` to `edited_clear` through isolated input, and reports state to the harness.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| validation_state_id | Unique state record identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| platform | Active host platform under test | Choice of `web_html`, `macos_gpui`, `linux_kiri_gpui`, `android`, or `ios` | Yes | None | Reject `windows` (deferred) or browser substitution for native hosts |
| state_kind | Validation scenario category | Choice of `passing`, `failing`, `edited_clear`, or `missing_evidence` | Yes | None | Reject null or unknown state kinds |
| build_mode | Application build configuration | Choice of `driver_enabled` or `release` | Yes | None | Reject driver session in `release` mode |
| expected_outcome | Expected rule verdict for this view | Choice of `pass`, `fail`, `unknown`, or `not-applicable` | Yes | None | Reject mismatch with `state_kind` |
| defect_kind | Intentional defect name when `failing` | Nonempty string when `state_kind` is `failing`; null otherwise | Conditional | `null` | Reject `failing` without `defect_kind` |
| missing_reason | Expected missing-evidence explanation | Nonempty string when `state_kind` is `missing_evidence`; null otherwise | Conditional | `null` | Reject `missing_evidence` without `missing_reason` |
| is_live_host | Whether a real host UI loop runs | Boolean (always `true`) | Yes | None | Reject `false` (mocked UI prohibited) |

Missing conditional fields default to `null` only when `state_kind` does not require them; explicit null where required fails validation.
Only isolated session input in `driver_enabled` mode transitions a live `failing` view to `edited_clear`.

- **Valid example**: `validation_state_id = "vs-1"`, `platform = "android"`, `state_kind = "failing"`, `build_mode = "driver_enabled"`, `expected_outcome = "fail"`, `defect_kind = "skipped-heading"`, `is_live_host = true`.
- **Rejected example**: `platform = "ios"`, `state_kind = "passing"`, `is_live_host = false`. Validation setup fails with mocked-host error, and no validation evidence is accepted.

## Model definition for Live snapshot pair

A live snapshot pair uses a unique `pair_id` for one before-edit and after-edit comparison.
Snapshot A remains immutable forever once captured, while snapshot B is attached once the live edit finishes.
The rule evaluator creates the pair on snapshot A capture, attaches snapshot B after edit, and reads both for evaluation and deterministic replay.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| pair_id | Unique comparison pair identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| platform | Platform where snapshots were captured | Choice of `web_html`, `macos_gpui`, `linux_kiri_gpui`, `android`, or `ios` | Yes | None | Reject unknown or mismatched platforms |
| snapshot_a_id | Immutable pre-edit snapshot reference | Nonempty string | Yes | None | Reject empty, null, or mutation of snapshot A |
| snapshot_b_id | Immutable post-edit snapshot reference | Nonempty string or null before edit | No at creation | `null` | Reject overwriting an existing non-null `snapshot_b_id` |
| rule_settings_digest | Explicit rule settings identity | Nonempty string | Yes | None | Reject empty or null digests |
| outcome_a_status | Initial verdict on snapshot A | Choice of `fail` or `advisory` | Yes | None | Reject `pass` on a pre-edit failing pair |
| outcome_b_status | Verdict on snapshot B after edit | Choice of `pass` or null before edit | No at creation | `null` | Reject non-pass status when edit claims cleared |
| replay_a_matches_original | Whether replaying snapshot A matches original | Boolean (`true` or `false`) | No at creation | `false` | Must become `true` before pair verification passes |

Missing `snapshot_b_id` and `outcome_b_status` default to `null` until the live edit completes.
Snapshot A cannot be edited, overwritten, or deleted while a pair references it.

- **Valid example**: `pair_id = "pair-3"`, `platform = "macos_gpui"`, `snapshot_a_id = "snap-a3"`, `snapshot_b_id = "snap-b3"`, `rule_settings_digest = "cfg-1"`, `outcome_a_status = "fail"`, `outcome_b_status = "pass"`, `replay_a_matches_original = true`.
- **Rejected example**: Capturing snapshot B mutates `snapshot_a_id` contents so replay returns `pass`. Verification fails with immutable-snapshot violation, and the pair fails audit.

## Model definition for Release audit record

A release audit record uses a unique `audit_id` per release build verification on one platform.
It is immutable once the release audit completes.
The validation harness creates it by running the release build and inspecting traffic, channels, visual markers, and platform accessibility.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| audit_id | Unique release audit identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| platform | Audited target platform | Choice of `web_html`, `macos_gpui`, `linux_kiri_gpui`, `android`, or `ios` | Yes | None | Reject unknown platforms or null |
| tooling_network_request_count | Observed network requests to tooling | Integer >= 0 | Yes | None | Must be `0` for `passed` status |
| open_driver_channel_count | Observed open driver channels | Integer >= 0 | Yes | None | Must be `0` for `passed` status |
| visible_test_marker_count | Observed visible pointers or overlays | Integer >= 0 | Yes | None | Must be `0` for `passed` status |
| normal_accessibility_healthy | Whether standard accessibility works | Boolean (`true` or `false`) | Yes | None | Must be `true` for `passed` status |
| audit_status | Overall release audit verdict | Choice of `passed` or `failed` | Yes | None | Reject `passed` if any count > 0 or accessibility is `false` |

All fields are required with zero defaults and no null values.

- **Valid example**: `audit_id = "aud-2"`, `platform = "linux_kiri_gpui"`, `tooling_network_request_count = 0`, `open_driver_channel_count = 0`, `visible_test_marker_count = 0`, `normal_accessibility_healthy = true`, `audit_status = "passed"`.
- **Rejected example**: `audit_id = "aud-3"`, `platform = "web_html"`, `open_driver_channel_count = 1`, `audit_status = "passed"`. Record validation fails with invalid-release-audit error, and the release audit fails.

## Relationships and model diagram

```mermaid
erDiagram
    ValidationState ||--o{ LiveSnapshotPair : captures
    ValidationState ||--o{ ReleaseAuditRecord : audits
```

A driver-enabled validation state produces zero or more live snapshot pairs across edit checks.
A release-mode validation state produces zero or more release audit records.
Each live snapshot pair and release audit record stores the `platform` and links to its validation run.
Deleting a validation state never overwrites archived snapshot A records.

## State transitions

`Release audit record` is immutable once recorded.

```mermaid
stateDiagram-v2
    [*] --> Failing : Launch failing validation view
    Failing --> EditedClear : Apply live edit via isolated input
    [*] --> Passing : Launch passing validation view
    [*] --> MissingEvidence : Launch missing-evidence view
```

```mermaid
stateDiagram-v2
    [*] --> SnapshotACaptured : Capture failing snapshot A
    SnapshotACaptured --> SnapshotBCaptured : Edit view and capture snapshot B
    SnapshotBCaptured --> ReplayVerified : Replay snapshot A and match original finding
```

Capturing `SnapshotBCaptured` never alters `SnapshotACaptured`.
If live edit fails to clear the defect, `SnapshotBCaptured` does not advance to `ReplayVerified` and leaves `snapshot_a_id` untouched.

## Compatibility requirements

Activating Windows validation in the future must add `windows` to `platform` choices without weakening non-mocked `is_live_host` enforcement on existing platforms.
All future release audits must keep zero-tolerance counts for tooling requests, driver channels, and visible test markers.
Changes to the set of required validation states require explicit owner approval.

## Owner approval

- **Reviewed revision**: Initial draft
- **Decision**: Pending owner review
- **Date**: Pending
- **Evidence**: Pending explicit owner approval before technical plan authoring
