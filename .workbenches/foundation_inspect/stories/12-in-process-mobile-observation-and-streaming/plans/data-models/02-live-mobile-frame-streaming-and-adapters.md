# Data models for live mobile frame streaming and out-of-process adapters

This document defines the agreed data models for [Live mobile frame streaming and out-of-process adapters](../../features/02-live-mobile-frame-streaming-and-adapters.md).
Live observation uses Frames Per Second (FPS) limits and Motion JPEG (MJPEG) or compressed preview frames while visual assertions require Portable Network Graphics (PNG).
Out-of-process adapters use Unique Device Identifier (UDID) and Android Debug Bridge (ADB) serial selectors.
Obtain explicit owner confirmation of all model definitions and diagrams before writing the technical plan.
After approval, link this file from `plans/technicals/02-live-mobile-frame-streaming-and-adapters/core.md`.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| LiveFrameStreamConfig | Holds configurable FPS cap, byte cap, scale, and drop-oldest queue depth | Mobile stream controller | L1, L3; Stream throttled observation frames; Drop oldest queued observation frame |
| LiveStreamFrame | Represents one observation-only frame with sequence number and `assertion_eligible = false` | Mobile stream controller | L1, L2; Reject live stream frames in visual assertions |
| ExternalMobileAdapterConfig | Selects one opt-in host tool adapter, explicit device target, and timeouts | External adapter bridge | L4; Capture out-of-process mobile evidence through opt-in host adapters |
| AdapterCaptureReceipt | Records out-of-process adapter output path, encoding, eligibility, and availability status | External adapter bridge | L2, L4; Capture out-of-process mobile evidence through opt-in host adapters |

## Model definition for LiveFrameStreamConfig

- **Identity**: Identified by `stream_id`.
- **Uniqueness**: One active stream configuration per open live observation channel.
- **Lifetime**: Created when a caller starts live streaming; immutable while the stream runs; discarded on stop.
- **Operations**: Validate config limits; start `CADisplayLink` or `Choreographer.FrameCallback`; stop stream.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| stream_id | Unique live stream identifier | Nonempty string | Yes | None | Reject empty or duplicate ID |
| session_id | Owning `InProcessMobileSession` identifier | Nonempty string | Yes | None | Must reference an active session |
| platform | Mobile operating system (OS) | Choice of `ios` or `android` | Yes | None | Reject non-mobile platforms |
| pacing_source | Native frame callback source | Choice of `ca-display-link` (iOS) or `choreographer` (Android) | Yes | None | Forbid `replay-kit` and `media-projection` |
| max_fps | Maximum emitted frames per second | Integer `1..=60` | No | `10` | Reject `0` or values `> 60` |
| scale_factor | Downscale factor for observation previews | Number in `(0.1, 1.0]` | No | `0.5` | Reject values `<= 0.1` or `> 1.0` |
| max_frame_bytes | Maximum serialized byte size per observation frame | Integer `>= 4096` | No | `2097152` | Drop or reject frames above cap |
| max_queued_frames | Bounded queue depth before drop-oldest activates | Integer `>= 1` | No | `2` | Reject `0` or unbounded queue |
| preview_encoding | Observation frame encoding | Choice of `image/jpeg`, `video/mjpeg`, or `image/png` | No | `image/jpeg` | All live stream frames stay observation-only |

- **Valid example**: `stream_id="live-ios-01"`, `session_id="ios-inproc-01"`, `platform="ios"`, `pacing_source="ca-display-link"`, `max_fps=10`, `scale_factor=0.5`, `max_frame_bytes=2097152`, `max_queued_frames=2`, `preview_encoding="image/jpeg"`.
- **Rejected example**: `pacing_source="replay-kit"` or `max_queued_frames=0`; rejected because in-process streaming forbids OS consent APIs and unbounded queues.

## Model definition for LiveStreamFrame

