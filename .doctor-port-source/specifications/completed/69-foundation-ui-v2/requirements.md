---
description: "foundation_ui v2: one FlatBuffers contract that carries UI, data and actions across the web, mobile, WebAssembly and compiled Rust; one action model; platform capabilities at the edges; live mounts on every platform."
status: "complete"
priority: "high"
created: 2026-11-13
author: "Main Agent"
metadata:
  version: "1.0"
  last_updated: 2026-11-29
  estimated_effort: "large"
  tags: [ui, flatbuffers, wire, actions, signed-state, web, native, live-mounts]
  skills: [story-driven-specification, specifications-management, rust-clean-code, rust-valtron-usage, test-driven-development, android-material-design, ios-human-interface-design]
  tools: [flatc, cargo, node, pnpm, swift, gradle]
has_features: true
has_fundamentals: false
builds_on: "specifications/completed/39-foundation-wasm-ui"
related_specs:
  - "specifications/completed/39-foundation-wasm-ui"
  - "specifications/completed/42-ui-component"
  - "specifications/52-tauri-foundation-platform"
  - "specifications/completed/76-shared-context"
features:
  completed: 36
  uncompleted: 0
  total: 36
  completion_percentage: 100
---

# Spec 69: foundation_ui v2

_Written in ASD-STE100 Simplified Technical English (STE). Code and identifiers stay as they
are._

## 0. Glossary and abbreviations

