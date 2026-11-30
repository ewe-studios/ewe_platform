---
feature: "native-ios-renderer"
description: "The EweUI Swift package: the generated reader, a node store with one observable record per node, SwiftUI views for the core kinds, the event bridge, live mounts, native commands, and the shared reference model that iOS and Android must match."
status: "complete"
priority: "medium"
model: "sonnet"
depends_on: ["02-vocabulary-and-platform-forms", "03-frame-writer", "13-native-core-and-commands", "17"]
estimated_effort: "large"
created: 2026-11-13
last_updated: 2026-11-20
author: "Main Agent"
crates: ["foundation_ui_wire"]
packages: ["../ewe-ui-swift", "../ewe-ui-swift/Examples/Todo"]
decisions: ["D4", "D11", "D12", "D21", "D29", "D36", "D39", "D41", "D42", "D44", "D45", "D46", "D47", "D50", "D52", "D56", "D59", "A4"]
tasks:
  completed: 14
  uncompleted: 0
  total: 14
  completion_percentage: 100
---

# Feature 14: The iOS renderer

_Written in ASD-STE100 Simplified Technical English (STE). Code and identifiers stay as they
are._

**Abbreviations in this file.** user interface (UI); Server-Sent Events (SSE); hypertext
transfer protocol (HTTP); JavaScript Object Notation (JSON); continuous integration (CI);
browser view embedded in an app (WebView); identifier (id); AeroSpace and Defence
Industries Association of Europe (ASD), the owner of the STE standard ASD-STE100.

## Package source location

The [release plan](../19-native-package-releases/feature.md) assigns this package to the sibling repository `ewe-ui-swift`.
Use that checkout for library sources, tests and the starter app. The public starter resolves the released package by version.

## 1. Goal

A Swift package, `../ewe-ui-swift`, renders frames with SwiftUI. A generated reader edits a
node store. Each node is one observable record, so a change to node 42 recomposes only the
view of node 42. Native controls give focus, gestures and accessibility. Events go to the
action core of feature 13. Live mounts open channels with the same semantics as the web.
A reference model in Rust gives the expected store for each fixture frame; the Swift store
must match it, and so must the Kotlin store of feature 15.

## 2. Story

- **S1**: "The app receives a frame, and the screen shows the change."
- **S2**: "A user taps a button, and the bound action runs."
- **S3**: "A screen has a live region that follows a server stream."
- **S4**: "A local action asks for a haptic pulse, and the phone gives it."
- **S5**: "A screen holds a WebView mount row." (The control is later work, feature 18.)
- **S6**: "A frame holds a web member."
- **S7**: "A frame names a node that the store does not have."
- **S8**: "A frame holds a node kind that this app version does not know."
- **S9**: "A live channel drops, and the region resumes."

| # | Use case | Actor | Trigger | Result |
|---|---|---|---|---|
| U1 | Apply | Host | `store.receive(frame)` | The store changed; the views of the changed records recompose |
| U2 | Event | User | A tap or a change on a control | `core.trigger(reference, input)`; the store applies an immediate frame when supplied |
| U3 | Live mount | Store | A `LiveMount` record enters the tree | `LiveMountHost` opens the channel and feeds frames |
| U4 | Command | Store | A `NativeCommand` member of `MobileOperation` | `CommandHost` runs the platform effect |
| U5 | Report | Store | A member or id it cannot apply | A `Report`; the message list continues |
| U6 | WebView mount | Store | A `MountWebView` member of `MobileOperation` | The store records the row; feature 18 mounts the control (D46) |

## 3. Bounded context

**Inside this feature:** the reference model `foundation_ui_wire::reference` and its
snapshots; the Swift package (`EweWire`, `EweUI`, `EweUITests`); the binding of
`NativeCore`; the example app `../ewe-ui-swift/Examples/Todo`; the build script; the CI step.

**Outside:**

| Thing | Owner |
|---|---|
| The schema, the generated Swift (`generated/swift`), the fixtures | Feature 01 |
| The core vocabulary and the form table | Feature 02 |
| The `ColumnarBatch` column layout | Feature 03 section 6.4 |
| `NativeCore`, `EventInput`, `HostTransport`, `FrameListener`, the UniFFI bindings | Feature 13 |
| SwiftUI, the render pass, focus, gestures, dynamic type, accessibility | Apple platform. Do not rebuild it (research 06 section 3.5) |
| The web runtime inside a WebView | Features 09 to 11 |
| The WebView control (`MountWebView`) | Feature 18, later work (D46) |
| Behaviour bindings (`UiBehaviour` and `MobileBehaviour`) | Feature 16 |

| Entity | Meaning | Owner (the one writer) |
|---|---|---|
| `NodeStore` | node id to `NodeRecord`; reports; stream cursors | `FrameApplier`, on the main actor |
| `NodeRecord` | One node: kind, props, text, children, actions, state bytes, live mount, behaviours, web view mount | `FrameApplier` |
| Channel | One open SSE, WebSocket or HTTP connection of a live mount | `LiveMountHost` |