- **Identity**: Identified by `(stream_id, sequence_no)`.
- **Uniqueness**: Strictly increasing `sequence_no` within one `stream_id`.
- **Lifetime**: Emitted from `CADisplayLink` or `Choreographer.FrameCallback`; dropped if queue overflows; consumed by live observers only.
- **Operations**: Emit frame; drop oldest on lag; display in observer; reject in visual assertions.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| stream_id | Owning `LiveFrameStreamConfig` identifier | Nonempty string | Yes | None | Must match active stream |
| sequence_no | Monotonic frame counter starting at `0` | Integer `>= 0` | Yes | None | Reject non-increasing sequence |
| captured_at_ms | Monotonic timestamp in milliseconds from injected clock | Integer `>= 0` | Yes | None | Reject negative timestamps |
| encoding | Observation frame encoding | Choice of `image/jpeg`, `video/mjpeg`, or `image/png` | Yes | None | Reject unknown MIME type |
| assertion_eligible | Marks whether frame can feed Story 10 visual assertions | Literal `false` | Yes | `false` | Reject `true`; live stream frames never feed assertions |
| width_px | Emitted preview width in pixels | Integer `>= 1` | Yes | None | Reject `< 1` |
| height_px | Emitted preview height in pixels | Integer `>= 1` | Yes | None | Reject `< 1` |
| byte_len | Serialized payload length in bytes | Integer `>= 1` | Yes | None | Must not exceed `max_frame_bytes` |
| dropped_before_this | Cumulative count of older frames dropped due to lag | Integer `>= 0` | Yes | `0` | Reject negative counts |

- **Valid example**: `stream_id="live-and-01"`, `sequence_no=14`, `captured_at_ms=28400`, `encoding="image/jpeg"`, `assertion_eligible=false`, `width_px=540`, `height_px=1200`, `byte_len=48120`, `dropped_before_this=2`.
- **Rejected example**: Setting `assertion_eligible=true` on a `LiveStreamFrame` or passing it to `comp-diff`; rejected immediately by the lossless PNG invariant gate.

## Model definition for ExternalMobileAdapterConfig

- **Identity**: Identified by `adapter_id`.
- **Uniqueness**: One configuration per opt-in out-of-process adapter binding.
- **Lifetime**: Created only when a caller opts into an external host tool; closed when `InspectionSession` disconnects.
- **Operations**: Probe host tool availability; bind `foundation_mobile` and `InspectionSession`; execute out-of-process capture or stream.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| adapter_id | Unique adapter binding identifier | Nonempty string | Yes | None | Reject empty or duplicate ID |
| adapter_kind | Selected opt-in host tool | Choice of `xcrun-simctl-io`, `xctest-attachment-bridge`, `pymobiledevice3`, `dadb-adb-screencap`, or `scrcpy-server` | Yes | None | Reject unknown adapter kind |
| platform | Target mobile OS | Choice of `ios` or `android` | Yes | None | Must match `adapter_kind` platform |
| device_id | Explicit iOS Simulator or device UDID, or Android ADB serial | Nonempty string | Yes | None | Reject empty or ambiguous `booted` target |
| mode | Adapter operation mode | Choice of `lossless-snapshot` or `observation-stream` | Yes | None | `scrcpy-server` allows only `observation-stream` |
| command_timeout_ms | Host adapter timeout in milliseconds | Integer `>= 500` | No | `15000` | Reject values `< 500` |
| opt_in_confirmed | Confirms caller explicitly enabled out-of-process tooling | Literal `true` | Yes | None | Reject implicit fallback without opt-in |

- **Valid example**: `adapter_id="ext-ios-01"`, `adapter_kind="xcrun-simctl-io"`, `platform="ios"`, `device_id="A1B2C3D4-E5F6-7890-ABCD-1234567890EF"`, `mode="lossless-snapshot"`, `command_timeout_ms=15000`, `opt_in_confirmed=true`.
- **Rejected example**: `adapter_kind="scrcpy-server"` with `mode="lossless-snapshot"` or missing `device_id`; rejected because `scrcpy-server` emits lossy video streams and every external adapter needs an explicit target ID.

## Model definition for AdapterCaptureReceipt

