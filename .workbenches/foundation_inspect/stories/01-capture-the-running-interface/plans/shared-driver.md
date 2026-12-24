# Inspect and operate one application across platforms

**Approved by owner on 22 December 2026.** The owner approves implementation across macOS, Linux through Kiri containers, Web, and mobile.
This plan defers Windows verification because no Windows host is active.
The owner selects one driver, two request paths, and separate build and launch switches.
The owner separately approves one visible Mac browser proof.

As an application author, I want to discover the controls that people can use.
I want to operate those controls without interrupting another application.
I want to see which measurements explain a finding and reproduce the result after an edit.

## Terms

- A driver accepts requests, operates one application and returns observations.
- A session binds a caller to one application instance and its allowed operations.
- A handle identifies a control in one window and one version of its view.
- A capability identifies an observation or action that a host supports.
- A snapshot records facts for one application state. Replay evaluates those facts again without live input.
- GPUI is the desktop rendering library. The Chrome DevTools Protocol (CDP) controls Chrome.
- The X Window System version 11 (X11) and Wayland provide Linux window services.
- The Apple mobile operating system is iOS. WebAssembly (Wasm) runs compiled Rust in the browser.
- A design token names an approved value, such as a color or a text size.

## Activation

| Build includes driver | Launch enables driver | Expected result |
| --- | --- | --- |
| No | No | Normal accessibility works. The build contains no driver, test listener or tooling requests. |
| No | Yes | Report an unavailable feature before creating a channel. |
| Yes | No | Normal startup. No channel, observer, marker, test capture or automatic connection. |
| Yes | Yes | Start one session. Report capabilities before any input. Close on shutdown or disconnect. |

Proposed names are `inspection-driver` for the build feature and `--inspection-driver` for executable startup.
Use equivalent explicit app launch settings for mobile. Use an explicit host bootstrap option for the web tools bundle. Keep the production bundle and its routes free of driver assets.
A web address alone cannot enable input. Keep normal accessibility independent of all driver settings.
Verify both launch choices with the same compiled artifact. Inspect the dependency tree and package contents with the feature off.

## One handler, two request paths

```mermaid
flowchart TD
  I[In-process test] --> C[Typed Rust channel]
  E[External test] --> P[Private session transport]
  C --> H[Shared request handler in foundation_ui]
  P --> H
  H --> T[Resolve the named window and control]
  T --> W[Web adapter and foundation_browser]
  T --> G[Desktop adapter and GPUI]
  T --> M[Apple and Android adapters]
  W --> F[Versioned facts in foundation_inspect]
  G --> F
  M --> F
  F --> S[Save original snapshot]
  S --> R[Evaluate or replay with explicit settings]
```

Both request paths share target selection, action dispatch and result conversion. The rule engine receives facts only.

1. Start the handler on the application event loop when both switches allow it.
2. Give an in-process caller a bounded channel. Give an external launcher a private connection for this session.
3. Choose a private channel appropriate to the host. Use existing browser and device transports where they fit.
4. Negotiate the protocol version, host capabilities and allowed operations. Reject another session's handles.
5. Resolve the named target again after a view change. Fail on ambiguous, stale, hidden or disabled targets as appropriate.
6. Execute input on the owning event loop. Never block that loop while waiting for the caller.
7. Wait for an observable state change. Return the actual target and measured result.
8. Cancel work on disconnect. Release handles, event subscriptions, temporary resources and the test pointer.

Use generated request types where they exist. Extend the existing typed contracts for missing operations.
Keep execution asynchronous. Inject clocks, transport, identifiers and storage through the host context.
Configure deadlines, frame limits, queue sizes and sampling limits. Stream captures separately from the control messages.
Do not expose a public listener, general script evaluation or unrestricted file access.
External inspection of an ordinary app can still report public accessibility facts. It cannot grant a test session.

### Proposed Rust boundary

```rust
pub trait InspectionSession {
    async fn capabilities(&self) -> Result<Capabilities, DriverError>;
    async fn discover(&self, scope: Scope) -> Result<ControlTree, DriverError>;
    async fn perform(&self, action: TargetedAction) -> Result<ActionReceipt, DriverError>;
    async fn observe(&self, request: ObservationRequest) -> Result<Snapshot, DriverError>;
    async fn close(self) -> Result<(), DriverError>;
}
```

These names describe the proposed boundary. Reuse existing `WindowRequest`, `WindowStep`, `WindowFacts`, `Fact<T>` and `Snapshot` where they fit.
Keep each handle local to its session, named window and view revision. Keep raw platform objects on their owning thread.
An observation reports the source, unit, target, capture scope, application state and any unavailable reason.
A receipt records the requested action, target, delivered event count and observed change. A sent request alone cannot establish success.

### Accessibility discovery

Start with visible controls in the named window. Return the parent, author name, computed accessible name, role and supported actions.
Include enabled, selected, checked, expanded and focused states when available. Report focus order and active descendants separately.
Report bounds with their origin, scale and coordinate units. Keep the accessibility bounds distinct from the actual hit region.
Redact private values. Do not collect typed content from an unrelated window.
Compare declared semantics with the platform accessibility tree. Report a missing name or mismatched role with both sources.
A lookup must not focus a control. Keep window activation, keyboard focus and accessibility focus distinct.
Expose activation as a separate session capability. Permit foreground activation only in an isolated test session.
Verify that discovery and normal test input preserve the current foreground window.

## Host responsibilities