| Verb | Kind | Trigger | Effect |
|---|---|---|---|
| `receive` | story | Frame bytes | Order, then apply each row to the store |
| `send` (event bridge) | story | A control event | Harvest state, call the core, apply any immediate answer |
| `open`, `close` (live mount) | entity | A record enters or leaves the tree | Opens or closes a channel |

**Words.** "Record" is a `NodeRecord`. "Screen root" is the record with id 1, which exists
before the first frame. "Reference model" is the Rust function that says what a store must
hold after a frame.

## 4. Rules

### 4.1 Law worksheets

```
Entity: NodeStore
Conserved value:         every record except the screen root has exactly one parent or is detached; a child id appears in one children list at most
Bound:                   none
Inverse pairs:           CreateNode / Remove
Idempotent verbs:        SetText, SetProp, BindAction, AttachState with equal arguments
Ordering pairs:          rows of one frame apply in order; live frames of one stream apply in sequence_id order
Monotone values:         the cursor of a stream never decreases
Freeze points:           the screen root (id 1) is never removed
Links to other entities: the store after a frame equals the reference model's store for that frame
```

```
Entity: NodeRecord
Conserved value:         its id never changes
Bound:                   none
Inverse pairs:           BindAction / UnbindAction
Idempotent verbs:        see the store
Ordering pairs:          none
Monotone values:         none
Freeze points:           the state bytes are never edited, only replaced whole
Links to other entities: none
```

### 4.2 Invariants

| # | Invariant |
|---|---|
| I1 | For each conformance fixture, the JSON snapshot of the Swift store after `receive` equals the checked-in expected snapshot of the reference model. |
| I2 | A `web` member of an `Operation` is never applied. It adds a report `UnsupportedPlatformOp` with the row index, and the next member applies. Its string is never rendered and never run. |
| I3 | A row that names an unknown node changes nothing, adds a report `UnknownNode`, and the next row applies. |
| I4 | A change to one record notifies only the observers of that record. |
| I5 | `receive` returns after the store is edited. No scheduler sits between the reader and the store (research 06 section 3.5). |
| I6 | Live frames of one stream apply in strictly increasing sequence order; an answer frame (`ack != 0`) applies at once; a frame with sequence 0 is out of band. The rule is the rule of feature 09 section 6.4. |
| I7 | The event bridge sends the exact bytes on the bound control’s record. A missing attachment gives empty bytes. |
| I8 | A live mount opens its channel when its record is attached under the screen root and closes it when the record is removed. |
| I9 | A `NativeCommand` with an unknown command id adds a report `UnknownCommand` and runs nothing. |
| I10 | The package holds no script engine and loads no code from the network. |
| I11 | A `UiBehaviour` or `MobileBehaviour` adds its id or custom name to the record's behaviour set. An id or name with no registered binding adds a report `UnknownBehaviour` and changes no record. |

### 4.3 Must have

- Minimum platforms: iOS 17, macOS 14 (for `swift test`). Swift tools version 5.9.
- The FlatBuffers Swift runtime at the version of the pinned `flatc`.
- `EweUI` does not import the UniFFI module. It uses the protocol `ActionCore`. A separate
  target, `EweCoreBinding`, adapts `NativeCore` to it.

### 4.4 Must do

- Read every frame through the generated reader, after the FlatBuffers verifier accepted
  the buffer.
- Show a fallback view for an `UNKNOWN` kind and report it.
- Run the store on the main actor.

### 4.5 Must not

- Do not decode frames in Rust for rendering (owner answer Q12).
- Do not add a tree compare. Each op names its node.
- Do not implement focus, gestures, dismiss or dynamic type by hand when the SwiftUI
  control gives them.
- Do not build the WebView control here. This feature stores the `MountWebView` row only;
  feature 18 builds the control (D46).

## 5. Acceptance scenarios

