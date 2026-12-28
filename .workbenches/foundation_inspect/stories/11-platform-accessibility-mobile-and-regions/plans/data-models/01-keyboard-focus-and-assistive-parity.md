# Data models for keyboard traversal, focus order, and assistive parity

This document defines the agreed data models for [Keyboard traversal, focus order, and assistive parity](../../features/01-keyboard-focus-and-assistive-parity.md).
Obtain explicit owner confirmation of all model definitions and diagrams before writing the technical plan.
After approval, link this file from `plans/technicals/01-keyboard-focus-and-assistive-parity/core.md`.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| TraversalSequence | Records ordered keyboard focus stops, indicators, and modal trap checks | Accessibility runner | L1; Traverse interactive controls; Contain dialog focus |
| AssistiveActivationRecord | Captures assistive action invocation, state transitions, and announcements | Accessibility runner | L2; Activate controls and toggle states through assistive actions |
| SemanticParityFinding | Compares authored role, name, and state values against the platform tree | Parity evaluator | L3; Detect missing accessible names or conflicting roles |
| PlatformAccessibilityRun | Binds session, platform, container or device host, result, or Windows deferral | Accessibility runner | L4; Execute checks on each active platform; Return unknown on unavailable trees |

## Model definition for TraversalSequence

- **Identity**: Identified by `(run_id, window_name, sequence_id)`.
- **Uniqueness**: One sequence record per traversal pass in a named window or modal dialog.
- **Lifetime**: Created when sequential keyboard navigation runs; read by parity and story checks; immutable once recorded.
- **Operations**: Execute traversal; record ordered stops and indicator visibility; verify restoration target.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| sequence_id | Unique traversal pass identifier | Nonempty string | Yes | None | Reject empty or duplicate ID |
| run_id | Owning `PlatformAccessibilityRun` identifier | Nonempty string | Yes | None | Reject unknown run reference |
| window_name | Named window or modal scope | Nonempty string | Yes | None | Reject empty window name |
| ordered_steps | Focus stops visited in navigation order | Array of `{step_index, control_id, role, focus_visible}` | Yes | Empty array | Reject duplicate `step_index`; fail check if expected interactive controls are skipped |
| trap_detected | Whether focus became trapped outside an active modal | Boolean | Yes | `false` | Check fails if `true` |
| modal_trigger_id | Trigger control identifier when testing modal containment | String or null | No | Null | Missing differs from null; required when testing modal escape |
| restored_target_id | Control receiving focus after Escape or Back dismissal | String or null | Conditional | Null | Must equal `modal_trigger_id` when modal dismissal completes |
| status | Traversal check verdict | Choice of `pass`, `fail`, or `unknown` | Yes | None | `unknown` when keyboard driver or focus state is unavailable |

- **Units and precision**: `step_index` is zero-based integer order.
- **Valid example**: `sequence_id="seq-main"`, `run_id="run-web-01"`, `window_name="validation-main"`, `ordered_steps=[{step_index:0,control_id:"nav-home",role:"link",focus_visible:true}]`, `trap_detected=false`, `status="pass"`.
- **Rejected example**: `modal_trigger_id="open-settings"`, `restored_target_id="body"` on modal close; traversal check marks `status="fail"` and preserves the step trace unchanged.

## Model definition for AssistiveActivationRecord

- **Identity**: Identified by `(run_id, target_id, action_name)`.
- **Uniqueness**: One record per assistive action attempt on a control in one run.
- **Lifetime**: Created when an assistive action executes; retained in run evidence; immutable.
- **Operations**: Invoke assistive action; observe state transition and announcement; record receipt.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| activation_id | Unique activation record identifier | Nonempty string | Yes | None | Reject empty or duplicate ID |
| run_id | Owning `PlatformAccessibilityRun` identifier | Nonempty string | Yes | None | Reject unknown run reference |
| target_id | Handle or control identifier activated | Nonempty string | Yes | None | Reject empty target ID |
| assistive_technology | Platform assistive channel used | Choice of `web-aria`, `macos-voiceover`, `linux-atspi`, `android-talkback`, `ios-voiceover` | Yes | None | Reject unknown channel or pointer-only synthetic click |
| action_name | Semantic action triggered | Nonempty string (e.g. `press`, `toggle`, `increment`) | Yes | None | Reject empty action name |
| initial_state | Control state before activation | Map of string to string or boolean | Yes | Empty map | Reject missing initial snapshot |
| resulting_state | Control state observed after activation | Map of string to string or boolean | Yes | Empty map | Fail activation if state fails to update as expected |
| announcement_text | Updated accessible announcement or value string | String or null | No | Null | Null indicates assistive announcement could not be read (`unknown` if required) |
| pointer_hover_required | Whether control failed without mouse hover | Boolean | Yes | `false` | Check fails if `true` |

- **Permission and isolation rules**: Assistive activation must use the isolated session channel without stealing foreground window focus or moving the physical pointer.
- **Valid example**: `activation_id="act-01"`, `run_id="run-ios-01"`, `target_id="alerts-switch"`, `assistive_technology="ios-voiceover"`, `action_name="toggle"`, `initial_state={checked:false}`, `resulting_state={checked:true}`, `announcement_text="Alerts, on"`, `pointer_hover_required=false`.
- **Rejected example**: Attempting activation via mouse-hover coordinate click when assistive action is untested fails validation and records no `AssistiveActivationRecord` pass.

## Model definition for SemanticParityFinding