| Host | Existing capability | Extension and proof |
| --- | --- | --- |
| Web | `foundation_browser` owns CDP, locators, input, request recording and screenshots. | Extend that client for computed roles, names, states and focus. Adapt it in `foundation_ui::web::inspection`. Compare the rendered tree with authored names. |
| Desktop | `foundation_ui::gpui::inspection` selects windows and measures accessible content. The renderer already assigns names and roles. | Add a window-thread handler. Test semantic events with GPUI on macOS, Windows, X11 and Wayland. |
| iOS | SwiftUI supplies identifiers, labels and disabled state. XCTest observes a selected window and operates some named controls. | Extend `mobile/ios` to enumerate descendants, actions and state. Convert reports in the Rust iOS adapter. Verify retained window identity. |
| Android | Compose exposes test tags and resource identifiers. The device host checks package and window identity. | Extend `mobile/android` with role, bounds, actions and state. Preserve display capture scope. Convert reports in the Rust Android adapter. |

Keep host adapters optional in `foundation_ui`. Let `foundation_ui_native` configure the host. Reuse `foundation_mobile` for shared device report conversion.
Keep the default portable core free of desktop, device and browser dependencies.
Use the [platform catalog](../../../../foundation_ui_platforms/runtime-catalog.md#platform-inspection-in-foundation_ui) for the package boundaries.
macOS and Linux through Kiri containers are the primary desktop targets. This plan defers Windows implementation and live verification because no Windows host is active.

## Desktop pointer and focus

Use one test pointer per session. Resolve a named element to its current window coordinates before each gesture.
Carry button state, modifiers, click count and event time through a drag. Release held buttons on cancellation.
Avoid the current unconditional application activation and observer window raise in driver mode.
Keep the system pointer and active window unchanged. Never fall back to global mouse or keyboard input.
Check hover, single click, double click, secondary click, drag, scroll, typing and cancellation.
Test resize during a drag. A renderer can refresh its local coordinates from the system pointer on resize.

Use [GPUI window dispatch](https://github.com/zed-industries/gpui/blob/fea8ce27073b335f000ebc81ffcea82dd0711a47/crates/gpui/src/window.rs#L6675) to test shared application behavior.
A renderer event cannot establish native menu tracking, platform drag handling, text composition or system focus behavior.
Test these paths separately on each platform.

macOS and Linux through Kiri containers are the primary desktop targets. This plan defers Windows implementation and live verification because no Windows host is active.

- On macOS, dispatch AppKit events in the owning window on the main thread. Convert view coordinates to window coordinates.
  Check inactive-window clicks and controls that read the application event queue. Verify the actual callback sequence.
- On Windows, target the owning window on its message thread. Use client coordinates and message button state.
  Several windows can share one message queue. Never infer the target from the foreground window.
- On Linux, dispatch through the toolkit on X11 and Wayland. Separate that evidence from compositor input.
  Keep the existing Sway requirement for Wayland window capture visible in the result.
- For Chrome, separate nonactivating startup from page input. Verify the active application through shutdown.
  Draw the demonstration pointer only in the test fixture or viewer. Exclude it from rule measurements and application captures.

## Inspection and replay

`foundation_inspect` owns the [62 rules](../../../coverage.md), versioned observations, thresholds, exemptions, severity, findings and replay.
The [approved architecture](../../../../../specifications/runtime-design-checks.md#catalog-and-required-observations) maps each rule to its inputs.
Preserve the original source license and attribution. Keep platform behavior checks separate from the source rule count.

| Evidence family | Rules | Collect on demand |
| --- | ---: | --- |
| Text and order | 6 | Ordered text, heading levels, container identity and complete list counts |
| Typography | 15 | Loaded faces, size, weight, line boxes, wrapping and actual glyph use |
| Geometry | 13 | Bounds, viewport, clipping, overlap, hit order and scroll position |
| Paint | 17 | Borders, layer order, resolved colors, opacity and selected pixels |
| Motion and events | 7 | Timed samples, state transitions, authored image sources and runtime errors |
| Design tokens | 4 | Compare declared values and applicable computed facts with `foundation_theme` values |

Collect the smallest baseline first. Request expensive measurements only for selected rules.
Subscribe to runtime exceptions before startup when the rule checks load errors.
Keep source declarations, accessibility facts, renderer measurements, screen pixels and timed behavior separately identifiable.
A screenshot cannot prove keyboard order. A label cannot prove contrast. A decoded image cannot prove a valid source declaration.
Record host version, theme, locale, viewport, scale, font readiness, motion preference and sampling limits.
Keep the original snapshot immutable. After an edit, capture a new revision and replay the old one with its original settings.
Use `unknown` for unavailable required facts. Use `not-applicable` for an inapplicable surface. Record the reason.
Retain `pass`, `fail` and `advisory` separately. Never turn an advisory into a failure.
Keep the source catalog's surface declarations. Require separate native proof before extending a rule to a native platform.

### Acceptance sequence

1. Keep the [interrupted Mac proof](01-observe-the-open-view.md#mac-proof-result-on-13-december-2026) open. Run routine Mac automation headless.
2. Check the four activation combinations. Confirm a normal release starts without test traffic.
3. Run the same named control discovery and action scenarios through both request paths.
4. Compare web, desktop and device reports. Test missing controls, duplicates, stale handles, timeouts and disconnection.
5. Test keyboard traversal, touch target size, text scaling, theme changes, reduced motion and assistive activation on applicable hosts.
6. Run Gallery locally and with server delivery. Verify File, both import actions, selection, theme and reopen.
7. Apply the [release checks](../../../RELEASE.md) to each rule. Include positive, negative, boundary and missing-input cases.
8. Compare old and new captures and replay each original finding. Keep raw recordings separate from marked review images.

Use the [Gallery design](../../../../ewe_desktop_ui/stories/03-browse-image-gallery/design/gallery.png) and [dark appearance](../../../../ewe_desktop_ui/stories/03-browse-image-gallery/design/gallery-desktop-dark.png) for visual comparison.
The driver adds no application controls. The incomplete Mac run supplies no new reference screenshot.