```gherkin
Feature: iOS renderer

  Scenario: A frame builds a tree in the store
    Given an empty store with the screen root
    When the store receives native_tree.bin
    Then the store snapshot equals native_tree.expected.json

  Scenario: Columns give the same store as typed ops
    Given two empty stores
    When one receives native_tree.bin and the other receives native_columnar.bin
    Then both snapshots are equal

  Scenario: Behaviours change the record set
    Given a store after native_tree.bin
    When the store receives native_behaviour.bin
    Then the snapshot equals native_behaviour.expected.json
    And record 40 has the behaviour "SCROLL_LOCK"

  Scenario: An unknown behaviour is reported
    When the store receives a frame with UiBehaviour(40, behaviour 999)
    Then the reports hold { code: "UnknownBehaviour", row: 0, node: 40, name: "999" }
    And record 40 has no behaviour

  Scenario: A WebView mount row is stored
    Given an empty store with the screen root
    When the store receives a frame with CreateNode(70, STACK), MountWebView(70, 1, "https://x/ui") and AppendChild(1, 70)
    Then record 70 holds a web view mount for "https://x/ui"
    And the store built no control

  Scenario: A web member is reported and skipped
    Given a store after native_tree.bin
    When the store receives native_mixed.bin
    Then the snapshot equals native_mixed.expected.json
    And its reports hold { code: "UnsupportedPlatformOp", row: 1 }
    And its operations hold one NativeCommand HAPTIC

  Scenario: A text change notifies one record
    Given a store after native_tree.bin with observation counters on records 41 and 42
    When the store receives a frame with SetText(42, "2")
    Then the counter of record 42 is 1 and the counter of record 41 is 0

  Scenario: A subtree replace drops the old children
    Given a store after native_tree.bin
    When the store receives native_replace.bin
    Then the snapshot equals native_replace.expected.json

  Scenario: A socket handoff has no immediate frame
    Given a fake ActionCore that returns nil
    When a bound control sends its action
    Then the store receives zero frames
    When the socket reader supplies frame_ops_counter.bin
    Then the store applies it once

  Scenario: A tap sends the triggering control’s own state
    Given a store after native_tree.bin, where record 42 has state bytes S and TAP bound to "server:increment_counter"
    And a fake ActionCore that answers frame_ops_counter.bin
    When the event bridge sends TAP for record 42
    Then the fake core got reference "server:increment_counter" and EventInput
      { node_id: 42, event_name: "tap", parent_node: 40, state: S }
    And the store applied the answer: record 42 has the text "1"

  Scenario: The next tap sends the updated local copy
    Given the first frame attached signed bytes A to nodes 40 and 42
    And the reply attached signed bytes B to both nodes
    When record 42 triggers the action again
    Then the request identifies node 42 and carries B from record 42

  Scenario: A child has no attachment
    Given only parent 40 has attached state and child 42 has a tap action
    When child 42 triggers the action
    Then its request contains empty state

  Scenario: An unbound event sends nothing
    Given record 41 has no action for TAP
    When the event bridge sends TAP for record 41
    Then the fake core got no call

  Scenario: A live mount opens and closes its channel
    Given a fake ChannelFactory
    When the store receives LiveMount(node 50, Stream, channel 9, Sse, "https://x/live", 0) and AppendChild(1, 50)
    Then the factory opened one SSE channel to "https://x/live"
    When the store receives Remove(50)
    Then that channel is closed

  Scenario: A live gap resumes
    Given an open live mount for stream 9 whose cursor is 19
    When a frame with sequence 21 arrives and the gap timer fires
    Then the channel was closed and opened again with stream_id 9 and resume_from 19

  Scenario: An unknown command is reported
    When the store receives a frame with NativeCommand(command 999)
    Then the reports hold { code: "UnknownCommand", row: 0 }
    And the CommandHost ran nothing

  Scenario: Bad bytes are rejected
    When the store receives 16 bytes of 0xFF
    Then receive returns false and the reports hold { code: "BadFrame" }
    And the store did not change
```

## 6. Technical breakdown

```mermaid
flowchart LR
    F["Frame bytes<br/>(server, core or live channel)"] --> A["FrameApplier<br/>generated Swift reader"]
    A --> S[("NodeStore<br/>one @Observable record per node")]
    S --> V["SwiftUI views"]
    V -->|"tap, change"| E["EventBridge"]
    E -->|"trigger"| C["ActionCore"]
    C -->|"immediate answer if present"| A
    S --> L["LiveMountHost"] -->|"frames"| A
    A --> K["CommandHost"]
```

_The diagram shows the path of a frame to the screen and the path of an event back to an
action._

### 6.1 Measured facts

| Fact | Source |
|---|---|
| `ViewKind::Native` is a type only; no Swift code exists in the workspace | `backends/foundation_ui_traits/src/platform_types.rs:175-187`; `research/06-native-rendering.md` section 2 |
| The owner fixed: Swift and Kotlin generated readers edit the node store; iOS 17 and Android API 26; one observable record per node (`@Observable`) | `research/questions.md` Q12, Q13; `research/06-native-rendering.md` section 3.1 |
| The Observation framework (`@Observable`, `withObservationTracking`) is in iOS 17 and macOS 14 | Apple documentation, "Observation" |
| `flatc --swift` output uses the `FlatBuffers` Swift package of the `google/flatbuffers` repository | FlatBuffers documentation, "Use in Swift" |
| macOS and Windows jobs run only on full runs | `CLAUDE.md` rule 16 |

### 6.2 The reference model (Rust, shared with feature 15)

Add to `backends/foundation_ui_wire`, behind the feature `reference` (default off):

```rust
// src/reference.rs
pub struct RefStore { /* BTreeMap<u32, RefNode>, reports, commands, cursors */ }
impl RefStore {
    /// A store with the screen root: id 1, kind STACK.
    #[must_use] pub fn new() -> Self;
    /// Applies one frame with the rules of section 6.3. Returns false for a rejected frame.
    pub fn receive(&mut self, bytes: &[u8]) -> bool;
    /// The snapshot as JSON text with a fixed key order (section 6.4).
    #[must_use] pub fn snapshot_json(&self) -> String;
}
```

