# Data models for host accessibility and isolated input

This document defines the domain data models for [Host accessibility and isolated input](../../features/02-host-accessibility-and-isolated-input.md).
Owner approval is pending before technical exploration begins.
After owner approval, link this document from `plans/technicals/02-host-accessibility-and-isolated-input/core.md`.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| Control node | Describes one discovered visible control and its redacted state | Host adapter | L1, L2, L5, I1, I4 |
| Geometry record | Stores layout bounds and separate hit region for one control | Host adapter | L1, L5 |
| Semantic mismatch | Records conflict between authored metadata and platform accessibility | Shared driver | L2 |
| Action receipt | Records one isolated input or activation attempt and its effect | Shared driver | L3, L4, L5, I2, I3 |
| Platform verification status | Tracks active versus deferred verification state per host | Shared driver | L5 |

## Model definition for Control node

A control node uses the composite identity `(window_name, node_id)` within one discovery response.
It exists only as an immutable snapshot record of visible controls in one named window.
The host adapter creates control nodes during discovery without moving focus or reading unrelated windows, and the caller reads them.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| node_id | Control identity within the window | Nonempty string | Yes | None | Reject duplicates in one window, empty, or null values |
| window_name | Named target window | Nonempty string | Yes | None | Reject unrelated windows, empty, or null values |
| parent_node_id | Parent control identity | Nonempty string or null for root | No for root | `null` | Reject cycles or unknown non-null parent references |
| author_name | Authored control name | Nonempty string or null | No | `null` | Reject empty non-null strings |
| computed_name | Platform computed accessible name | String (may be empty) | Yes | None | Reject explicit null values |
| role | Platform accessibility role | Nonempty string | Yes | None | Reject empty or null values |
| supported_actions | Actions exposed by the control | List of nonempty strings | Yes | None | Reject explicit null values |
| states | Current accessibility state flags | List of nonempty strings | Yes | None | Reject explicit null values |
| focus_order_index | Position in window focus order | Integer >= 0 or null | No | `null` | Reject negative values |
| is_active_descendant | Whether node is active descendant | Boolean (`true` or `false`) | No | `false` | Reject explicit null values |
| is_private_secret | Whether node holds secret user input | Boolean (`true` or `false`) | No | `false` | Reject explicit null values |
| redacted_value | Redacted text when `is_private_secret` is true | Fixed mask string when secret; null otherwise | Conditional | `null` | Reject unredacted secret values |
| platform | Active host platform identifier | Choice of `web_html`, `macos_gpui`, `linux_kiri_gpui`, `android`, or `ios` | Yes | None | Reject `windows` until active, or unknown values |

Missing optional fields take their documented defaults, while explicit null values on required fields fail validation.
Discovery requires an active driver session and never writes focus or window order.

- **Valid example**: `node_id = "n-4"`, `window_name = "login"`, `parent_node_id = "n-1"`, `author_name = "password"`, `computed_name = "Password"`, `role = "textbox"`, `supported_actions = ["type_text"]`, `states = ["editable"]`, `is_private_secret = true`, `redacted_value = "[REDACTED]"`, `platform = "macos_gpui"`.
- **Rejected example**: `node_id = "n-4"`, `is_private_secret = true`, `redacted_value = "hunter2"`. Discovery validation fails with secret-exposure error, and the unredacted report is discarded.

## Model definition for Geometry record

A geometry record uses `node_id` as its identity and maps 1-to-1 to a control node in the same window.
It is immutable for one discovery snapshot.
The host adapter creates it alongside the control node, and callers read it to compare layout bounds and hit regions.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| node_id | Control node identity | Nonempty string matching a control node | Yes | None | Reject duplicates or orphan nodes |
| bounds_x | Layout left coordinate | Finite number | Yes | None | Reject non-finite or null values |
| bounds_y | Layout top coordinate | Finite number | Yes | None | Reject non-finite or null values |
| bounds_width | Layout width | Finite number >= 0 | Yes | None | Reject negative, non-finite, or null values |
| bounds_height | Layout height | Finite number >= 0 | Yes | None | Reject negative, non-finite, or null values |
| origin | Coordinate origin space | Choice of `window_client` or `screen_viewport` | Yes | None | Reject null or unknown values |
| scale_factor | Display scale multiplier | Finite number > 0 | Yes | None | Reject zero, negative, or null values |
| units | Coordinate measurement unit | Choice of `logical_points` or `physical_pixels` | Yes | None | Reject null or unknown values |
| hit_region_x | Hit target left coordinate | Finite number | Yes | None | Reject non-finite or null values |
| hit_region_y | Hit target top coordinate | Finite number | Yes | None | Reject non-finite or null values |
| hit_region_width | Hit target width | Finite number >= 0 | Yes | None | Reject negative, non-finite, or null values |
| hit_region_height | Hit target height | Finite number >= 0 | Yes | None | Reject negative, non-finite, or null values |