| Term | Meaning |
|---|---|
| ASD | AeroSpace and Defence Industries Association of Europe, the owner of the STE standard ASD-STE100 |
| UI | user interface |
| DOM | Document Object Model, the tree of elements in a browser page |
| WASM | WebAssembly |
| JS / TS | JavaScript / TypeScript |
| SSE | Server-Sent Events, a one-way HTTP stream from server to client |
| HTTP | hypertext transfer protocol |
| HMAC | hash-based message authentication code |
| AEAD | authenticated encryption with associated data |
| CI | continuous integration |
| id | identifier |
| FlatBuffers | A binary format with a schema. A reader follows offsets in the received bytes; it does not parse |
| `flatc` | The FlatBuffers schema compiler. It generates code for Rust, TS, Swift and Kotlin |
| schema | The `.fbs` files in `backends/foundation_ui_wire/schema/` |
| frame | One `Frame` table: a message from logic (server, WASM or Rust) to a renderer |
| op | One operation in a frame, for example "set the text of node 42" |
| form | One member of the `Op` union. A change has one form |
| cross-platform form | A form that every platform applies |
| platform form | A form that only the web, or only mobile, applies |
| columnar form | One `Operation` field that holds many shared operations, column by column (`ColumnarBatch`) |
| node | One UI element. It has a `u32` node id |
| `primal-id` | The node id as an HTML attribute on the web. The `html!` macro assigns it at compile time |
| mount surface | What renders the frames: `Web` (a browser or a WebView) or `Native` (SwiftUI or Jetpack Compose) |
| action | A named function that an event triggers |
| origin | Where an action runs: `server:` or `host:` (the page, the WASM module or the app's Rust core) |
| scope | Where an action exists: every platform, web only, or mobile only |
| action reference | The text `origin:name`, for example `server:toggle_todo` |
| registry | A map from an action name to an action. The app builds it |
| action manager | The code that reads an action reference, checks origin and scope, and routes the call |
| signed state | The state of one component, with a tag that proves the server made it |
| component root | The top node of a component’s view |
| live mount | A node region that opens a channel and applies the frames that arrive |
| stateless action | An action that needs no per-user memory on the server replica that runs it |
| live mode | The current mode: the server holds a signal graph and pushes frames |
| gate | The one code path that removes ops a mount surface must not receive |

## 1. Overview

**North star (owner decision D35).** One FlatBuffers contract carries structured UI, data and
actions across the web, mobile, WASM and compiled Rust. One action model serves every surface.
Each platform supplies the capabilities that only it can provide.

This specification is the design that follows the research in [`research/`](./research/README.md)
(pull request #157). The research holds 40 owner decisions (D1 to D40). They are fixed input.
Read `research/README.md` section 3 before you read this file.

**This is not a redesign of the parts that work (D40).** Signals, the mount islands, the HTML
morph, `primal-id`, scoped JS and the live mode stay. The work order is the web first, then
native (D4).

### 1.1 Goals

1. **One contract.** A `foundation_ui_wire` crate holds one schema. `flatc` generates Rust, TS,
   Swift and Kotlin from it (D7, D21).
2. **One action model.** An action has a name, a platform scope and an origin. A registry holds
   it. One manager routes it. The web keeps its `<script>` functions as `host:` actions with
   scope `web` (D22, D23, D31, D37, D50).
3. **Reuse plus platform capabilities.** The standard and the shared runtime are written once.
   Each platform implements its capabilities behind small interfaces (D38).
4. **Live mounts everywhere.** `mount-stream` and `mount-data` have the same semantics on the
   web and on mobile (D39).

### 1.2 Out of scope

- Tauri content (D2). Stored `foundation_ai` data (D26). The native update policy (D33).
- A prescribed store, cache or session table (D15). A new transport (D25). A nonce store (D14).
- A remote procedure call layer for actions (D18).

## 2. Decisions

### 2.1 Owner decisions

D1 to D40 are in [`research/README.md`](./research/README.md) section 3. This specification
does not repeat them. Each feature names the decisions it implements.

The [action delivery study](research/15-actions-signals-and-rendering.md) records HTTP deadlines, WebSocket handoff and local scope ownership.

### 2.2 Recommendations adopted (the owner confirms these at approval)

The research left eight questions open. Each had a recommendation. This design adopts the
recommendations below. Each one is isolated, so a different answer changes one place.

| # | Question | Adopted | Where it lives |
|---|---|---|---|
| A1 | Q6: tier threshold | No threshold: D41 (closed by the owner) makes the columnar batch one operation type in the message list, and the sender picks it | Feature 03, the `columnar` field of `Operation` |
| A2 | Q9: primitive set | Stack, Text, Image, Button, TextInput, Toggle, List, Scroll, Spacer, Overlay. The enum is append-only, so a later primitive is an addition | Feature 02, `NodeKind` |
| A3 | Q18: state expiry | Configuration, default 24 hours, with a reload on expiry | Feature 04, `StateConfig::ttl` |
| A4 | Q26: WebView mount | A whole screen and island regions | Features 14 and 15 |
| A5 | Q27: first native behaviours | Only the behaviours that the first native screens use; the build check keeps the matrix complete | Feature 16 |
| A6 | Q28: action error | Not a case on a result type. The action returns `Result<(), ErrorTrace<ActionError>>`, and a failure becomes a `Control { error }` message (D52) | Feature 05 |
| A7 | Q30: `#[remote_action]` | Not added. The `server:` origin states the location. Add it only when a generated client call must differ | Feature 06 |
| A8 | Q31: scope and origin syntax | `#[action]`, `#[action(web)]`, `#[action(mobile)]`; `registry.register(Origin::Server, action)` | Features 05 and 06 |

### 2.3 Design refinements over the research (the owner confirms these at approval)

The research is not the design. Where the research left a gap or two forms of one thing, this
design makes one choice. Each row says why.

| # | Research | This design | Why |
|---|---|---|---|
| R1 | `Body.StateUpdate: SignedState`, and a dispatcher sketch that puts ops and state in one frame | State travels only as the cross-platform op `AttachState`. There is no `StateUpdate` body | A change has one form (D36). The state rides on the view (research 07). One frame holds the view and its state, so they cannot arrive apart |
| R2 | State in a frame | A byte vector owned by the selected signer. | The renderer returns the exact bytes. The wire checks the size. The host signer verifies the format. |
| R3 | The shared runtime crate has no name | `foundation_ui_runtime` | `foundation_ui_traits` stays `no_std` and dependency-free (research 02 section 4) |
| R4 | The cross-platform set has six forms | It adds `InsertBefore`, `BindAction`, `UnbindAction`, `AttachState` and `LiveMount` | A list insert, an event binding, the state and a live mount exist on every platform. Each has one form. D59 confirms the result: the shared set is twelve types, and the shared behaviour joins it (D56) |
| R5 | The 19 `DomOp` variants "become the web subset" | Sixteen web forms carry them; five variants use four shared types (feature 02 section 6.4) | D27 needs the same web function before the old code retires. D53 and D59 give the exact split |
| R6 | `ClientHello` sends only a hash of the action names | The server sends its `server:` action list in `ServerCaps.actions`; the client adapts down | A hash alone cannot tell the client which actions the server has (D54) |
| R7 | "a struct named after the function" | The struct has the same identifier as the function | It is the literal reading of D23. The name is the tag (D31). D50 states the same rule, with `origin()` and `scope()` on the struct |
| R8 | `force_align: 8` only | The schema sets `force_align: 8`, and the Rust writer has an alignment helper and a test | Measured with the pinned `flatc` 25.9.23 and with 25.12.19: the generated Rust writer calls `create_vector` with no alignment, and the Swift writer calls `addVectorOf` with no alignment. The TypeScript and Kotlin writers do emit `startVector(8, n, 8)`. The frame writer is Rust only, so one helper makes the rule true (feature 01 section 6.6) |
| R9 | The source document writes `html! { ctx, Some(&state), … }` for a view with state | The macro takes the state as an optional third field: `html! { ctx, receiver, Some(&state), … }` (D51) | `html! { ctx, receiver, … }` is already the reactive form of spec 39, and it must keep working (D40). A separate field that the macro counts is the smallest change that it can tell apart |

### 2.4 Owner decisions from the approval review (2026-11-13)

These decisions come from the owner's review of this specification. They override the text
below and the feature files where they differ. The feature files are revised one time, after
the review of every item is complete. Until then, this section is the rule.

| # | Decision | Replaces |
|---|---|---|
| D41 | **A frame is one list of operations.** `Frame { …, operations: [Operation] }`. Each operation says its own type, so the count (one or more) does not matter. The columnar batch of UI operations is one operation type in that list; the reader opens it and applies the operations inside. Plain Arrow data is another operation type: a user-defined data message, not a UI operation. The typed data table, the MessagePack block, the hello answer and an error are operation types in the same list. There is no `Body` union above the list, no tier choice by the framework and no threshold. A sender puts in the list what it wants; the delivery handler decides (D16). Read this with D44 and D45: the list is `FrameMessage.messages`, one `Message` for each item, and `Message` holds `operation`, `data` or `control`. | A1 (`columnar_threshold`, default 64); the `Body` union of section 5.4; the tier choice of feature 03; the `Body` cases in features 01, 07, 09, 11, 14 and 15 |
| D42 | **The ten core elements are accepted** (Stack, Text, Image, Button, TextInput, Toggle, List, Scroll, Spacer, Overlay). **Operations are grouped by who cares.** The shared UI operations are one specific type (`UiOperation`), which every platform applies. Web needs are a separate type (`WebOperation`); mobile needs are a separate type (`MobileOperation`). The `Operation` union of a frame holds these types beside the columnar batch, the data messages, the hello answer and the error. A reader ignores a type that it does not care about. A new platform need is a new member of its own type, or a new type; it does not change the shared type. The platform of an operation is its type, so no form-to-platform table is needed. The server still removes the web type for a `Native` mount before it sends (App Store 2.5.2); the reader's "ignore" rule is the second defence. | A2 as "adopted"; the flat 24-member `Op` union of feature 01; the form-to-platform table of feature 02 |
| D43 | **If a thing can be a specific message type, make it one.** The reader then identifies it in one step from its type. It does not inspect a code, a flag or a string inside a general message. This rule applies to every part of the schema. | Any general message that carries a kind code where a type can carry the kind |
| D44 | **One list item is a unit with optional fields, one for each kind.** `table Operation { ui: UiOperation; web: WebOperation; mobile: MobileOperation; columnar: ColumnarBatch; arrow: ArrowData; table: DataTable; msgpack: MessagePackBlob; caps: ServerCaps; error: ActionError; }`, and every field can be absent. `Frame.operations: [Operation]` is the one list, and the list order is the apply order; there is no second level of lists. A unit normally has one field set. A unit can have `web` and `mobile` set together: the same step, done one way on the web and another way on mobile. Each reader reads the fields that it cares about and ignores the others. A new platform need is a new field or a new member of a platform union. | The `Operation` union with wrapper members in the D42 text; `OpRow` and `OpBatch` of feature 01 |
| D45 | **Operations, data carriers and control messages are three types.** `table Operation { ui; web; mobile; columnar }` is a change to the view. `table Data { target_node; arrow; table; msgpack }` is data for the app's own code. `table Control { caps; state_expired; update_required; error }` is about the connection or the request. `table Message { operation: Operation; data: Data; control: Control }` is one unit, with one of the three set. `Frame.messages: [Message]` is the one list, and its order is the order. `StateExpired` and `UpdateRequired` are their own types (D43); `ActionError` is for the other errors. The web-and-mobile-in-one-unit rule of D44 stays inside `Operation`. | The data and control fields on `Operation` in D44; `Frame.operations` becomes `Frame.messages`; the `ErrorCode` values `StateExpired` and `UpdateRequired` |
| D46 | **The WebView is a native control in the schema, and the app or a frame decides where it goes.** As Tauri does, the framework provides a control that makes it easy to load a WebView. A frame can place it: `MountWebView { node_id; parent_id; url }` is a member of `MobileOperation` and its own specific type (D43). It says where to mount and what to load; the normal typed properties on `node_id` (width, height, hidden) say how to display it. The native app takes it from there. The app's own code can also place the same control. The place is free: a full screen, a specific view or a component. The framework sets no rule for it. Inside the WebView, the web runtime works as it does in a browser: it points at the endpoint and loads the page. The transport is free: an HTTP server, a Rust backend in the app through an inter-process communication (IPC) socket, or another way. The messages are the same on every transport. On HTTP, the headers mark clearly which message is ours and which is generic. **The control is later work**, after the web and the native renderers. **We build our own control from the Tauri and wry source**: we take the code, change it to fit our design, or copy a part and make it better. It is not a small copy: the WebView control feature starts with a deep study of the Tauri and wry source and pulls out every good part that fits (the WebView setup on each platform, the custom URL scheme handling, the message bridge, the lifecycle). `research/14-webview-control.md` is the first step: it shows that Tauri as the app shell does not fit, because Tauri owns the root view on mobile. Each copied part and its source go in the `NOTICE` file, as the MIT and Apache-2.0 licences of Tauri and wry ask. | A4. `NativeControl` with `WEB_VIEW` in feature 01 becomes the specific type `MountWebView`. `WebViewControl` moves out of features 14 and 15 into its own later feature (18, "WebView control"), whose first step is the deep study of the Tauri and wry source. Features 10 and 11 state that a transport is any object with a `send` function, with an IPC socket as an example |
| D47 | **One root `Frame` that is a `FrameRequest` or a `FrameMessage`.** `union FrameKind { FrameRequest, FrameMessage }` and `table Frame { schema_version; stream_id; sequence_id; kind: FrameKind }`. `Frame` is the one root (FlatBuffers needs a table as the root, so a thin table holds the union). `FrameRequest { action: ActionRequest; hello: ClientHello }` goes from a client to the logic (server, WASM or Rust core). `FrameMessage { ack; messages: [Message] }` goes from the logic to a client, with `Message { operation; data; control }` (D45). The receiver reads `kind` and knows which one it has, in one step (D43). A receiver that gets the wrong kind for its side rejects it with a typed error. **One identifier and one content type on HTTP: `application/primal-frame`.** The header says that the message is ours; `kind` says what it is. **(1) Clarification (2026-11-14).** `FrameMessage.ack: ulong` is the `Frame.sequence_id` of the request that the message answers, and 0 for a push. The root holds `schema_version`, `stream_id` and `sequence_id` for both kinds, so the two members do not repeat them: `ActionRequest { action; node_id; input; state }` and `ClientHello { vocabulary_version; platform; mount; resume_from }`. Only `frame.fbs` declares `root_type` and `file_identifier`. The reader checks the one identifier and then the kind; a wrong kind is `WireError::WrongKind`, and `kind` of `NONE` is `WireError::NoKind`. | The three roots `Frame`, `ActionRequest` and `ClientHello` of feature 01, with their three identifiers; the content type `application/primal-action` of features 09 and 10 |
| D48 | **A simple todo list proves every platform.** The example app is a todo list, on the web, iOS and Android, from one set of templates and actions. Its parts: (1) an "Add" button that opens a dialog with a text field; (2) a long list of items that scrolls; (3) scroll lock: the list behind an open dialog does not scroll; (4) a toggle on each item for "done"; (5) a delete button on each item that opens a confirm dialog, with a domain rule that rejects a second delete; (6) a notification after an add or a delete; (7) a filter (all, open, done) as a `host:` action that runs on every platform; (8) a count of open items that updates over a live mount when another client changes the list; (9) on the web only, a small page script as a `host:` action with scope `web` (D50). A native form is written for each behaviour that the todo list needs: dialog, dismiss, scroll lock and transition. The other behaviours get a native form when a screen needs them. The build check for a missing native form stays. | A5; the counter example of features 10, 11, 14 and 15; `scroll_lock` as the only first native binding in feature 16 |
| D49 | **An action returns a normal Rust `Result` with the project's error stack. D52 gives the final return type:** `async fn name(ctx: &Context, event: Interaction<T>) -> Result<(), ErrorTrace<ActionError>>`, with `ErrorTrace` from `backends/foundation_errstacks` and `ActionError` the wire error type. The action writes what it produces to the receiver (D52). `?`, `change_context` and `attach` work as in the other crates. The dispatcher logs the full stack on the server and sends the client a `Control { error }` with a short message; the stack details do not go to the client. The first form of D49 kept `Response { UIUpdate, DataUpdate }`; D52 removes that type. | A6 (`Response::Error`, `Response::failed`) in features 05, 06, 07 and 08 |
| D50 | **The action markers.** (1) Two origins: `server` (a call to the server over any transport) and `host` (a call to the local host: the page, in JavaScript or WASM, on the web; the app's Rust core on a phone). `js:` and `native:` are gone; both are `host:`. The host's registry holds page script functions and compiled actions under one name space, and the action manager does not care which kind it finds. (2) Scope is a different question from origin: origin says where the call goes at run time; scope says which platform has the action (all, `web`, `mobile`), and the build uses it to put the action in a client bundle or leave it out. A page script function is `host` with scope `web`. (3) One marker carries both: `#[action]` has no limit (it can run on the server and on the host, on every platform); `#[action(server)]`, `#[action(host)]`, `#[action(host, web)]` add a limit. (4) The macro generates a struct with exactly the function's name, with the name, `origin()` and `scope()`. (5) `registry.register(add_todo)`: the registry reads the origin from the struct. (6) In a Rust template, `on:tap={add_todo}`: the macro writes the reference; a page script function is text, `on:tap="host:focus_field"`. (7) A plain `#[action]` runs on the host when the host's registry has it; if not, the call goes to the server. **(8) Clarification (2026-11-14).** D50 (3) and (7) need one type rule: `origin()` returns `Option<Origin>`. `Some(origin)` is a limit, and `None` is the limit-free case of a plain `#[action]`. `register(action)` puts a `None` action under both `Server` and `Host`; a `Some` action goes under its one origin. The action manager falls forward to the server only for a `None` action: a `host:` reference with no local entry gives a server entry of the same name, so the manager sends `server:<name>`. A `Some(Host)` action with no local entry gives `UnavailableOrigin`, as before. | A8; the three origins `server:`, `native:`, `js:` of D37; `registry.register(Origin::…, action)` and `declare_js` in feature 05; the `origin:path` binding form in feature 08; `Origin::Js`, `Origin::Native` and the route table rows for them in features 05, 07, 10 and 13 |
| D51 | **`html!` takes an optional third field for the state.** The forms are `html! { <template> }` (pure, as today), `html! { ctx, receiver, <template> }` (reactive, as today) and `html! { ctx, receiver, Some(&state), <template> }`; `None` in the third field equals the two-field form. The macro counts the fields before the template. The receiver stays the thing that takes the operations; the state is a separate field, so the two cannot be mixed up. With `Some(&state)`, the macro also gives the receiver one unsealed `AttachState` operation for the root of the template; the dispatcher seals it. In an action, `ctx.receiver()` collects the operations that the action writes (D52). | R9 (`html! { view(ctx, state), … }.into()`, `ViewResult`, `view::render`) in feature 08 and in section 2.3 |
| D52 | **An action returns `Result<()>`; the receiver holds everything that it produces.** The signature is `async fn name(ctx: &Context, event: Interaction<T>) -> Result<(), ErrorTrace<ActionError>>`. The caller of the action (the dispatcher) makes a receiver and gives it to the action through the context (`ctx.receiver()`). `html!` writes the UI operations to it. `receiver.state(root_node, &state)` adds a state with no view change. `receiver.data(target_node, data)` adds data for the app's code. The receiver keeps the items in the order that the action wrote them. On `Ok(())`, the caller drains the receiver, seals each state, builds the frame and sends it. On `Err`, the caller drops what the receiver holds and sends only the error, so a failed action leaves no half update on the client. There is no `Response` type. The action still does not pick an encoding (D16): the receiver collects logical items and the delivery handler encodes them. The same action code works in live mode and in stateless mode; only the receiver differs. | The `Response` type (`UIUpdate`, `DataUpdate`) of the source document and of features 05 to 08; `Result<Response, …>` in D49 becomes `Result<(), …>`; `Response::UIUpdate(ops.into_operations())` in D51 |
| D53 | **Each current web operation has one specific type; no type holds a flag.** The `DomOp` mapping is: five operations use the four shared `UiOperation` types, `SetText`, `AppendChild`, `InsertBefore` and `Remove` (`RemoveChild` and `RemoveNode` both map to `Remove`, because a node has one parent); the other fourteen operations use a web-only type each. The web types are `WebElement`, `WebText`, `WebSetAttribute`, `WebRemoveAttribute`, `WebProperty`, `WebAddListener`, `WebRemoveListener`, `WebReplaceNode`, `WebStyle`, `WebAddClass`, `WebRemoveClass`, `HtmlMorph`, `WebRegisterNode` and `WebUnregisterNode`. `ScriptNode` is new and web only. The known HTML tag and attribute names keep their numbers; a custom name travels as text. The result is fifteen web types and four shared types for the 19 operations. | R5; the flag fields `WebAttr.remove`, `WebClass.remove`, `WebListener.remove` and `WebRegistry.unregister` of features 01 and 02; the 11-type table of feature 02 section 6.4 |
| D54 | **The server tells the client which actions it supports; there is no hash table and no client list.** `table ServerAction { hash: ulong; name: string; }` is one `server:` action: the action name, and a 64-bit fingerprint of its declaration (origin, name and scope; the first 8 bytes of SHA-256, read as a big-endian `u64`). `ServerCaps.actions: [ServerAction]` lists the `server:` actions that the server has for the surface, sorted by name. `ClientHello` sends no action list. The hello accepts a client on the schema and vocabulary versions only. The client hides or marks a control whose action the server's list lacks (adapt down). An action that the owner does not have fails at that owner with `UnknownAction`. A missing local (`host:`) page script fails on the client at the tap. A plain action with no local entry falls forward to `server:<name>` when the server's list holds the name (D50 (8)); with no such entry it fails with `UnavailableOrigin`. The registry that owns the action is the source of truth; the server's list is a declaration, not an authority. | R6; `ClientHello.action_registry_hash: [ubyte]` (32 bytes) of research 02 section 3.3 and of features 01, 07, 10 and 13; `Known registries`, `DispatcherBuilder::known_registry` and `ServerCaps.known_actions` of feature 07; `ActionRegistry::hash_for` of feature 05 and `JsActionRegistry::hash` of feature 10; the `registry_hash_web.txt` fixture; invariant I9 and stories S4 and S5 of feature 07; use case U6. The research 11 section 3.2 rule "the server never binds an event to a name that the client's registry does not have" is not adopted |
| D55 | **`WasmEnvelope` goes away for UI operations only.** A UI frame travels as the bare `Frame` bytes: the `EWF1` identifier and `schema_version` identify it, and the generated reader applies it. The general WASM ABI keeps the 14-byte header `[protocol:1][version:1][memory_id:8][length:4]` for function calls, timers, callbacks and group returns, because JavaScript needs `memory_id` to release the arena slot. The UI path uses a dedicated import that takes the frame bytes and the slot id. The research 05 section 3 sentence "The 14-byte `WasmEnvelope` goes away" is read as "it goes away for the UI wire", not for the general ABI. | Research 05 section 3; the removal item of feature 12 section 6.5 is narrowed to the UI use; features 11 and 12 already state the bare frame and the envelope that stays |
| D56 | **Behaviours use the same grouping as operations: one shared set, then a web set and a mobile set.** `enum BehaviourId : ushort { UNKNOWN = 0, DIALOG = 1, DISMISS = 2, SCROLL_LOCK = 3, TRANSITION = 4 }` is the shared set: every platform applies these. `WebBehaviourId` and `MobileBehaviourId` are the platform sets; each starts with `UNKNOWN = 0` and grows by appending values. The operations are `UiBehaviour { node_id: uint; behaviour: BehaviourId; args: [BehaviourArg] }`, `WebBehaviour { node_id: uint; behaviour: WebBehaviourId; custom: string; args: [BehaviourArg] }` and `MobileBehaviour { node_id: uint; behaviour: MobileBehaviourId; custom: string; args: [BehaviourArg] }`, with `table BehaviourArg { name: string; value: PropValue; }`. They are members of `UiOperation`, `WebOperation` and `MobileOperation`, so one `Operation` unit can hold the shared behaviour and a platform form for the same step (D44). A shared behaviour has one form: each runtime applies it with its own implementation. The `ScriptNode` of feature 16 is not sent for a standard behaviour; it stays for a web-only script that is not a behaviour. `custom` is set only when the enum value is `UNKNOWN`; it names an app-defined behaviour, and the platform registry maps the name to its implementation, as the action registry maps an action name. The shared set has no `custom`: a shared behaviour must be one that every platform knows. A reader reports `UnknownBehaviour { node_id, name }` when its registry lacks a name, and renders the node without the behaviour. A native mount does not receive `WebBehaviour`; a web mount does not receive `MobileBehaviour`; a vocabulary version 1 client does not receive a behaviour. Vocabulary version 2 adds the three enums and the maxima `max_behaviour`, `max_web_behaviour` and `max_mobile_behaviour`. | The mobile-only `NativeBehaviour` and its 11-value `BehaviourId` of feature 16; the `ScriptNode` plus `NativeBehaviour` pair that feature 16 lowers for one behaviour (it becomes one shared form); `NativeArg` for behaviour arguments (it becomes `BehaviourArg`); the behaviour ids 1 to 11 of the feature 16 matrix |
| D57 | **Item 16 is closed: the pinned `flatc` is 25.9.23, and the two unknowns are measured.** `flatc` 25.9.23 is the newest release that the `flatbuffers` npm runtime also has; the Rust crate has the same release. The exact flags of feature 01 section 6.3 work on it: `--rust --gen-object-api --rust-module-root-file --filename-suffix ""`, `--ts --gen-object-api`, `--swift` and `--kotlin`. `mise install github:google/flatbuffers@25.9.23` downloads the release asset and gives `flatc 25.9.23`. The generated Rust writer ignores `force_align` on a vector (it calls `create_vector`), and so does the Swift writer; the TypeScript and Kotlin writers emit `startVector(8, n, 8)`. The `Aligned8` helper and the reader offset check are therefore required, as feature 01 section 6.6 says. The 25.12.19 release has no npm runtime, so it is not the pin. | The open `flatc` flags question of feature 01 section 6.3 and the `force_align` uncertainty of section 6.6; the "latest stable" wording of step 1 of section 6.3 (25.12.19 is newer, but the npm runtime forces 25.9.23) |
| D58 | **Item 17 is closed: a new feature owns the toolchain.** Feature 17 (`toolchain-and-ci`) pins every external tool that the specification needs in the root `mise.toml`: `flatc` 25.9.23, the Temurin JDK 25, Gradle 9.9.1, Kotlin 2.4.21 and the Android cmdline-tools. `mise run toolchain:android` installs the platform-tools, the platform, the build-tools and the NDK. `scripts/toolchain/check.sh` proves the host: it reads the pins from `mise.toml`, compares each binary with its pin, and exits with a non-zero status and a named fault. `scripts/toolchain/proof.sh` builds a minimal UniFFI export and generates the Swift and Kotlin bindings, so the native details are measured at the pinned versions, not taken from documents alone. Xcode is host-managed: the check requires a minimum on macOS, and it skips Xcode and the Android packages on Linux and Windows. Feature 01 no longer pins `flatc`; it consumes the pin. | The item 17 mitigation ("each native feature checks its tool"); feature 01 section 6.3 step 1 (the `flatc` pin moves here); feature 15 section 6.6 (the JDK and Android SDK setup moves here); the feature number of the "WebView control" feature in D46 (it becomes 18) |
| D59 | **The shared operation set is twelve types, and D53 reads on top of it.** `UiOperation` holds `CreateNode`, `SetText`, `SetProp`, `AppendChild`, `InsertBefore`, `Remove`, `ReplaceSubtree`, `BindAction`, `UnbindAction`, `AttachState`, `LiveMount` and `UiBehaviour`. Every runtime applies all twelve. `WebOperation` holds the fourteen web types of D53 plus `ScriptNode` and `WebBehaviour`; `MobileOperation` holds `MountWebView`, `NativeCommand` and `MobileBehaviour`. D53's "four shared types" is the result of the `DomOp` mapping only: five `DomOp` variants use `SetText`, `AppendChild`, `InsertBefore` and `Remove` (both remove variants), and the other fourteen get one web type each. The two groups are the clear split: the common set first, then what only one platform can express. This decision supersedes any earlier feature text or decision that gives another size to the shared set. | R4; the 11-type `Cross` row of feature 02 section 6.3; the reading of D53 as a statement about the whole shared set; the flat 24-member `Op` union of feature 01 |
| D60 | The root and each element marked `primal::state` receive the same signed bytes. An action reads its bound node’s attachment on every platform. | The marker selects a destination during render. |
| D61 | An author describes a page or section with `html!`. One successful action sends one reply frame for all its output. | Helpers compose into that render. The runtime generates element operations. Stream frames apply in order across all targets. |

**Status of the review.** Items 1 and 2 of 17 (A1, A2) are closed by D41, D42, D44 and D45. D43 is a general rule. Item 3 (A3) is closed: the owner confirmed 24 hours as the default state lifetime, as configuration. Item 4 (A4) is closed by D46. D47 sets the root message. Item 5 (A5) is closed by D48. Item 6 (A6) is closed by D49 and D52: the action returns `Result<()>`, and a failure becomes an `ActionError` in a `Control` message. Item 7 (A7) is closed: the owner confirmed one action marker, `#[action]`, with no `#[remote_action]`; the origin prefix tells the action manager of each platform where to send the call. Item 8 (A8) is closed by D50. Item 9 (R1 and R2) is closed: the owner confirmed `AttachState`, a shared UI operation with the signed state as bytes, as the one way that the state travels. Item 10 (R9) is closed by D51. Item 11 (R3) is closed: the owner confirmed the crate names `foundation_ui_runtime` and `foundation_ui_native`. Item 12 (R5) is closed by D53: the owner confirmed the four shared operations and the fifteen web types, with no flag. Item 13 (R6) is closed by D54: the server sends a `ServerAction` list; there is no hash table and no client list. Item 14 is closed by D55: `WasmEnvelope` goes away for UI operations only and stays for the general WASM ABI. Item 15 is closed by D56: behaviours use the shared, web and mobile grouping, with an app-defined `custom` string in the web and mobile sets. Item 16 is closed by D57: the pinned `flatc` is 25.9.23, its flags are measured, and the generated Rust and Swift writers ignore `force_align` on a vector. Item 17 is closed by D58: the new feature 17 owns the toolchain pins, the Android SDK task, the host check and the UniFFI proof; Xcode stays host-managed. All 17 items are closed. The last open refinement, R4, is closed by D59: the shared set is twelve types, and D53 describes only the `DomOp` mapping onto four of them.

## 3. Spec-level stories

- **S1**: "A user taps a button, and the server changes one label."
- **S2**: "A server pushes a stream of updates to a live region of a page."
- **S3**: "A web page calls a function from a scoped `<script>` when the user clicks."
- **S4**: "A mobile app renders the same server frames with native controls."
- **S5**: "A mobile app runs a compiled action on the device with no network."
- **S6**: "An old app version meets a new server."
- **S7**: "A user sends state that the server did not sign."
- **S8**: "A native client receives an op that only the web can apply."
- **S9**: "A live region loses its connection and resumes."

| # | Use case | Actor | Trigger | Result | Features |
|---|---|---|---|---|---|
| U1 | Stateless server action | User on any surface | Tap or click | One `Frame` of kind `FrameRequest` with the action; one `Frame` of kind `FrameMessage` with ops and a new signed state | 03, 04, 05, 06, 07, 09, 10 |
| U2 | Live stream | Server | A signal changes | Frames in `sequence_id` order to every connected client | 11 |
| U3 | Web script action | User on the web | Click on a `host:` binding that names a page function | The page function runs; nothing crosses the network | 10 |
| U4 | Native render | Mobile app | A frame arrives | The node store changes; the platform recomposes the changed views | 13, 14, 15 |
| U5 | Local action | User on any surface | A `host:` binding fires | The local registry runs the action and applies its frame | 10, 13 |
| U6 | Version skew | Old client | A hello in a `FrameRequest` | The server sends `ServerCaps.actions`, and the client adapts down; a schema or vocabulary mismatch gives `UpdateRequired` | 07 |
| U7 | Forged state | Attacker | An action request frame with a bad tag | A `Control { error }` message; the action does not run | 04, 07 |
| U8 | Wrong-platform op | Any renderer | An operation of another platform | `UnsupportedPlatformOp` report; the frame continues | 02, 09, 14, 15 |
| U9 | Resume | Client | A gap in `sequence_id` | The client reconnects with `resume_from`; the server replays | 11 |

## 4. Context map

Each entity has one owner. Other features read it or call a verb.

| Entity | Owner (the one writer) | Feature |
|---|---|---|
| The schema and generated code | `foundation_ui_wire` | 01 |
| `NodeKind`, `PropId`, `EventId`, `BehaviourId`, the web and mobile name tables | `foundation_ui_wire::vocab` | 02 |
| Frame bytes, the gate, `sequence_id` | `foundation_ui_wire::writer` | 03 |
| `SignedState` bytes, keys, the verification order | `foundation_ui_runtime::state` | 04 |
| `Ctx`, `Context`, `Interaction`, `Receiver`, `ActionRegistry`, `ActionManager` | `foundation_ui_runtime::action` | 05 |
| The `#[action]` macro output | `foundation_macros::action` | 06 |
| The stateless dispatch, the handshake, the delivery handler | `foundation_ui_runtime::dispatch` | 07 |
| The `html!` output in the core vocabulary | `foundation_macros::html_macro` | 08 |
| The web node table and the DOM | `foundation-ui-frames.js` | 09 |
| The web action manager and the JS registry | `foundation-ui-actions.js` | 10 |
| Live channels, the replay backlog | `foundation_wasm_ui::server` and the mount elements | 11 |
| Removal of the old wire | — | 12 |
| The device Rust core and `NativeCommand` | `foundation_ui_native` | 13 |
| The iOS node store and views | `EweUI` Swift package | 14 |
| The Android node store and views | `ewe-ui` Kotlin library | 15 |
| The behaviour matrix | `foundation_ui_components::behaviour` | 16 |
| The external tool pins, the toolchain check and the CI steps | `mise.toml`, `mise.lock`, `scripts/toolchain` | 17 |

## 5. High-level architecture

### 5.1 Three layers

```mermaid
flowchart TB
    subgraph STD["1. Standard (one)"]
        W["foundation_ui_wire<br/>schema, generated code, vocab, writer"]
    end
    subgraph RUN["2. Shared runtime (one)"]
        R["foundation_ui_runtime<br/>state signer, action registry and manager,<br/>dispatcher, capability traits"]
        M["foundation_macros<br/>#[action], html!"]
    end
    subgraph PLAT["3. Platform sets (three)"]
        WEB["Web<br/>foundation-ui-frames.js, foundation-ui-actions.js,<br/>mount elements, scoped JS"]
        NAT["Native<br/>EweUI (Swift), ewe-ui (Kotlin),<br/>foundation_ui_native (Rust core)"]
        LOC["Local logic<br/>foundation_wasm_ui App, foundation_signals"]
    end
    W --> R
    R --> M
    R --> WEB
    R --> NAT
    R --> LOC
```

_The diagram shows one standard and one shared runtime over three platform sets. A platform
implements capabilities; it does not copy the standard._

| Layer | Rule |
|---|---|
| Standard | One definition. A platform never adds a private field to it. |
| Shared runtime | Written once, in Rust. The same code runs on the server, in WASM and on device. |
| Platform set | Each platform implements its set behind the capability traits. No shared code calls a platform API. |

### 5.2 Crates and packages

| Path | New | Role |
|---|---|---|
| `backends/foundation_ui_wire` | yes | Schema, generated Rust, `vocab`, `writer`, `reader` helpers, limits |
| `backends/foundation_ui_wire/generated/{ts,swift,kotlin}` | yes | Generated readers and builders, checked in |
| `backends/foundation_ui_runtime` | yes | State signer, action model, dispatcher, capability traits |
| `backends/foundation_ui_native` | yes | UniFFI surface for the device Rust core |
| `backends/foundation_macros` | no | Gains `#[action]`; `html!` gains the core vocabulary |
| `backends/foundation_wasm_ui` | no | Server and WASM paths emit `Frame`; new JS runtime files |
| `backends/foundation_ui_traits` | no | Stays `no_std`. Loses the old encoders in feature 12 |
| `backends/foundation_ui_components` | no | Gains the behaviour declarations |
| `native/ios/EweUI` | yes | Swift package |
| `native/android/ewe-ui` | yes | Kotlin library |

### 5.3 The action round trip (U1)

```mermaid
sequenceDiagram
    participant U as User
    participant C as Client runtime (web or native)
    participant D as Dispatcher (any replica)
    participant A as Action
    U->>C: tap on node 42 (bound to server:toggle_todo)
    C->>C: read the attachment on the bound control
    C->>D: Frame(kind FrameRequest, seq 5, action, node 42, input, state)
    D->>D: verify attached bytes with the request signer and trusted binding
    D->>A: call(ctx, Interaction<Todo>)
    A-->>D: Ok(()); the receiver holds the ops and the AttachState
    D->>D: drain the receiver; seal each AttachState; gate; build the message list
    D-->>C: Frame(kind FrameMessage, seq 20, ack 5, messages)
    C->>C: apply ops; store the new state bytes on the root
```

_The diagram shows one stateless action. Each stateful element holds its own attachment in the current user’s view._

### 5.4 The schema at a glance

The full schema text is in feature 01. This is the shape.

```text
Frame        { schema_version, stream_id, sequence_id, kind: FrameKind }   (one root; D47)
FrameKind    = FrameRequest { action: ActionRequest, hello: ClientHello }
             | FrameMessage { ack, messages: [Message] }
Message      { operation: Operation, data: Data, control: Control }
Operation    { ui: UiOperation, web: WebOperation, mobile: MobileOperation,
               columnar: ColumnarBatch }
Data         { target_node, arrow: ArrowIpcBlob, table: DataTable, msgpack: MessagePackBlob }
Control      { caps: ServerCaps, state_expired: StateExpired,
               update_required: UpdateRequired, error: ActionError }
UiOperation  = CreateNode | SetText | SetProp | AppendChild | InsertBefore | Remove
             | ReplaceSubtree | BindAction | UnbindAction | AttachState | LiveMount
             | UiBehaviour                                    (12; D59)
WebOperation = WebElement | WebText | WebSetAttribute | WebRemoveAttribute | WebProperty
             | WebAddListener | WebRemoveListener | WebReplaceNode | WebStyle
             | WebAddClass | WebRemoveClass | HtmlMorph | WebRegisterNode
             | WebUnregisterNode | ScriptNode | WebBehaviour  (16; D53, D56)
MobileOperation = MountWebView | NativeCommand | MobileBehaviour  (3; D46, D56)
ActionRequest{ action, node_id, input, state }        (the frame holds the rest)
ClientHello  { vocabulary_version, platform, mount, resume_from }
ServerCaps   { status, schema_version, vocabulary_version, stream_id, resume_from,
               actions: [ServerAction { hash, name }] }
Legacy EWS1 fixture format: SignedState { format_version, flags, key_id, issued_at, expires_at, component_type,
               root_node, session_binding, body, tag }
```

### 5.5 The one-form rule (D36, D59)

1. A member of `UiOperation` applies on every platform.
2. A member of `WebOperation` applies on the web only. A member of `MobileOperation`
   applies on mobile only.
3. The writer removes the fields that the mount surface of a connection must not receive:
   `web` for a `Native` mount, `mobile` for a web mount (the gate, feature 03).
4. A reader that still meets a field for another platform reports `UnsupportedPlatformOp`
   with the index and continues. It never applies that field.
5. Do not add a shared form beside a platform form of the same change.

### 5.6 Limits (CLAUDE.md rule 8)

Every limit is a field on a config type with a builder method. No limit is a `const` in a code
path.

| Limit | Config field | Default | Source of the default |
|---|---|---|---|
| Largest frame | `WireLimits::max_frame_bytes` | 4 MiB | gRPC-Go default `MaxRecvMsgSize` (4 MiB) |
| Largest action request frame | `WireLimits::max_action_request_bytes` | 1 MiB | nginx default `client_max_body_size` (1m) |
| FlatBuffers verifier depth | `WireLimits::max_depth` | 64 | `flatbuffers` verifier default `max_depth` |
| FlatBuffers verifier tables | `WireLimits::max_tables` | 1 000 000 | `flatbuffers` verifier default `max_tables` |
| Rows in one `DataTable` frame | `WriterConfig::max_table_rows` | 8192 | DataFusion default `batch_size` |
| State body size | `StateConfig::max_body_bytes` | 4 KiB | Owner answer Q15 |
| State lifetime | `StateConfig::ttl` | 24 hours | Owner question Q18, recommendation |
| Verification failures before a block | `FailureLimits::max_failures` | 5 | fail2ban default `maxretry` |
| Failure window | `FailureLimits::window` | 600 s | fail2ban default `findtime` |
| Block time | `FailureLimits::block_for` | 600 s | fail2ban default `bantime` |
| Replay backlog | `BacklogConfig::max_frames` | No limit | The current behaviour of `Broadcaster`: a page that is built only from the stream needs the whole history to join late. No established server default exists. Issue #548 records the snapshot frame that a limit needs |
| Gap wait before a resume | `LiveConfig::gap_timeout` | 1000 ms | No established default exists. One second is the first reconnect delay of the current JS runtime (`reconnectDelay`) |

## 6. Rules for every feature

1. Follow `CLAUDE.md` rules 1 to 17 and `.agents/AGENTS.md`.
2. Use the generated types (rule 5). Do not write a struct that copies a schema table. If a
   generated type is wrong, change the schema and generate again.
3. Tests live in `tests/` (rule 7). No `#[cfg(test)] mod tests`.
4. Read clocks and randomness from `Ctx` (rule 11). Use `foundation_compact::Instant` and
   `foundation_compact::SystemTime` (AGENTS reminder 14).
5. A public function that waits is `async` (rule 6).
6. A new dependency that two crates use goes in the root `[workspace.dependencies]` (rule 17).
7. Every new crate is tested on Linux, macOS and Windows (rule 15). Add its section to
   `ci/packages.toml` only if it differs from `[defaults]`.
8. A new public API bumps the crate version and every consumer (AGENTS reminder 12).
9. Each bug you find becomes a GitHub issue with a severity label (rule 9).
10. Update [`progress.md`](./progress.md) and [`learnings.md`](./learnings.md) before you stop
    (rule 10).
11. No Claude attribution on a commit or a pull request (rule 13).
12. Do not remove a working web path before feature 12. The old and the new wire run side by
    side until then (D27, D40).
13. Do not invent an API that this specification does not have. If a gap blocks you, stop and
    report it.

14. Write or update the README for each feature or package. Show concrete usage and provide runnable checks.
    Include fixture and generation steps when they apply.

### Actions that submit other actions

A host action can submit a child action through the framework action manager.
The manager checks the declared owner and caller scope for every submission.
The caller receives a Rust `Result`. A known transport error identifies the cause and includes available request and endpoint details.
A successful socket write reports transport acceptance. The application confirms the change when the server reports its outcome.
Application data cannot select arbitrary handlers. A host registers the action that receives its view data.
See [Feature 32](features/32-portable-view-targets/feature.md#action-composition-and-delivery-outcomes) for the proposed interface and acceptance checks.

## Native design standards

Use the shared [Android Material Design guide](../../../.agents/skills/android-material-design/SKILL.md) for Compose controls.
Use the shared [iPhone design guide](../../../.agents/skills/ios-human-interface-design/SKILL.md) for SwiftUI controls.
[Feature 23](./features/23-native-design-and-themes/feature.md) applies these guides to the renderers and application themes.

## 7. Feature index

Implement in dependency order. Features in one phase with no dependency between them can run
in parallel.

| # | Feature | Description | Depends on | Model | Phase | Status |
|---|---|---|---|---|---|---|
| 01 | [wire-schema-and-codegen](./features/01-wire-schema-and-codegen/feature.md) | The `foundation_ui_wire` crate, the schema, generated code for four languages from the pinned `flatc`, the reader and limits | 17 | Sonnet | Standard | ✅ Complete |
| 02 | [vocabulary-and-platform-forms](./features/02-vocabulary-and-platform-forms/feature.md) | Core kinds and props, the web and mobile name tables, the behaviour name tables, the vocabulary version | 01 | Sonnet | Standard | ✅ Complete |
| 03 | [frame-writer](./features/03-frame-writer/feature.md) | The frame writer, the gate, the sequencer | 01, 02 | Sonnet | Standard | ✅ Complete |
| 04 | [signed-state](./features/04-signed-state/feature.md) | A host-installed state signer, readable or private state, and compact encryption on native and Wasm hosts | 01 | Sonnet | Runtime | ✅ Complete |
| 05 | [action-runtime](./features/05-action-runtime/feature.md) | `Ctx`, `Context`, `Interaction`, `ActionReceiver`, the registry, the action manager | 01, 04 | Sonnet | Runtime | ✅ Complete |
| 06 | [action-macro](./features/06-action-macro/feature.md) | The `#[action]` attribute macro | 05 | Sonnet | Runtime | ✅ Complete |
| 07 | [dispatcher-and-handshake](./features/07-dispatcher-and-handshake/feature.md) | The stateless dispatcher, the delivery handler, `ClientHello` and `ServerCaps` | 03, 04, 05 | Sonnet | Runtime | ✅ Complete |
| 08 | [html-macro-core-vocabulary](./features/08-html-macro-core-vocabulary/feature.md) | `html!` core elements, `on:` action bindings, the view form with state, `Html` to ops | 01, 02, 05, 06, 07 | Sonnet | Runtime | ✅ Complete |
| 09 | [web-frame-applicator](./features/09-web-frame-applicator/feature.md) | The generated TS reader bundle and one apply loop for every message type on the web | 01, 02, 03 | Sonnet | Web | ✅ Complete |
| 10 | [web-action-manager](./features/10-web-action-manager/feature.md) | The web action manager, the JS registry, the state harvest, the request path | 05, 07, 09 | Sonnet | Web | ✅ Complete |
| 11 | [live-mounts-and-server-streams](./features/11-live-mounts-and-server-streams/feature.md) | The live mount contract on the web, the server stream on `Frame`, resume, local WASM frames | 03, 09 | Sonnet | Web | ✅ Complete |
| 12 | [legacy-wire-retirement](./features/12-legacy-wire-retirement/feature.md) | The parity gate, then removal of the old envelope, encoders and parser | 08, 09, 10, 11, 20 | Sonnet | Web | ✅ Complete |
| 13 | [native-core-and-commands](./features/13-native-core-and-commands/feature.md) | The UniFFI Rust core, the local registry on device, `NativeCommand` | 05, 07, 17 | Sonnet | Native | ✅ Complete |
| 14 | [native-ios-renderer](./features/14-native-ios-renderer/feature.md) | The Swift package: reader, node store, views, event bridge, live mounts | 02, 03, 13, 17 | Sonnet | Native | Complete. Reviewer signoff recorded. |
| 15 | [native-android-renderer](./features/15-native-android-renderer/feature.md) | The Kotlin library: reader, node store, composables, event bridge, live mounts | 02, 03, 13, 17 | Sonnet | Native | ✅ Complete |
| 16 | [behaviour-matrix](./features/16-behaviour-matrix/feature.md) | Behaviour declarations, the platform forms, the build check | 02, 03, 08, 09, 14, 15 | Sonnet | Native | Complete. Reviewer signoff recorded. |
| 17 | [toolchain-and-ci](./features/17-toolchain-and-ci/feature.md) | The pinned tools in the root `mise.toml`, the Android SDK task, the host check, the UniFFI proof, the CI steps | none | Sonnet | Standard | Complete. The pinned Linux, macOS, and Windows checks pass. |
| 19 | [native-package-releases](./features/19-native-package-releases/feature.md) | Native libraries in mobile/, monorepo releases, registry publication and starter apps | 13, 14, 15, 16, 17, 21, 22 | Sonnet | Release | Complete. Local candidate and hosted public checks pass. |
| 20 | [migrate-to-frame-writer](./features/20-migrate-to-frame-writer/feature.md) | Stage the traits, wire and browser migration with a tested detach operation | 03, 09 | Sonnet | Web | ✅ Complete |
| 21 | [mobile-ios-package](./features/21-mobile-ios-package/feature.md) | Installable Swift library, Todo Server and Todo On Device | 13, 14, 16, 17 | Sonnet | Native | ✅ Complete |
| 22 | [mobile-android-package](./features/22-mobile-android-package/feature.md) | Installable Kotlin library, Todo Server and Todo On Device | 13, 15, 16, 17 | Sonnet | Native | ✅ Complete |
| 23 | [native-design-and-themes](./features/23-native-design-and-themes/feature.md) | Platform controls and application themes in both mobile libraries | 02, 14, 15, 21, 22 | Sonnet | Native | ✅ Complete |
| 24 | [mobile-project-templates](./features/24-mobile-project-templates/feature.md) | Generate standalone iOS and Android applications with the platform generator | 19, 21, 22 | Sonnet | Native | Complete |
| 25 | [mobile-websocket-actions](./features/25-mobile-websocket-actions/feature.md) | Share live connections, resume subscriptions by message, and send WebSocket actions | 07, 10, 11, 13, 21, 22 | Sonnet | Cross-platform | Complete |
| 26 | [connectrpc-transport](./features/26-connectrpc-transport/feature.md) | Connect remote procedure calls through a host network adapter on mobile and WebAssembly | 07, 10, 13, 21, 22 | Sonnet | Cross-platform | Complete |
| 27 | [single-todo-package](./features/27-single-todo-package/feature.md) | Build the todo server, browser module, and mobile library from one package | 16, 21, 22 | Sonnet | Cross-platform | Complete |
| 28 | [typed-action-input](./features/28-typed-action-input/feature.md) | Declare structured action input and preserve plain text | 01, 05, 06, 07, 10, 13 | Sonnet | Cross-platform | Complete |
| 29 | [thread-safe-signals](./features/29-thread-safe-signals/feature.md) | Share native signals between threads and preserve local WebAssembly scopes | Existing foundation_signals | Sonnet | Cross-platform | ✅ Complete |
| 30 | [frame-readers-and-http-routes](./features/30-frame-readers-and-http-routes/feature.md) | Read verified frames from streams and register ordinary server handlers | 01, 03, 05, 07 | Sonnet | Cross-platform | ✅ Complete |
| 31 | [explicit-control-tags](./features/31-explicit-control-tags/feature.md) | Replace presentation roles with shared control tags | 02, 08, 23 | Sonnet | Cross-platform | ✅ Complete |
| 32 | [portable-view-targets](./features/32-portable-view-targets/feature.md) | Resolve named elements and views across platforms | 08, 11, 31 | Sonnet | Cross-platform | Complete. The three hosts pass the Todo peer and countdown checks. |
| 33 | [view-recovery-after-replay-expires](./features/33-view-recovery-after-replay-expires/feature.md) | Reload the affected view from a consistent snapshot after replay expires | 11, 25, 32 | Sonnet | Cross-platform | ✅ Complete |
| 34 | [host-gpu-capability](./features/34-host-gpu-capability/feature.md) | Run local Rust graphics and compute on web, iOS, and Android | 10, 21, 22 | Sonnet | Cross-platform | Complete |
| 35 | [host-owned-gpu-handoff](./features/35-host-owned-gpu-handoff/feature.md) | Request a host device and receive its lease through a local Rust action | 05, 28, 34 | Sonnet | Cross-platform | Complete |
| 36 | [mathalley-game-view](./features/36-mathalley-game-view/feature.md) | Play Mathalley in a second todo view and verify graphics and view isolation | All prior features | Sonnet | Cross-platform | Complete. The physical Samsung landscape input and return pass. The owner hears game sound on both phones. |
| 37 | [Todo server, build, and state](./features/37-todo-server-build-and-state/feature.md) | Consolidated Todo redesign and removal checks | 26, 27, 32, 33 and Specification 90 | Sonnet | Cross-platform | Complete. All twelve acceptance checks pass. Native checks use a simulator and emulator. |

Features 11 and 20 passed the live stream and producer checks before feature 12 removed the old wire.

Features 04 and 05 are complete. The signer owns the state format. The action registry decodes verified state for each registered handler.
Earlier envelope, limiter and component-number instructions in dependent plans describe the prototype.
Reconcile those instructions with the approved contracts before implementation.

Number 18 is reserved for the later WebView control (D46).

The clock check for Feature 07 passes. Feature 18 is reserved. See the [completion audit](completion-audit.md) for current evidence.

Feature 17 has no dependency and runs first: it pins the tools that features 01 and 13 to 15
use. A feature that needs a tool runs `mise run toolchain:check` before its own commands.
See Feature 17 invariant I8.

```mermaid
flowchart LR
    F01[01 schema] --> F02[02 vocab] --> F03[03 writer]
    F01 --> F04[04 state] --> F05[05 action runtime] --> F06[06 macro]
    F03 --> F07[07 dispatcher]
    F04 --> F07
    F05 --> F07
    F02 --> F08[08 html!]
    F06 --> F08
    F03 --> F20[20 migrate existing callers]
    F20 --> F08
    F20 --> F09
    F20 --> F11
    F03 --> F09[09 web applicator]
    F07 --> F10[10 web actions]
    F09 --> F10
    F09 --> F11[11 live mounts]
    F08 --> F12[12 retire old wire]
    F10 --> F12
    F11 --> F12
    F07 --> F13[13 native core]
    F13 --> F14[14 iOS]
    F13 --> F15[15 Android]
    F14 --> F16[16 behaviours]
    F15 --> F16
    F08 --> F16
    F16 --> F19[19 native package releases]
    F17[17 toolchain] --> F01
    F17 --> F13
    F17 --> F14
    F17 --> F15
```

_The diagram shows the order of the features. Feature 17 pins the tools that the others use,
so it runs first. The web phase ends at feature 12. The native phase starts at feature 13._

**Phase gate (D4).** Do not start feature 13 until features 01 to 11 are complete and the
todo list example of D48 passes in a real browser.

## 8. Verification for every feature

Run these from the repository root. A feature adds its own commands.

```bash
cargo fmt --all -- --check
cargo check  -p <crate> --profile uat
cargo clippy -p <crate> --profile uat --no-deps -- -D warnings
cargo test   -p <crate> --profile uat
make ci-plan                            # the CI plan must still pass its guards
mise run ci:linux -- <crate>            # after the commit, in the Linux CI image
```

A green `cargo check` is not a pass. The executor runs the tests and reports the output
(AGENTS reminder 10).

Run the README examples and validation commands. Run the fixture and generation commands when they apply.
A feature is complete when its README task and this verification pass. Record the results in the feature report.

## 9. Success criteria (spec-wide)

- Verify all 36 indexed features. Number 18 is reserved.
  Track the remaining checks in the [closure checklist](completion-audit.md).
  The Feature 17 toolchain check exits zero on Linux, macOS, and Windows continuous integration (CI).
  Run `mise run toolchain:check` on each pinned host.
- Each feature or package README has concrete examples and runnable validation. The documented checks pass.
- iOS and Android each ship two independent todo examples. Todo Server uses the remote store.
  Todo On Device renders its first frame and handles every mutation in local Rust with networking disabled.
- The todo list example of D48 runs on the web with a `server:` action, a `host:` action that
  runs on every platform and a `host:` page script with scope `web`, and on iOS and Android
  with a `server:` action and a `host:` action.
- One recorded frame fixture is read with the same result by Rust, TS, Swift and Kotlin.
- A `Native` mount never receives `HtmlMorph` or `ScriptNode`. A test proves it at the gate.
- `<mount-stream>` and `<mount-data>` pass their existing tests on the new wire.
- The old envelope, the hand-written columnar code and `DomOp` are gone (feature 12).
- The owner transfers the full warning-free Rust audit of touched crates and configured features to [Specification 95](../../95-foundation-ui-rust-audit/requirements.md).
  The full audit remains open there. This transfer preserves the results from feature-level checks.

## 10. Module references

- [`research/README.md`](./research/README.md) and the idea files 01 to 13: the reasons.
- `backends/foundation_ui_wire/src/ops.rs`: the frame operations used by renderers.
- `backends/foundation_wasm_ui/runtimes/foundation-wasm-ui.js`: the current web runtime.
- `backends/foundation_wasm_ui/src/server/mod.rs`: the live mode (`Broadcaster`).
- `backends/foundation_context/src/lib.rs`: `Ctx`.
- `backends/foundation_auth/src/shared/session.rs`: the current key ring and signer.
- `.agents/skills/story-driven-specification/skill.md`: the method of each feature file.

---

_Created: 2026-11-13_
_Structure: feature-based (has_features: true)_