`tests/reference_tests.rs` builds the conformance frames with `write_messages` for
`ClientCaps::native_current(Platform::Ios)`, except `native_mixed.bin`, which it builds
with `finish_frame` directly so that it holds a `web` member (the gate would remove it; the
fixture tests the reader's own defence). It writes the frames and the snapshots under
`backends/foundation_ui_wire/fixtures/native/` with `UPDATE_FIXTURES=1` and compares them
without it.

| Fixture | Content |
|---|---|
| `native_tree.bin` | `CreateNode(40, STACK)`, `SetProp(40, PADDING, 8 Point)`, `SetProp(40, AXIS, Vertical)`, `CreateNode(41, TEXT)`, `SetText(41, "Count")`, `AppendChild(40, 41)`, `CreateNode(42, BUTTON)`, `SetText(42, "0")`, `BindAction(42, TAP, "server:increment_counter")`, `AppendChild(40, 42)`, `AppendChild(1, 40)`, `AttachState(42, state_counter.bin)`; header 7/1/1 |
| `native_columnar.bin` | The same rows packed with `columnar_batch` |
| `native_mixed.bin` | `SetText(42, "a")`, `HtmlMorph(node 40, ReplaceChildren, "<b>x</b>")`, `NativeCommand(HAPTIC)`, `SetText(999, "x")`, `SetText(42, "b")`; header 7/2/2 |
| `native_replace.bin` | `ReplaceSubtree(40, [CreateNode(43, TEXT), SetText(43, "new"), AppendChild(40, 43)])`; header 7/3/3 |
| `native_unknown_kind.bin` | `CreateNode(60, UNKNOWN)`, `AppendChild(1, 60)`; header 7/4/4 |
| `native_behaviour.bin` | `UiBehaviour(40, SCROLL_LOCK)`; header 7/5/5 |

Each has an `.expected.json` next to it. `native_mixed`, `native_replace` and
`native_behaviour` are applied after `native_tree`; the snapshot is of the final store.

### 6.3 The apply rules

These rules are the contract for the reference model, the Swift store and the Kotlin store.

| Form | Effect on the store |
|---|---|
| `CreateNode` | Insert a record with that kind and no parent. If the id exists: replace the record, detach it from its parent, report `DuplicateNode`. Kind `UNKNOWN` or a number above the known kinds: kind `UNKNOWN`, report `UnknownKind` |
| `SetText` | `record.text = text` |
| `SetProp` | `record.props[prop] = value`. An unknown `PropId`: report `UnknownProp`, no change |
| `AppendChild` | Detach the child from its old parent; append its id to the parent's children |
| `InsertBefore` | Detach the child; insert it before `before_id` in the parent's children. `before_id` not a child of the parent: report `UnknownNode`, no change |
| `Remove` | Detach the node; delete it and every descendant |
| `ReplaceSubtree` | Delete every descendant of the node; clear its children; apply the nested rows with the same rules |
| `BindAction` | `record.actions[event] = action` |
| `UnbindAction` | Remove `record.actions[event]` |
| `AttachState` | Store the exact bytes on the target record. A property write cannot change this field. |
| `LiveMount` | Insert a record with kind `STACK` and `live = { kind, channel_id, transport, endpoint, resume_from }` |
| `MountWebView` | Set `record.webView = { parent_id, url }` on the node. A missing node follows the `UnknownNode` rule. The store builds no control; feature 18 mounts it (D46) |
| `NativeCommand` | Append `{ command, args }` to the command list; the args are `NativeArg` (the host runs it). An unknown command id: report `UnknownCommand`, nothing appended |
| `UiBehaviour` | Add the behaviour id name to `record.behaviours` (a sorted set). A name with no registered binding: report `UnknownBehaviour { row, node, name }`, no change |
| `MobileBehaviour` | Add the id name, or the `custom` name when the id is `UNKNOWN`, to `record.behaviours`. A name with no registered binding: report `UnknownBehaviour { row, node, name }`, no change |
| Any `web` member of an `Operation` | Report `UnsupportedPlatformOp { row }` |
| A union `NONE` or a number above the last member of its union | Report `UnknownOp { row }` |

A row that names a node id that is not in the store (as target, parent or child) reports
`UnknownNode { row, node }` and changes nothing. Node id 1 is the screen root. Ids 0 and 2
are not in a native store.

Messages: a `Message` with `operation.ui` or `operation.mobile` uses the rows above (a
`columnar` member uses the column layout of feature 03 section 6.4). A `Message` with
`data` passes it to a data listener of the target node; the reference snapshot records
only `{ "data": kind, "target": node }`. A `Message` with `control.error` is recorded in
`errors`. A `Message` with `control.state_expired` or `control.update_required` is
recorded in `errors` and calls the store's error callback with its own code
(`StateExpired`, `UpdateRequired`). A `Message` with `control.caps` is recorded in
`caps`. Pass the accepted caps frame once to `ActionCore.applyCapsFrame`. Report a core error through the host error callback.

Ordering: the rule of feature 09 section 6.4, with the same three classes of frame.

### 6.4 The snapshot format

```json
{
  "nodes": [
    { "id": 1, "kind": "STACK", "text": null, "props": {}, "children": [40],
      "actions": {}, "state_len": 0, "live": null, "web_view": null, "behaviours": [] }
  ],
  "reports": [ { "code": "UnknownNode", "row": 3, "node": 999 } ],
  "commands": [ { "command": "HAPTIC", "args": {} } ],
  "errors": [],
  "data": []
}
```

- `nodes` are sorted by id. Object keys are in the order shown.
- `props` keys are the `PropId` names; values are text: a length is `"8pt"`, `"50%"` or
  `"auto"`; a token is `"color:1"` or `"font:1"`; an enum is its name; a bool is `"true"`
  or `"false"`.
- `actions` keys are the `EventId` names.
- `behaviours` is a sorted list of names: the shared `BehaviourId` names and the custom
  mobile names.
- A report has `code`, `row`, and `op`, `node` or `name` when the rule gives one.

The Swift and Kotlin tests build the same JSON and compare it as parsed JSON, so
whitespace does not matter.

### 6.5 The Swift package

```
../ewe-ui-swift/
├── Package.swift
├── Sources/
│   ├── EweWire/                 generated Swift, copied from backends/foundation_ui_wire/generated/swift
│   ├── EweUI/
│   │   ├── NodeRecord.swift     @Observable final class NodeRecord
│   │   ├── NodeStore.swift      @MainActor final class NodeStore
│   │   ├── FrameApplier.swift   rows, the columnar adapter, ordering
│   │   ├── Reports.swift        Report, ReportCode
│   │   ├── Snapshot.swift       snapshotJSON() for tests
│   │   ├── ActionCore.swift     protocol ActionCore; struct EventInput
│   │   ├── EventBridge.swift
│   │   ├── LiveMountHost.swift  protocol Channel, protocol ChannelFactory, URLSessionChannelFactory
│   │   ├── CommandHost.swift    protocol CommandHost; SystemCommandHost
│   │   ├── Behaviours/          BehaviourBinding.swift, BehaviourRegistry.swift, ScrollLockBinding.swift
│   │   ├── Views/NodeView.swift, CoreViews.swift, FallbackView.swift
│   │   └── EweScreen.swift      the root view: EweScreen(store:)
│   ├── EweCoreFFI/              UniFFI Swift, from scripts/ui_native/generate-bindings.sh
│   └── EweCoreBinding/          adapts NativeCore to ActionCore and FrameListener to the store
└── Tests/EweUITests/            XCTest; Resources/ = the fixtures, copied by the sync script
```

`scripts/ui_native/sync-ios.sh` copies the generated Swift and the fixtures into the
package; `--check` fails when a copy differs. `EweCoreFFI` and `EweCoreBinding` need the
Rust static library; `Package.swift` adds them only when the environment variable
`EWE_CORE_XCFRAMEWORK` names an `.xcframework`, so `swift test` runs with no Rust build.
`scripts/ui_native/build-ios.sh` builds `foundation_ui_native` for `aarch64-apple-ios` and
`aarch64-apple-ios-sim` and makes the `.xcframework` with `xcodebuild -create-xcframework`.

**Key types**

```swift
@Observable public final class NodeRecord {
    public let id: UInt32
    public var kind: NodeKind
    public var text: String?
    public var props: [PropId: PropValue]        // PropValue: a Swift enum over the 7 kinds
    public var children: [UInt32]
    public var actions: [EventId: String]
    public var state: Data?
    public var live: LiveMountSpec?
    public var behaviours: Set<String>          // shared behaviour names and custom mobile names
    public var webView: WebViewMountSpec?       // the row only; feature 18 mounts the control
    @ObservationIgnored public var parent: UInt32?
}

public struct WebViewMountSpec { public let parentId: UInt32; public let url: String }

@MainActor public final class NodeStore {
    public init(gapTimeout: Duration = .milliseconds(1000),
                maxFrameBytes: Int = 4 * 1024 * 1024,
                commands: CommandHost? = nil, live: LiveMountHost? = nil)
    public func record(_ id: UInt32) -> NodeRecord?
    /// Returns false for a rejected frame. Never throws.
    @discardableResult public func receive(_ frame: Data) -> Bool
    public private(set) var reports: [Report]
    public func setCursor(stream: UInt64, sequence: UInt64)
    public var onGap: ((_ stream: UInt64, _ resumeFrom: UInt64) -> Void)?
    public var onError: ((_ code: ErrorCode, _ message: String) -> Void)?
}

public protocol ActionCore: Sendable {
    func hello() -> Data
    func applyCapsFrame(_ frame: Data) throws
    func trigger(reference: String, event: EventInput) async throws -> Data?
}

@MainActor public final class EventBridge {
    public init(store: NodeStore, core: ActionCore)
    /// Called by a view. `event` is the lower-case EventId name: "tap", "change", ….
    public func send(_ event: EventId, node: UInt32, value: String = "", checked: Bool = false)
}

public protocol Channel: AnyObject { func close() }
public protocol ChannelFactory {
    /// Calls `onFrame` on the main actor for each frame. `transport` is sse, websocket or http.
    func open(endpoint: URL, transport: LiveTransport, streamId: UInt64, resumeFrom: UInt64,
              onFrame: @escaping @MainActor (Data) -> Void,
              onClose: @escaping @MainActor (Error?) -> Void) -> Channel
}
public protocol CommandHost { @MainActor func run(_ command: NativeCommandId, args: [String: PropValue]) -> Bool }
```

**Views.** `NodeView(id:)` reads `store.record(id)` and switches on `kind`:

| Kind | SwiftUI view | Props used |
|---|---|---|
| `STACK` | `VStack` or `HStack` by `AXIS` | `SPACING`, `ALIGN`, `PADDING`, `BACKGROUND` |
| `TEXT` | `Text(record.text ?? "")` | `COLOR`, `FONT` |
| `IMAGE` | `AsyncImage(url:)` from `SOURCE` | `WIDTH`, `HEIGHT` |
| `BUTTON` | `Button(record.text ?? "") { bridge.send(.tap, node: id) }` | `ENABLED` |
| `TEXT_INPUT` | `TextField(placeholder, text: binding)`; the binding sends `.change` with the value | `VALUE`, `PLACEHOLDER`, `ENABLED` |
| `TOGGLE` | `Toggle(isOn: binding)`; the binding sends `.change` with `checked` | `CHECKED`, `ENABLED` |
| `LIST` | `LazyVStack` of the children | `SPACING` |
| `SCROLL` | `ScrollView` of the children | — |
| `SPACER` | `Spacer()` | — |
| `OVERLAY` | A `ZStack` layer above its parent's content | `BACKGROUND` |
| `UNKNOWN` | `FallbackView`: an empty view with the accessibility label "unsupported content" | — |
| web view mount | No view in this feature. The store holds `webView`; feature 18 mounts the `WKWebView` (D46) | `WIDTH`, `HEIGHT`, `HIDDEN` |

**Behaviour bindings.** `Behaviours/` holds the protocol `BehaviourBinding` and the registry
`BehaviourRegistry.standard`, as feature 16 section 6.6 defines. `NodeView` folds the
bindings of `record.behaviours` over its content. `ScrollLockBinding` gives
`content.scrollDisabled(true)`. A name in `record.behaviours` with no binding reports
`UnknownBehaviour` and the node renders without it (I11).

The shared set is `BehaviourId` (D56). A `MobileBehaviour` with `custom` names a behaviour
that only the app knows. The registry is keyed by name, so the app registers that name with
the same call that the standard registry uses for a shared behaviour (feature 16 section
6.6).

Every kind applies `A11Y_LABEL` (`.accessibilityLabel`), `HIDDEN`, `WIDTH` and `HEIGHT`
(`.frame`). Tokens: `ColorToken` id `n` is `Color("ewe-color-\(n)", bundle: .main)` and
`FontToken` id `n` comes from a table that the app passes to `EweScreen`. A missing asset
falls back to the primary colour and the body font.

**The event bridge `send`:** look up `record.actions[event]`; none means return. Read the bound control’s record. The parent number describes the tree structure only. Build `EventInput { node_id,
event_name: lower-case event name, value, checked, parent_node: immediate parent id or 0, state: record.state or empty }`. Start a `Task` and await `core.trigger`. On the main actor, apply an immediate frame when present.

```swift
if let frame = try await core.trigger(reference: reference, event: input) {
    store.receive(frame)
}
```

A socket handoff returns `nil`. The host routes each incoming frame to the store once, through the socket reader or a live mount. A thrown error goes to `store.onError` with
code `ActionFailed` and the error text.

**`LiveMountHost`:** observes store changes after each `receive`: for each record with
`live != nil` that is now attached under the screen root and has no channel, `open`; for
each channel whose record is gone, `close`. `Local` transport opens nothing: frames come
from the core's `FrameListener` (the `EweCoreBinding` target passes them to
`store.receive`). On `onGap`, close and open again with the cursor as `resumeFrom`.
`URLSessionChannelFactory`: SSE with `URLSession.bytes(for:)` reading `event:`/`data:`
lines and base64-decoding `data` (the binary frame convention of the current servers);
WebSocket with `URLSessionWebSocketTask` (one binary message is one frame); HTTP with one
`data(for:)` request whose body is size-prefixed frames. The resume parameters are the
query items `stream_id` and `resume_from`, as on the web (feature 11 section 6.5).