All coordinates and dimensions use the declared `origin`, `scale_factor`, and `units`.
Neither bounds nor hit region fields allow implicit defaults or explicit null values.

- **Valid example**: `node_id = "n-4"`, `bounds_x = 10.0`, `bounds_y = 20.0`, `bounds_width = 120.0`, `bounds_height = 32.0`, `origin = "window_client"`, `scale_factor = 2.0`, `units = "logical_points"`, `hit_region_x = 6.0`, `hit_region_y = 16.0`, `hit_region_width = 128.0`, `hit_region_height = 40.0`.
- **Rejected example**: `node_id = "n-4"`, `scale_factor = 0.0`, `units = null`. Geometry creation fails with invalid-geometry error, and no partial record is emitted.

## Model definition for Semantic mismatch

A semantic mismatch uses `mismatch_id` and is unique per `(node_id, mismatch_kind)` in one discovery result.
It is immutable once produced during control discovery.
The shared driver creates it by comparing authored metadata with platform accessibility output, and callers read it.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| mismatch_id | Unique mismatch identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| node_id | Target control node identity | Nonempty string matching a control node | Yes | None | Reject unknown control node |
| mismatch_kind | Kind of semantic disagreement | Choice of `missing_accessible_name`, `role_conflict`, or `name_conflict` | Yes | None | Reject null or unknown values |
| authored_declaration | Authored metadata value | Nonempty string | Yes | None | Reject empty or null values |
| platform_value | Platform accessibility value | String (empty when missing) | Yes | None | Reject explicit null values |

All fields are mandatory with no defaults and no null values.

- **Valid example**: `mismatch_id = "mm-1"`, `node_id = "n-2"`, `mismatch_kind = "role_conflict"`, `authored_declaration = "button"`, `platform_value = "generic_group"`.
- **Rejected example**: `mismatch_id = "mm-1"`, `node_id = "n-2"`, `authored_declaration = null`. Mismatch creation fails with invalid-mismatch error, leaving the node report without corrupt entries.

## Model definition for Action receipt

An action receipt uses a unique `receipt_id` per isolated input or foreground activation request.
It lives for the duration of the driver session and records whether the action changed state safely.
The shared driver creates it on dispatch, updates it on completion or cancellation, and returns it to the caller.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| receipt_id | Unique receipt identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| session_id | Owning driver session identity | Nonempty string matching an active session | Yes | None | Reject unknown or closed sessions |
| window_name | Named target window | Nonempty string | Yes | None | Reject empty or null values |
| target_control_name | Target control or window name | Nonempty string | Yes | None | Reject empty or null values |
| action_kind | Requested operation kind | Choice of `hover`, `click`, `double_click`, `secondary_click`, `drag`, `scroll`, `type_text`, `cancel_gesture`, or `foreground_activation` | Yes | None | Reject unknown or null values |
| delivered_event_count | Number of window-scoped events sent | Integer >= 0 | Yes | None | Reject negative or null values |
| held_buttons_released | Whether drag buttons were released | Boolean (`true` or `false`) | No | `true` | Reject explicit null values |
| observed_state_change | Recorded post-action state delta | Nonempty string when `status` is `succeeded`; null otherwise | Conditional | `null` | Reject `succeeded` without an observed state change |
| status | Final outcome of the request | Choice of `dispatched`, `succeeded`, `canceled`, `denied_capability`, `deferred_platform`, or `failed` | No on creation | `dispatched` | Reject invalid transitions or explicit null values |
| error_code | Reason for non-success status | Nonempty string when denied, deferred, or failed; null otherwise | Conditional | `null` | Reject denied or deferred status without error code |
| foreground_preserved | Whether other foreground window stayed active | Boolean (`true` or `false`) | Yes | None | Must be `true` unless permitted `foreground_activation` ran |
| system_pointer_preserved | Whether physical system pointer stayed still | Boolean (`true` or `false`) | Yes | None | Reject `false` under all conditions |