- **Identity**: Identified by `(run_id, target_id)`.
- **Uniqueness**: One parity record per inspected control in a `PlatformAccessibilityRun`.
- **Lifetime**: Created when comparing authored metadata against the live platform accessibility tree; immutable once scored.
- **Operations**: Compare authored vs platform role, name, and states; emit `match`, `mismatch`, or `unknown`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| finding_id | Unique parity record identifier | Nonempty string | Yes | None | Reject empty ID |
| run_id | Owning `PlatformAccessibilityRun` identifier | Nonempty string | Yes | None | Reject unknown run reference |
| target_id | Control identifier across authored and platform trees | Nonempty string | Yes | None | Reject empty target ID |
| authored_role | Role declared in source or framework semantics | String or null | Yes | None | Explicit null denotes omitted authored role |
| platform_role | Role exposed in live runtime accessibility tree | String or null | Yes | None | Null when tree node is missing or inaccessible |
| authored_name | Accessible name declared in source | String or null | Yes | None | Explicit null denotes omitted authored label |
| platform_name | Computed accessible name exposed at runtime | String or null | Yes | None | Null triggers mismatch when `authored_name` is required |
| authored_states | Declared semantic states (e.g. `disabled`, `checked`) | Array of strings | No | Empty array | Missing differs from explicit empty array when states were unread |
| platform_states | Runtime states exposed by platform tree | Array of strings | No | Empty array | Must align with `authored_states` |
| parity_status | Comparison outcome | Choice of `match`, `mismatch`, or `unknown` | Yes | None | `unknown` when either authored or platform tree could not be read |
| reason | Explanation naming both differing values | String or null | Conditional | Null | Required when `parity_status` is `mismatch` or `unknown` |

- **Valid example**: `finding_id="par-01"`, `target_id="submit-btn"`, `authored_role="button"`, `platform_role="AXButton"`, `authored_name="Save"`, `platform_name="Save"`, `parity_status="match"`, `reason=null`.
- **Rejected example**: Reporting `parity_status="mismatch"` with `reason=null` or omitting `platform_role` is rejected; both authored and platform values must appear in the finding.

## Model definition for PlatformAccessibilityRun

- **Identity**: Identified by `run_id`.
- **Uniqueness**: One run record per target platform session execution.
- **Lifetime**: Created on session start; updated on completion or deferral check; retained in verification artifacts.
- **Operations**: Open platform run; attach traversals, activations, and parity findings; finalize status.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| run_id | Unique run identifier | Nonempty string | Yes | None | Reject duplicate or empty ID |
| platform | Target platform surface | Choice of `web`, `macos-gpui`, `linux-gpui-kiri`, `android`, `ios`, `windows` | Yes | None | Reject unrecognized platform |
| host_environment | Browser engine, Kiri container ID, Unique Device Identifier (UDID), or device serial | Nonempty string or null | Conditional | Null | Required for active hosts; null allowed when `result_status` is `deferred` or `unknown` |
| driver_session_id | Shared driver session ID from Story 02 | Nonempty string or null | Conditional | Null | Required for live runs |
| result_status | Overall platform accessibility verdict | Choice of `pass`, `fail`, `unknown`, or `deferred` | Yes | None | `windows` must use `deferred` until a Windows host is active; missing trees must use `unknown` |
| deferred_reason | Reason when `result_status` is `deferred` or `unknown` | String or null | Conditional | Null | Required when `result_status` is `deferred` or `unknown` |

- **Valid example**: `run_id="run-kiri-01"`, `platform="linux-gpui-kiri"`, `host_environment="kiri-wayland-01"`, `driver_session_id="sess-42"`, `result_status="pass"`, `deferred_reason=null`.
- **Rejected example**: `platform="windows"`, `result_status="pass"`, `driver_session_id=null`; rejected because Windows verification is deferred and cannot report `pass` without a live Windows host.

## Relationships and model diagram

```mermaid
erDiagram
    PlatformAccessibilityRun ||--o{ TraversalSequence : executes
    PlatformAccessibilityRun ||--o{ AssistiveActivationRecord : executes
    PlatformAccessibilityRun ||--o{ SemanticParityFinding : evaluates
```

- Each `PlatformAccessibilityRun` owns zero or more `TraversalSequence`, `AssistiveActivationRecord`, and `SemanticParityFinding` records.
- No child record may exist without a valid `run_id`, and deleting a run cascades cleanup to its child records.

## State transitions

`TraversalSequence`, `AssistiveActivationRecord`, and `SemanticParityFinding` are immutable observation records once captured.
`PlatformAccessibilityRun` follows this lifecycle:

```mermaid
stateDiagram-v2
    [*] --> Deferred : Platform is Windows (no active host)
    [*] --> Connecting : Active platform selected
    Connecting --> Unknown : Simulator, Kiri socket, or tree unavailable
    Connecting --> Collecting : Driver session open and tree readable
    Collecting --> Passed : Traversal, activation, and parity pass
    Collecting --> Failed : Trap, hover dependency, or semantic mismatch
    Collecting --> Unknown : Runtime tree disconnects mid-run
```

- Any failure to connect or read the live accessibility tree transitions to `Unknown` and never transitions to `Passed`.

## Compatibility requirements

- Existing Story 02 shared driver session handles and capability flags must map cleanly into `PlatformAccessibilityRun` without altering control discovery semantics.
- Adding Windows host support later replaces the `Deferred` entry state for `windows`. Existing records for Web, GPUI, Android, and iOS remain unchanged.

## Owner approval

- **Reviewed revision**: Draft 1 (23 December 2026)
- **Decision**: Pending owner review
- **Date**: 2026-12-23
- **Evidence**: Awaiting explicit owner confirmation before technical planning.