**`SystemCommandHost`:** `HAPTIC` gives `UIImpactFeedbackGenerator().impactOccurred()`;
`OPEN_URL` gives `UIApplication.shared.open`; `SHARE` presents a
`UIActivityViewController`. On macOS (tests) it is not compiled; tests use a fake.

### 6.6 Fault tables

**`receive`**

| Step that fails | What the system does | What the caller sees | What is left behind |
|---|---|---|---|
| Size, verifier or identifier check | Adds a report `BadFrame` or `TooLarge` | `false` | nothing |
| A row (other platform, unknown node, unknown op, unknown kind, unknown behaviour) | Adds a report; applies the next row | `true` | The other members are applied. A frame is not atomic; each member names its node |
| The gap timer fires | Drops held frames of that stream; calls `onGap` | `onGap` | The cursor stays |

**`send`**

| Step that fails | What the system does | What the caller sees | What is left behind |
|---|---|---|---|
| No action bound | Returns | nothing | nothing |
| `core.trigger` throws | Calls `onError` | `onError(ActionFailed, text)` | The store is unchanged |
| The answer holds a `control.error` message | `receive` records it in `errors`; `onError` with its code | `onError` | The store is unchanged |
| The answer holds a `control.state_expired` message | `receive` records it in `errors` and calls `onError(StateExpired, …)` | `onError(StateExpired, …)` | The nodes stay. The app reloads the state of its roots |
| The answer holds a `control.update_required` message | `receive` records it in `errors` and calls `onError(UpdateRequired, …)` | `onError(UpdateRequired, …)` | The nodes stay. The app tells the user to update |

