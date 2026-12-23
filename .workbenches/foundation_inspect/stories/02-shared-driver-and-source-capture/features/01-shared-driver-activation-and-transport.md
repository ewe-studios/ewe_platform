# Feature: Shared driver activation and transport

## Context

A **driver** accepts inspection requests, operates one application, and returns observations.
A **build switch** decides whether the compiled application includes driver code and test tooling.
A **launch switch** requests driver activation when the application starts.
A **session** binds one caller to one running application instance and its negotiated capabilities.
A **handle** identifies one control in one named window at one specific view revision.
Both an **in-process channel** and an **external private channel** connect callers to the same shared driver handler.
See [Story 02](../STORY.md).

## Domain models

- **Activation state**: Keyed per launched process (`activation_key`). Combines build support (`off` or `on`) and launch switch (`off` or `on`). Determines startup behavior; immutable after launch.
- **Capability set**: Owned 1-to-1 by an active driver session (`capability_set_id`). Lists protocol version, supported observations, input actions, and foreground activation permission. Immutable during the session.
- **Driver session**: Identified by `session_id`. Binds one private channel (`in_process` or `external_private`) to one capability set and active control handles. Transitions from opening through capability reporting, active dispatch, closing, to closed.
- **Control handle**: Identified by `handle_id`. Belongs to one owning driver session (`session_id`), one named window, and one `view_revision`. Becomes stale on view update and is released when the session closes.

See [Data models for shared driver activation and transport](../plans/data-models/01-shared-driver-activation-and-transport.md).

## Scenarios

```gherkin
Feature: Shared driver activation and transport

  Rule: A build without driver support includes no test tooling and rejects launch activation

    Scenario: Production build runs normally with no driver tooling
      Given the application build omits driver support
      And the application starts without the launch switch
      When I inspect the running application and its build contents
      Then normal platform accessibility works
      And the build contains no driver listener, test channel, or tooling requests

    Scenario: Production build rejects the launch switch explicitly
      Given the application build omits driver support
      When I start the application with the launch switch enabled
      Then startup fails with an explicit unavailable-feature error
      And the application creates no session channel

  Rule: A driver-enabled build stays dormant unless the launch switch enables it

    Scenario: Driver-enabled build starts normally when launch activation is off
      Given the application build includes driver support
      And the application starts without the launch switch
      When I observe startup behavior and active resources
      Then the application starts normally with zero open test channels
      And the application shows no observers, markers, captures, or automatic connections

  Rule: Enabling both switches opens one private session that reports capabilities first

    Scenario: Active driver starts one session and reports host capabilities
      Given the application build includes driver support
      When I start the application with the launch switch enabled
      Then one private driver session starts
      And the session reports its supported capabilities before accepting any input

    Scenario: Normal external inspection cannot open a private test session
      Given a driver-enabled application runs without launch activation
      When an external caller queries public platform accessibility
      Then public accessibility facts remain readable
      And the application refuses to open a private driver session

  Rule: In-process and external private channels deliver identical session behavior

    Scenario: In-process and external callers receive identical results for the same sequence
      Given an active application supports both an in-process channel and an external private channel
      When I run the same capability check, discovery, and action through each channel
      Then both channels resolve the same named target
      And both channels return identical capability lists, observations, and receipts

    Scenario: Driver exposes no public listener or unrestricted evaluation
      Given an active driver session runs on an external private channel
      When an unauthorized caller probes for open listeners or arbitrary script execution
      Then no public listener responds
      And the driver rejects arbitrary script evaluation and unrestricted file access

  Rule: Handles belong strictly to one session and one view revision

    Scenario: Session rejects a handle from a different session
      Given session A and session B each hold a valid connection to an application
      And session A holds a control handle from its view
      When session B sends an action using session A's handle
      Then session B rejects the handle as invalid for that session
      And the control state does not change

    Scenario: Session rejects a stale handle after a view revision change
      Given an active session holds a handle for a control at revision one
      And the application updates the view to revision two
      When the caller sends an action using the revision-one handle
      Then the session rejects the handle as stale
      And the caller must resolve the named target again at revision two

  Rule: Disconnecting or closing a session cleans up all session resources

    Scenario: Disconnect cancels pending work and releases session state
      Given an active session holds open handles, subscriptions, and a test pointer
      When the caller disconnects or closes the session
      Then the session cancels pending operations and closes its channel
      And the session releases all handles, event subscriptions, temporary resources, and the test pointer
      And any later request on that session fails cleanly
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Start application | Behaviour | The host launches an application build with or without the launch switch. | Starts normally, fails with unavailable feature, or opens one driver session. |
| Negotiate capabilities | Entity | A caller connects to a newly opened session. | Returns protocol version, host capabilities, and permitted operations. |
| Resolve target | Entity | A caller requests a named window or control. | Issues a handle bound to the current session, window, and view revision. |
| Dispatch request | Behaviour | A caller sends discovery, input, or observation on a channel. | Routes in-process and external private requests through one handler. |
| Close session | Behaviour | A caller disconnects or shuts down the session. | Cancels pending work and frees handles, subscriptions, temporary files, and the test pointer. |

## Scope

This feature owns driver activation switches, private session transport, capability negotiation, handle scoping, and session teardown.
It uses the host application event loop for request execution and relies on host platform accessibility without modifying normal release accessibility.
It excludes platform-specific control discovery rules, input gesture mechanics, and inspection rule evaluation.

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Activation state | Combines build support (off or on) and launch setting (off or on) into four valid outcomes. | Application host |
| Driver session | Holds session identity, negotiated capabilities, active handles, and cleanup state. | Shared driver |
| Control handle | Binds one control reference to one session identity, named window, and view revision. | Shared driver |
| Capability set | Lists supported observations, input actions, and optional foreground activation permission. | Shared driver |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | A build without driver support includes no test tooling and rejects launch activation. |
| L2 | Ordering | A driver-enabled build stays dormant unless the launch switch enables it. |
| L3 | Ordering | Enabling both switches opens one private session that reports capabilities first. |
| L4 | Linkage | In-process and external private channels deliver identical session behavior. |
| L5 | Freeze | Handles belong strictly to one session and one view revision. |
| L6 | Atomicity | Disconnecting or closing a session cleans up all session resources. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Release builds without driver support never contain driver listeners or emit tooling requests. |
| I2 | Every active session reports its capabilities before any input or observation executes. |
| I3 | A handle never succeeds outside its owning session or after its view revision changes. |
| I4 | In-process and external callers always invoke the same target resolution and action logic. |
