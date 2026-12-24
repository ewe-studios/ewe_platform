# Data models for shared driver activation and transport

This document defines the domain data models for [Shared driver activation and transport](../../features/01-shared-driver-activation-and-transport.md).
Owner approval is pending before technical exploration begins.
After owner approval, link this document from `plans/technicals/01-shared-driver-activation-and-transport/core.md`.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| Activation state | Records build support and launch activation outcome for one process | Application host | L1, L2, L3 |
| Capability set | Lists protocol version and permitted operations for one session | Shared driver | L3, L4, I2 |
| Driver session | Binds one caller channel to one running application and its handles | Shared driver | L3, L4, L6, I2, I4 |
| Control handle | Scopes one control reference to one session, window, and view revision | Shared driver | L5, L6, I3 |

## Model definition for Activation state

The activation state has one unique `activation_key` per launched application process.
It is unique per process instance and remains immutable for the lifetime of that process.
The application host creates it once at startup and reads it to decide whether to start normal mode, fail startup, or start one driver session.
No operation changes or deletes an activation state after startup.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| activation_key | Process-scoped activation identity | Nonempty string, unique per process | Yes | None | Reject missing, empty, or null values |
| build_support | Whether driver support exists in the build | Choice of `off` or `on` | Yes | None | Reject null or unknown values |
| launch_switch | Whether the caller enables driver launch | Choice of `off` or `on` | No at launch | `off` | Reject explicit null or unknown values |
| outcome | Resulting startup behavior | Choice of `production_normal`, `startup_unavailable_error`, `driver_dormant`, or `driver_active` | Yes | None | Reject combinations that conflict with `build_support` and `launch_switch` |

A missing `launch_switch` defaults to `off`, while an explicit null value fails startup validation.
Only the application host constructs this record at process start.

- **Valid example**: `activation_key = "proc-01"`, `build_support = "on"`, `launch_switch = "on"`, `outcome = "driver_active"`. Startup opens one private driver session.
- **Rejected example**: `activation_key = "proc-02"`, `build_support = "off"`, `launch_switch = "on"`. Startup fails with `unavailable-feature` error, creates zero channels, and leaves application state unstarted.

## Model definition for Capability set

A capability set belongs to one active driver session and uses a unique `capability_set_id`.
Each active session holds exactly one immutable capability set for its full lifetime.
The shared driver creates it when a caller connects, reads it before any operation, and removes it when the session closes.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| capability_set_id | Unique capability record identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| session_id | Owning driver session identity | Nonempty string matching an open session | Yes | None | Reject unknown or closed sessions |
| protocol_version | Negotiated protocol version number | Integer >= 1 | Yes | None | Reject zero, negative, or null values |
| supported_observations | Allowed observation names on this host | Nonempty list of nonempty strings | Yes | None | Reject null or empty lists |
| supported_actions | Allowed input action names on this host | List of nonempty strings | Yes | None | Reject explicit null or unknown action names |
| foreground_activation_permitted | Whether window activation is allowed | Boolean (`true` or `false`) | No on creation | `false` | Reject explicit null values |
| disallowed_operations | Operations always blocked on private channels | Nonempty list including `arbitrary_script_eval` and `unrestricted_file_access` | Yes | None | Reject null or missing mandatory blocks |

A missing `foreground_activation_permitted` defaults to `false`, while an explicit null value is rejected.
Only the shared driver reports capability sets; external callers have read-only access.

- **Valid example**: `capability_set_id = "cap-1"`, `session_id = "sess-1"`, `protocol_version = 1`, `supported_observations = ["control_tree", "bounds"]`, `supported_actions = ["click"]`, `foreground_activation_permitted = false`, `disallowed_operations = ["arbitrary_script_eval", "unrestricted_file_access"]`.
- **Rejected example**: `session_id = "sess-1"`, `protocol_version = 0`, `foreground_activation_permitted = null`. Negotiation fails with invalid-capability error, and no session operations proceed.

## Model definition for Driver session