### 6.7 The example and CI

- `../ewe-ui-swift/Examples/Todo`: a small Xcode project (or a Swift package app target) that links
  the `.xcframework` of the `ui_todo` core (the Rust crate `examples/ui_todo/native`). The
  app shows the D48 todo list: an "Add" button that opens a sheet with a text field, a long
  scrolling list with scroll lock behind the sheet, a done toggle on each row, a delete
  button that opens a confirm alert and whose second delete the domain rejects, a
  notification after an add or a delete, a filter (all, open, done) bound to a `host:` action
  in the core, and a count of open items that follows a live mount. The dialog, dismiss,
  scroll lock and transition behaviours come from feature 16. Its `README.md` gives the build
  and simulator commands.
- Run the macOS job for Swift package full runs and for monorepo full runs that change the wire or native core.
  Check out the Swift package beside the monorepo at the revision declared by the build. Run:
  `scripts/toolchain/check.sh --scope apple`, `scripts/ui_native/sync-ios.sh --check`,
  `scripts/ui_native/generate-bindings.sh --check`,
  `swift test --package-path ../ewe-ui-swift`, and `scripts/ui_native/build-ios.sh`
  followed by `xcodebuild build` of the example for the simulator.

Use `frame_state_custom.bin` and `action_increment_custom.bin` from the wire fixtures.
Check that nodes 40 and 42 receive the bytes of `state_counter_custom.json` and that a submit on node 42 returns them unchanged.