- **Identity**: Identified by `(adapter_id, receipt_id)`.
- **Uniqueness**: One receipt per executed out-of-process adapter action.
- **Lifetime**: Emitted after an opt-in adapter runs; immutable once stored.
- **Operations**: Record adapter result; verify PNG encoding before visual assertions; surface `unknown` when host tool is absent.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| receipt_id | Unique receipt identifier | Nonempty string | Yes | None | Reject empty or duplicate ID |
| adapter_id | Owning `ExternalMobileAdapterConfig` identifier | Nonempty string | Yes | None | Must reference an existing adapter config |
| adapter_kind | Host adapter that produced the receipt | Choice of `xcrun-simctl-io`, `xctest-attachment-bridge`, `pymobiledevice3`, `dadb-adb-screencap`, or `scrcpy-server` | Yes | None | Must match owning config |
| device_id | Explicit UDID or ADB serial used | Nonempty string | Yes | None | Must match owning config |
| status | Execution result | Choice of `ok`, `unknown`, or `failed` | Yes | None | Return `unknown` with tool name when host tool is unavailable |
| encoding | Output encoding when `status == "ok"` | Choice of `image/png`, `video/h264`, `video/mjpeg`, or null | Conditional | Null | Required when `status == "ok"`; null otherwise |
| assertion_eligible | Whether output may enter Story 10 visual assertions | Boolean | Yes | `false` | `true` only when `status == "ok"` and `encoding == "image/png"` |
| output_path | Saved PNG path or stream endpoint when `status == "ok"` | String or null | Conditional | Null | Required for lossless snapshots when `status == "ok"` |
| detail | Diagnostic message or missing-tool note | Nonempty string | Yes | None | Must name the missing tool when `status == "unknown"` |

- **Valid example**: `receipt_id="rcpt-09"`, `adapter_id="ext-and-02"`, `adapter_kind="dadb-adb-screencap"`, `device_id="emulator-5554"`, `status="ok"`, `encoding="image/png"`, `assertion_eligible=true`, `output_path="captures/emulator-5554.png"`, `detail="Captured lossless PNG via adb screencap"`.
- **Rejected example**: `adapter_kind="scrcpy-server"`, `encoding="video/h264"`, `assertion_eligible=true`; rejected because lossy video outputs never qualify for visual assertions.

## Relationships and model diagram

```mermaid
erDiagram
    LiveFrameStreamConfig ||--o{ LiveStreamFrame : emits
    ExternalMobileAdapterConfig ||--o{ AdapterCaptureReceipt : produces
```

Each `LiveFrameStreamConfig` emits zero or more `LiveStreamFrame` items over a bounded drop-oldest channel.
Each `ExternalMobileAdapterConfig` produces zero or more `AdapterCaptureReceipt` records through `foundation_mobile` and `InspectionSession`.

## State transitions

`LiveStreamFrame` and `AdapterCaptureReceipt` are immutable records.
A live frame stream follows a bounded streaming lifecycle:

```mermaid
stateDiagram-v2
    [*] --> Stopped : Stream config validated
    Stopped --> Streaming : Register CADisplayLink or Choreographer
    Streaming --> Streaming : Emit frame or drop oldest on lag
    Streaming --> Stopped : Unregister callback and flush queue
    Stopped --> [*]
```

Stopping a stream always removes the platform frame callback and leaves prior lossless PNG captures untouched.

## Compatibility requirements

- Every opt-in adapter must implement the existing `foundation_mobile` and `InspectionSession` traits without changing Story 11 extraction records.
- Live stream backpressure and rate limits must remain configurable fields on `LiveFrameStreamConfig`, never hard-coded constants.
- Visual assertion pipelines from Story 10 must reject any frame with `assertion_eligible = false` regardless of whether it came from an in-process stream or `scrcpy-server`.

## Owner approval

- **Reviewed revision**: Draft 1 (24 December 2026)
- **Decision**: Scope confirmed by owner on 24 December 2026; data model definitions pending explicit owner review before technical planning
- **Date**: 2026-12-24
- **Evidence**: Owner confirmed Story 12 scope on 24 December 2026; awaiting explicit model lock prior to `plans/technicals/`.