A driver session uses a unique `session_id` per active connection.
Only one active private session starts when both activation switches are enabled, and it lives until disconnect or process exit.
The shared driver creates it at launch, updates state during negotiation and requests, and removes it with all child resources on close.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| session_id | Unique session identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| activation_key | Reference to active startup record | Nonempty string where `outcome` is `driver_active` | Yes | None | Reject when driver support or launch switch is `off` |
| channel_kind | Private transport mode | Choice of `in_process` or `external_private` | Yes | None | Reject public listeners, null, or unknown values |
| state | Current session lifecycle stage | Choice of `opening`, `capabilities_reported`, `active`, `closing`, or `closed` | No on creation | `opening` | Reject invalid transitions or explicit null values |
| test_pointer_active | Whether the session owns an active pointer | Boolean (`true` or `false`) | No on creation | `true` | Reject explicit null values |
| pending_operation_count | Count of in-flight session requests | Integer >= 0 | No on creation | `0` | Reject negative or explicit null values |

Missing optional fields take their documented defaults, while explicit null values fail validation.
Public accessibility callers cannot open or write a driver session.

- **Valid example**: `session_id = "sess-1"`, `activation_key = "proc-01"`, `channel_kind = "external_private"`, `state = "capabilities_reported"`, `test_pointer_active = true`, `pending_operation_count = 0`.
- **Rejected example**: `session_id = "sess-2"`, `activation_key = "proc-dormant"` (where `launch_switch = "off"`). Creation fails with refused-session error, and zero channels open.

## Model definition for Control handle

A control handle uses a unique `handle_id` issued when resolving a named target.
It belongs strictly to one `session_id`, one `window_name`, and one integer `view_revision`.
The shared driver creates handles during target resolution and reads them during action dispatch.
It marks handles stale when the view updates, and deletes them on session close.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| handle_id | Unique handle identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| session_id | Owning session identity | Nonempty string matching an `active` session | Yes | None | Reject cross-session use or closed sessions |
| window_name | Named target window | Nonempty string | Yes | None | Reject empty, missing, or null values |
| control_name | Named target control inside window | Nonempty string | Yes | None | Reject empty, missing, or null values |
| view_revision | Window view revision at resolution time | Integer >= 1 | Yes | None | Reject mismatch against current revision as stale |
| state | Handle validity status | Choice of `valid`, `stale`, or `released` | No on creation | `valid` | Reject explicit null or unknown states |

A missing `state` defaults to `valid`, while an explicit null value fails creation.
Only the owning session may read or pass a handle.

- **Valid example**: `handle_id = "hdl-7"`, `session_id = "sess-1"`, `window_name = "main"`, `control_name = "submit_btn"`, `view_revision = 3`, `state = "valid"`.
- **Rejected example**: Session B sends `handle_id = "hdl-7"` owned by Session A. Dispatch fails with invalid-session-handle error, and control state remains unchanged.

## Relationships and model diagram

```mermaid
erDiagram
    ActivationState ||--o| DriverSession : permits
    DriverSession ||--|| CapabilitySet : negotiates
    DriverSession ||--o{ ControlHandle : owns
```

One activation state with `driver_active` permits zero or one active driver session.
One driver session owns one capability set and zero or more control handles.
The driver session owns the reference to the activation state, while capability set and control handle each own a reference to `session_id`.
Closing a driver session deletes all owned control handles and invalidates its capability set atomically.

## State transitions

`Activation state` and `Capability set` are immutable after creation; they have no post-creation transitions.

```mermaid
stateDiagram-v2
    [*] --> Opening : Launch with both switches on
    Opening --> CapabilitiesReported : Emit host capability set
    CapabilitiesReported --> Active : Ready for requests
    Active --> Active : Resolve handle or dispatch request
    Active --> Closing : Disconnect or close command
    CapabilitiesReported --> Closing : Disconnect before first request
    Closing --> Closed : Cancel pending work and free resources
    Closed --> Closed : Reject late requests cleanly
```

```mermaid
stateDiagram-v2
    [*] --> Valid : Resolve named control at revision N
    Valid --> Stale : Window advances to revision N+1
    Valid --> Released : Owning session closes
    Stale --> Released : Owning session closes
    Stale --> Stale : Caller reuses stale handle and fails
```

Requests sent before `CapabilitiesReported` fail with capability-ordering error without changing session state.
A second close on `Closed` repeats cleanly as a no-operation.
Reusing a `Stale` or `Released` handle fails cleanly without modifying any control state.

## Compatibility requirements

Existing sessions must preserve capability reporting before the first request when new capabilities are added.
Adding new optional fields to a capability set must keep `foreground_activation_permitted` defaulting to `false`.
Changes to `view_revision` numbering or handle scoping require explicit owner clarification before implementation.

## Owner approval

- **Reviewed revision**: Initial draft
- **Decision**: Pending owner review
- **Date**: Pending
- **Evidence**: Pending explicit owner approval before technical plan authoring