## 7. Tests

Rust tests are in `backends/foundation_ui_wire/tests/`. Swift tests are in `mobile/ios/Tests/EweUITests/`.

| Law or scenario | Test | Oracle |
|---|---|---|
| The reference model follows section 6.3 | Rust `reference_tests::native_packages_share_reference_snapshots`, `mixed_rows_report_errors_and_apply_the_remaining_rows`, and `ordered_pushes_hold_gaps_and_ignore_duplicates` | example |
| I1; Scenarios: tree, mixed, replace, behaviour | `ConformanceTests.testWireFixtures` compares the Swift snapshots with the reference model. | stateful model (the reference snapshots) |
| The columnar member; Scenario: columns | `ConformanceTests.testWireFixtures` checks the column fixture. | metamorphic |
| I2; Scenario: web member | `ConformanceTests.testAllWebRowsAreReported` checks a report for each web member. | example |
| I3 | `RendererTests.testUnknownRowPreservesTheNextOperationAndDeliversCapabilitiesOnce` checks the unknown node report and the next operation. | example |
| I4; Scenario: one record notified | `RendererTests.testOrderingAndObservation` observes two records. | example |
| I5 | `RendererTests.testOrderingAndObservation` reads the changed record immediately after `receive`. | example |
| I6; Scenario: live gap | `RendererTests.testOrderingAndObservation` and `.testGapReconnectsAndRemovalCloses`. | stateful model |
| I7; Scenarios: tap, unbound | `RendererTests.testEventUsesStateOnControlAndReportsFailure` and `.testTapReadsFreshAttachmentAndLaterChannelFrame`. | example, fault |
| I8; Scenario: live mount | `RendererTests.testGapReconnectsAndRemovalCloses` opens on attach, reopens at the stored cursor, and closes on removal. A local mount leaves the connection count at two. | example |
| I9; Scenario: unknown command | `MobileOperationTests.testNativeCommandsWebViewAndCustomBehaviour` reports an unknown command and runs one haptic command. | example |
| I10 | Review item: the package has no `JavaScriptCore` import and no dynamic loading call | expected outcome |
| I11; Scenarios: behaviour, unknown behaviour | `BehaviourTests.testBehaviourAppliesToOneNodeAndReportsUnknownRows` and `MobileOperationTests.testNativeCommandsWebViewAndCustomBehaviour`. | example |
| U6; Scenario: WebView mount row | `MobileOperationTests.testNativeCommandsWebViewAndCustomBehaviour` checks the stored URL and parent. | example |
| Scenario: bad bytes | `RendererTests.testMalformedFramesAndUnknownNode` tests malformed bytes and each proper prefix. | property |
| Views build | `RendererTests.testEveryCoreViewLaysOut` lays out the screen in a macOS hosting view. | example |
| Caps delivery | `RendererTests.testUnknownRowPreservesTheNextOperationAndDeliversCapabilitiesOnce` checks one delivery. | example |
| I8 of feature 01 (four languages read one fixture) | `ConformanceTests.testWireFixtures` reads the shared fixtures. | example |


### Action state regression check

Run `RendererTests.testTapReadsFreshAttachmentAndLaterChannelFrame` in the integrated Swift package.
The test sends two different state byte sequences to the same control.
Each tap carries the current sequence. A sibling with no state sends empty bytes.
The parent has its own bytes. The action keeps the parent identity but uses the control's bytes.
The action returns no immediate frame. A later live-channel frame updates the control.
The iPhone simulator run passes all six renderer tests and all three behavior tests.