Permission rule: `action_kind = "foreground_activation"` requires `foreground_activation_permitted = true` on the owning session capability set.

- **Valid example**: `receipt_id = "rc-12"`, `session_id = "sess-1"`, `window_name = "main"`, `target_control_name = "toggle_btn"`, `action_kind = "click"`, `delivered_event_count = 2`, `held_buttons_released = true`, `observed_state_change = "checked=true"`, `status = "succeeded"`, `foreground_preserved = true`, `system_pointer_preserved = true`.
- **Rejected example**: `action_kind = "foreground_activation"` on a session without permission. The driver sets `status = "denied_capability"`, `error_code = "capability_denied"`, `foreground_preserved = true`, and leaves foreground window focus unchanged.

## Model definition for Platform verification status

Platform verification status uses `platform` as its unique identity across the platform coverage set.
It is immutable during a test or inspection run and lets callers verify active versus deferred support.
The shared driver creates and reads this record at capability negotiation and verification reporting.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| platform | Target host platform | Choice of `web_html`, `macos_gpui`, `linux_kiri_gpui`, `android`, `ios`, or `windows` | Yes | None | Reject duplicates or unknown platforms |
| verification_state | Current host support status | Choice of `active` or `deferred` | Yes | None | Reject `active` for `windows` until host exists |
| reason | Explanation when status is `deferred` | Nonempty string when `deferred`; null when `active` | Conditional | `null` | Reject `deferred` without a reason |

- **Valid example**: `platform = "windows"`, `verification_state = "deferred"`, `reason = "No active Windows host in current verification set"`.
- **Rejected example**: `platform = "windows"`, `verification_state = "deferred"`, `reason = null`. Report validation fails with missing-deferral-reason error, leaving coverage status unpublished.

## Relationships and model diagram

```mermaid
erDiagram
    PlatformVerificationStatus ||--o{ ControlNode : hosts
    ControlNode ||--|| GeometryRecord : measures
    ControlNode ||--o{ SemanticMismatch : reports
    ControlNode ||--o{ ActionReceipt : receives
```

One active platform verification status hosts zero or more control nodes during discovery.
Each control node owns one geometry record and zero or more semantic mismatches.
A control node may receive zero or more action receipts; each action receipt references the target control name and owning session.
Deleting or refreshing a discovery snapshot replaces its control nodes, geometry records, and semantic mismatches together.

## State transitions

`Control node`, `Geometry record`, `Semantic mismatch`, and `Platform verification status` are immutable snapshot records and have no post-creation transitions.

```mermaid
stateDiagram-v2
    [*] --> Dispatched : Caller sends isolated action
    Dispatched --> Succeeded : Events > 0 and state change observed
    Dispatched --> Canceled : Drag canceled and buttons released
    Dispatched --> DeniedCapability : Foreground activation lacks permission
    Dispatched --> DeferredPlatform : Target host is deferred Windows
    Dispatched --> Failed : Target missing or zero state change
```

Canceling an active drag always sets `held_buttons_released = true` and preserves the physical system pointer.
Denying foreground activation or hitting a deferred platform preserves all window state and focus unchanged.

## Compatibility requirements

Adding new platform hosts (such as activating `windows`) must preserve `web_html`, `macos_gpui`, `linux_kiri_gpui`, `android`, and `ios` status entries.
Extending `action_kind` must keep `system_pointer_preserved = true` mandatory across all actions.
Changing coordinate units or origin conventions requires explicit owner confirmation before implementation.

## Owner approval

- **Reviewed revision**: Initial draft
- **Decision**: Pending owner review
- **Date**: Pending
- **Evidence**: Pending explicit owner approval before technical plan authoring