## 8. Tasks

- [x] 1. `reference.rs`, the conformance fixtures and snapshots, with the Rust tests.
- [x] 2. The package skeleton; `sync-ios.sh`; `WireTests`.
- [x] 3. `NodeRecord`, `NodeStore`, `Reports`, `Snapshot`.
- [x] 4. `FrameApplier` and the cross-platform rows; `ConformanceTests`.
- [x] 5. The columnar member, the mobile rows (`MountWebView`, `NativeCommand`, `MobileBehaviour`), the `UiBehaviour` rows, the web-member reports.
- [x] 6. Ordering and the gap timer.
- [x] 7. `ActionCore`, `EventBridge`.
- [x] 8. `LiveMountHost` and `URLSessionChannelFactory`.
- [x] 9. `CommandHost`.
- [x] 10. The views, the behaviour bindings and `EweScreen`; the smoke test.
- [x] 11. `EweCoreBinding`, `build-ios.sh`, the example app.
- [x] 12. The CI step.
- [x] 13. Update `progress.md` and `learnings.md`.
- [x] 14. Write or update the package and starter README files.
      Show how to run the iOS starter. Include generated bindings and the Swift fixture checks.

## 9. Verify

```bash
cargo run --locked --profile uat -p foundation_ci -- toolchain-check --scope apple
cargo test --locked -p foundation_ui_wire --profile uat --features reference
cargo clippy --locked -p foundation_ui_wire --profile uat --no-deps --features reference -- -D warnings
native-task task run native:bindings:sync-ios --check
native-task task run native:release:prepare --output target/native-ui/candidate
native-task task run native:release:verify --candidate target/native-ui/candidate --templates ios
native-task task run native:todo:test-ios
```

The integrated release verification runs the Swift package tests and builds the starter.
Run the native commands on macOS with Xcode. Use the hosted Apple results on other systems.
The historical signed 0.1.2 starter builds on Xcode 27.2 with an App Intents extraction warning.
Its source stays at the published revision.
The current starter skips extraction for its own target. It builds without warnings and preserves its property list.
The Todo application and test targets skip extraction and preserve their bundle metadata.
The unsigned 0.1.5 candidate prepares both archives and verifies both starter builds.
Its archived Swift package passes 32 tests. The archive uses the earlier starter project settings.
The corrected TodoOnDevice suite passes five cases. The theme case requires its separate opt-in run.
The TodoServer scheme at `2f0a26288` passes its fresh-store Add, normal data-service, and offline audio tests.
Xcode 27.2 builds both targets without compiler warnings and runs the tests on the iOS 27.0 simulator.
The resulting server frame contains the remote task and excludes the on-device-only task.
[Rotation issue 1339](https://github.com/ewe-studios/ewe_platform/issues/1339)
[Xcode issue 1337](https://github.com/ewe-studios/ewe_platform/issues/1337) records the warning.
The [acceptance audit](../../completion-audit.md#tagged-apple-cases-with-separate-fixtures) records the skipped cases and their separate fixtures.

## 10. Done when

- [x] The package and starter README files are current. Its examples and validation commands pass.
- [x] The current unsigned candidate builds both archives and verifies both starter builds.
- [x] The current simulator replays prove the disjoint local and remote application behavior.
- [x] Complete the warning-free simulator build. [TodoServer warning fix](https://github.com/ewe-studios/ewe_platform/commit/2f0a26288)
- [x] Each invariant and scenario has current evidence in section 7 and the verification record.
- [x] The Swift snapshots equal the reference snapshots for every conformance fixture.
- [x] The simulator example adds, completes, and deletes a Todo. It checks filtering and the live count.
      The dated [progress record](../../progress.md) includes the Xcode version.
      [Feature 32](../32-portable-view-targets/feature.md#optimistic-deletion) defines the current repeated-delete result.
- [x] Review the story checklist after the warning-free command checks pass.

### Reviewer story check

| Story | Reviewed evidence |
| --- | --- |
| S1. Show a frame. | The Swift conformance suite matches the tree, column, and replacement snapshots. The Todo applications show the selected store. |
| S2. Run a bound action. | The renderer test sends the control's current state. The simulator Add tests verify the resulting mutations. |
| S3. Follow a server stream. | The live mount test opens a channel on attachment. The action state test applies the later channel frame. |
| S4. Dispatch haptic feedback. | The native command test sends one haptic command to the test host. The iOS host maps it to `UIImpactFeedbackGenerator.impactOccurred()`. |
| S5. Store a web view mount row. | The mobile operation test checks the stored address and parent. |
| S6. Receive a web member. | The conformance test reports each web row. |
| S7. Receive an unknown node. | The renderer reports the missing node and applies the next valid operation. |
| S8. Receive an unknown kind. | The conformance suite compares the `native_unknown_kind` fixture with the reference snapshot. |
| S9. Resume a live region. | The channel test checks reconnection at the stored cursor and closure on removal. |

The Swift sources have no JavaScriptCore import or dynamic library loading call.
The simulator covers renderer behavior and command dispatch. Haptic sensation requires a physical device.

---

_Created: 2026-11-13_
