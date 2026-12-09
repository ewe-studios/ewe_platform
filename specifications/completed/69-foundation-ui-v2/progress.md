# Spec 69 progress

## Archive move

The complete specification moves under `specifications/completed/`.
The feature index and evidence remain available here.
The live warning-free Rust audit remains in [Specification 95](../../95-foundation-ui-rust-audit/requirements.md).

## Delivery closeout, 29 November 2026

All 36 indexed features are complete. Number 18 remains reserved.
Feature 37 passes its twelve acceptance checks.
Both protected public native starter jobs pass.
The owner removes detailed iPhone audio measurements and physical VoiceOver checks.
The owner transfers the unfinished warning-free Rust audit to [Specification 95](../../95-foundation-ui-rust-audit/requirements.md).
[Completion audit](completion-audit.md#delivery-review-29-november-2026)

## Samsung rotation, texture, and audio checks

The Samsung SM-A5560 reaches the Gumball result from the first settled landscape tap at (1120,889).
Three full phone replays record a 2340 by 1080 result and return to Todos.
The final task build sees the focused window 6.47 seconds after the rotation request.
It sends the first tap in 162 milliseconds. It closes the game before it restores rotation.
The Todo task test suite passes its Android target test with the `uat` profile.
The emulator records a Gumball result at 2400 by 1080. Its earlier return step times out after restoring rotation.
The emulator is disconnected before the last task rerun. The historical focus issue stays open.
[Fixture issue 1264](https://github.com/ewe-studios/ewe_platform/issues/1264) · [Focus issue 1146](https://github.com/ewe-studios/ewe_platform/issues/1146)

The Samsung passes the Android Vulkan host-owned texture test.
The test checks the processed pixel after Rust returns the lease and checks the blue pixel in the host window.
The signed scratch test package has SHA-256 digest `f5f61dafe3cfb332cb2f16ce41edf35b31380a1c96ae50f5a2020fc2eb28fa79`.
It uses the ARM64 native library from the verified Todo On Device package.
The compiled test case is `HostGraphicsTest#processHostOwnedVulkanTextureThroughLocalAction`.

The Samsung reports built-in speaker routing.
The scratch audio probe records opening and later answer peaks at separate times.
The game releases and recreates the output track during a separate focus interruption.
Muted samples remain zero after Home and return and after a second focus interruption.
[Physical sound observation](features/36-mathalley-game-view/feature.md#physical-phone-sound-observation-on-2026-11-28)

## Feature 12 runnable documentation scenarios

The [case map](features/12-legacy-wire-retirement/example-scenarios.md) lists 42 historical examples.
The approved obsolete entry-point examples are removed.
The native macro tests verify named WebAssembly compilation, data schemas, and delegation.
Two additional app examples use the passing theme and mount tests.
The current browser frame fixtures match the old document and registry results for all 19 operations.
The current frame comparison passes 20 checks. The full JavaScript run passes 184 tests with zero skips.
The complete run builds the Document Object Model (DOM) return fixture from source with the UAT profile.
The application, theme, and HTML suites pass 7, 6, and 31 tests.
The crate-relative asset checks pass both fixtures. The workspace-relative check exposes issue 1290.
Case 32 passes with the selected Docker and Chromium hosts. See the platform test host record.
The generation fixture builds the server and client from the same service descriptor.
The case map records the other runtime checks still awaiting results.

## Android countdown and physical Mathalley checks

A scratch Android application reproduces the cold-launch warning with the previously staged native library.
Its typed result is `UnknownAction` for `host:tick_todo_countdown`.
With the countdown-capable library, the same direct call returns a framed reply.
Both intact application variants build. The emulator displays enabled pause controls in both variants.
The server variant opens the pause at 2.70 seconds and restores it at 5.68 seconds after the first tap.
The accessible label reports 59 seconds remaining. Input resumes at 63.78 seconds.
The scratch server stores data separately from the owner's server.
[Countdown issue 1245](https://github.com/ewe-studios/ewe_platform/issues/1245)

The Samsung SM-A5560 at Android application programming interface (API) level 37 runs both signed Android packages.
The Todo On Device package has Secure Hash Algorithm 256 (SHA-256) digest `174c877264f8312b1eefdf4cefb49fbb25d77b778f6a33f8b543f9ab98c5e879`.
The Todo Server package has SHA-256 digest `e57e164f1aa6a8df154f5937cfde122e7ea1404930513d373724335e81f44f56`.
The server app opens in 1.923 seconds and remains in the foreground.
Android Debug Bridge (ADB) forwards phone port 57841 to the running host server.
A read-only initial frame and the phone's rendered list have a matching server-specific label.
The pause control is enabled. The application displays no countdown or connection warning.
The server application uses the Kotlin host source at `645bfbe27` and the verified countdown-capable native library.

Todo On Device uses the arm64-v8a library from the verified emulator package.
Its activity and Mathalley dialog receive focus. The 1080 by 2340 game frame shows Round 1 and a score of 430.
Android reports a game audio focus grant and the application creates audio output tracks.
The return from Home shows Todos.
The owner hears game sound on this phone and on iPhone 13 Pro.
Record each cue, the output route, mute retention, and an independent interruption separately.
[Physical sound observation](features/36-mathalley-game-view/feature.md#physical-phone-sound-observation-on-2026-11-28)
The focus issue stays open. This physical session covers portrait input.
[Rotation issue 1146](https://github.com/ewe-studios/ewe_platform/issues/1146)

## macOS HTTP slow-client event stream

The fixture uses one byte of client drain for each writer wait. It checks every event byte.
The macOS arm64 local run passes both tests in `sse_writer_tests` with `multi quic` and profile `uat`.
The GitHub-hosted macOS job passes 248 default tests and 251 `multi,quic` tests.
Each recipe has one existing ignored documentation test and zero failures.
Both event-stream tests pass in both recipes. The test binary takes 0.24 and 0.25 seconds.
The hosted job tests fixture commit `bc0b73206` with workflow selection commit `637241979`.
[Hosted job](https://github.com/ewe-studios/ewe_platform/actions/runs/46122965004/job/140911712754) · [Issue 546](https://github.com/ewe-studios/ewe_platform/issues/546)

## Specification 69 closure audit

The [completion audit](completion-audit.md) records the state of 36 features at `71466b255`.
Feature 18 is reserved. The baseline includes the approved Feature 36 plan and the Ranchu startup repair.
The shared Android drawing surface and Feature 37 acceptance stay open.
First, reproduce the owner’s report that Android Mathalley flashes, then disappears.
Record the installed build and check for a crash, navigation, or a blank surface.
Verify sustained visible play and input on the first and second launch. Then stabilize browser packaging and close delivery defects.
Verify public package inputs in parallel. Collect final platform evidence and run the specification-wide gates.

Feature 37 has durable server evidence for restart, retrieval, listing, and deletion retries.
The final release still needs the clean-target package check and subdirectory requests.
Repeat the affected three-host paths on the final package. Record each command, build profile, platform, and source revision.

### Todo browser package closure

The owner approves steps 1 through 4 in the [Feature 37 brief](features/37-todo-server-build-and-state/feature.md#proposed-packaging-closure-sequence).
Todo server builds publish resources beside the executable. Mobile-only builds stage resources for their own package.
The independent Chromium fixture serves one script and compiles the browser module in both build orders.
It checks a separate Apple payload and preserves published bytes after a rejected build.
A scratch Todo server returns the same script and WebAssembly module after a mobile-only build in the same profile.
The response checks cover status, media type, and exact bytes. The mobile output contains the Todo icon and version.
A browser build with a missing resource fails. The running scratch server still serves both files.
The Todo builds use `cargo build --locked -p ui_todo --profile uat --bin ui_todo` and the mobile feature without defaults.
A scratch Todo server reproduces issue #784 independently of Chromium.
Six clients repeat script requests. Across eight runs, 3,982 responses succeed and 16 requests wait five seconds for headers.
The reactor keeps the cache write lock through registration so it retains the first read event.
The socket regression fails before the repair. The reactor suite, check, and Clippy pass on macOS.
All six connection correctness tests also pass on macOS.
The reactor suite passes in the Linux continuous integration image on the AMD64 architecture.
The cross-target check also builds the Linux input and output completion registration path.
After the repair, 48 connections each complete 100 script requests. All return status 200 and the full 768,028-byte script.
The rebuilt native server uses the same published browser resource tree. It uses a separate local store.
The largest response-header wait is 1346 milliseconds.
The subdirectory audit reproduces issue #839. The page loads at `/todo/` but sends its script, style, and icon requests to the root.
The application path changes and final package checks run in the mounted package worktree.
The shared Cargo run commands and the two-script output amendment remain separate proposals.

### Mounted Todo package

The owner approves the public `pkg/` directory for the browser. The files stay in `public/ui_todo/` on disk.
The generated page and application configuration use the same asset directory.
A clean development build serves the moved executable and its public tree outside the source checkout.
Chromium passes the default prefix fixture at `/todo/`. Each page requests one script.
The fixture checks the page, stylesheet, icon, application module, and game module media types.
Fetch, Connect, and the socket complete actions. Add, Complete, Reopen, and Delete reach both browser peers.
A forced socket disconnect closes the first connection. The next connection sends its handshake and countdown refresh.
The old origin-wide pending key imports at the root. Prefix services keep separate databases and leave those entries at the root.
A named resource streams to the browser. The game module loads on demand, draws, and returns to the Todo list.
The relocated executable reopens its scratch store in a second process. The initial page still shows the saved record.
The override uses `/todo/static/v2/` for assets and `/api/` for services. No Todo JavaScript change is necessary.
A missing generated stylesheet and a missing page template both fail before publication. All published file hashes stay equal.
The framework applies the handshake reply before the app refreshes countdown state. [Issue 1147](https://github.com/ewe-studios/ewe_platform/issues/1147)
Import of the old origin-wide pending key is limited to its original root service. [Issue 1149](https://github.com/ewe-studios/ewe_platform/issues/1149)
A clean release build runs from an empty directory with only the executable.
The same Chromium fixture passes against its embedded assets and after a server process restart.
The native device checks continue.


## Android Todo Server startup address

- Read the default address from the Android project settings.
- Save a valid launch override in private app settings. Use it on the next launcher start.
- Keep each address in its own namespace for pending input. [Issue 1071](https://github.com/ewe-studios/ewe_platform/issues/1071)
- Verify a fresh configured start and a launcher restart with no address extra on the Android emulator.

## Browser graphics build

The browser canvas owner supplies the default graphics instance flags.
The WebAssembly target builds the graphics crate. The Android Ranchu flag policy stays in the native host.
Issue [1085](https://github.com/ewe-studios/ewe_platform/issues/1085) records the build failure.

## Shared web button styles

- Restore secondary styles for Play Mathalley, Pause input, Retry pause, and Edit title.
- Keep the controls at their content width. Show keyboard focus and the disabled state.
- Retain the appearance of the Add, filter, completion, and delete controls. [Issue 1067](https://github.com/ewe-studios/ewe_platform/issues/1067)
- Verify both theme preferences with populated rows. Verify the dark browser surface with a test setting.

## Todo local database build

- Select local-only libsql for the Todo server and native storage.
- Keep the existing libsql feature for callers that use remote replicas.
- Check the locked server, iPhone, and Android build graphs. Only the local database code remains.
- Pass 13 database tests, 14 Todo server tests, and seven native Todo tests on macOS.
- Compile the existing replica feature and the SQLite vector store.
- [Issue 1070](https://github.com/ewe-studios/ewe_platform/issues/1070) tracks the extra database dependencies.

## Feature 32 — Todo input pause

- Add a named input pause control and modal to the shared Todo view.
- Keep the list subscription active during an input pause.
- Request the current pause after a host starts or returns to the foreground.
- Pass 14 action and store tests. The countdown test uses an injected clock, timer, and identifier source.
- Pass seven native core tests, including concurrent scopes and restart recovery.
- Verify Chromium input, live delivery, reload, and release. Save four browser captures.
- Verify the iPhone simulator pause, restart, accessible label, and release. Save two iPhone captures.
- Verify the Android emulator pause, Back button, accessible label, restart, live update, and release. Save two Android captures.

## Todo Server launch on iPhone

Issue [825](https://github.com/ewe-studios/ewe_platform/issues/825) covers the installed server address and the launch screen.
Todo Server stores its server address at build time. A launch argument can override it.
The simulator tests sign the app with a local signature. The app declares its supported orientations.
A test with an invalid server address shows the configuration error.
A fresh signed test bundle showed the [Todos launch screen](features/23-native-design-and-themes/design/ios-todo-launch.png), then all three tasks from port 8181.
The installed iPhone 17 build also showed the title and all three tasks without launch arguments.
Issue [831](https://github.com/ewe-studios/ewe_platform/issues/831) tracks the simulator launch service timeout during first installation.

## Resume work on the external drive

Use the project root at `/Volumes/Outside/Dev/ewe_platform`.
Keep each active checkout under its `.worktrees` directory.
Keep build caches, install prefixes, and verification outputs under `/Volumes/Outside/Dev/ewe_platform/target/agent-work/`.
Commit and push each work checkpoint. Verify the remote commit before stopping.

| Agent | Worktree | Branch | Assignment |
| --- | --- | --- | --- |
| Tasks | `.worktrees/combined` | `resume/combined` | Continue the Specification 90 build tasks and bundle generator. |
| Todo | `.worktrees/combined` | `resume/combined` | Continue the native release task migration. |
| Graphics | `.worktrees/mathalley` | `work/69-mathalley` | Implement Specification 69 feature 36. |

Use the feature progress files to select the next check.
The combined branch includes the checkpoints from both retired worktrees.

_Written in ASD-STE100 Simplified Technical English (STE). Code and identifiers stay as they
are._

**Abbreviations in this file.** pull request (PR); user interface (UI); AeroSpace and Defence
Industries Association of Europe (ASD), the owner of the STE standard ASD-STE100.

## Landed

- 2026-10-27: research v1, as PR #157. One file per idea from the rearchitecture document.

- 2026-10-27: rework after owner comment. FlatBuffers became the top format (D7). The research
  split into eleven idea files under `research/`, each with the same five parts.
  `questions.md` holds 25 questions.

- 2026-11-12: the owner's review comments on PR #157 are applied.
  - D8: the HTML morph stays. It becomes `HtmlMorph`, a union member for the web target only.
    `MorphNode` and decision 027 are not retired.
  - `01` now answers "do we not already do this?" in §2. The compile-time id mechanism exists
    on the web. The new part is one schema and native readers.
  - `03` defines `HtmlMorph` in the `Op` union. `02`, `04`, `05` and `11` describe the web gate.
  - The stale bug notes are correct. `TokenSigner::verify` has a constant-time compare and a
    key id since commits `25cab64fe` and `540611b30`. The `docs/bug-backlog.md` file is gone.

- 2026-11-12, second review pass (13 comments):
  - D4 revised: the web comes first, with the `<mount-stream>` and `<mount-data>` paths
    unchanged. Native comes after.
  - D9: MessagePack stays as an opaque body type.
  - D10: one vocabulary. `DomOp` retires. The core names work on every platform, the web adds
    a web-only subset with a string fallback, and mobile reports a name it cannot render.
  - D11: a mobile app may mount a WebView. `ClientHello` gains `mount: Native | Web`.
  - D12: the web state rides as a base64url string.
  - New file `12-scoped-behaviour.md`: scoped JS stays on the web, and each behaviour gets a
    compiled native form.
  - `06` gains the WebView surface and the Rust-to-native command path, and no longer claims
    to rebuild the platform.

- 2026-11-12, third review pass (7 comments):
  - D13: the signed state is a handle, not the truth. The server can ignore the client copy and
    load the authoritative state from the backend. `07` §3.5 is new.
  - D14: single use is a domain rule. The server rejects a second request for the same resource
    (a payment, a delete). No nonce store and no used-id list. `08` §4.2 and §4.4, `08b` §3 and
    §4, and Q19 are changed. Q19 is now answered.
  - D15: the server decides how it handles state. It sends one update or a stream. The signal
    server, the `Broadcaster` and its replay backlog stay, and the research no longer presents
    them as a problem. `09` is rewritten around this, with a plain answer to "how is this any
    different?".
  - `09` title changes to "any replica, no per-user memory". Its current-state table marks the
    signal server, the broadcaster and the transport as keepers.

- 2026-11-12, fourth review pass (6 comments on `10`, all negative):
  - D16: an action returns a logical `Response`. The handler that delivers it decides the
    encoding. Encoding is not the action's business. `10` §1 and §3.3.
  - D17: `Ctx` wraps `foundation_context::Ctx`, so clocks and randomness pass down. `Context`
    wraps `Ctx` and adds action fields. `10` §3.4.
  - D18: actions are not remote procedure call (RPC) procedures. `10` §3.7 is rewritten, Q21 is
    withdrawn, and Q4 no longer ties the transport to ConnectRPC.
  - `10` §3.1 returns to the document's signature. The invented `ctx.authorize`, `ActionCtx`,
    `ActionResult` and `Result<ActionResult<T>>` are removed. The error path is Q28.
  - `10` §3.3 and §3.2 no longer claim a ConnectRPC client stub.
  - `questions.md` gains Q28 (how an action reports an error).

- 2026-11-12, fifth review pass (1 comment):
  - D19: the `#[action]` macro does more than register an action. It reads the signature and
    generates the decode of `Interaction<T>` and the call glue. `10` §3.2 is rewritten. The
    shared steps stay in the library.

- 2026-11-12, sixth review pass (4 comments):
  - D20 (answers Q1): element ids are `primal-id`, as today. An id is not state, so it needs no
    stability rule. A `View` or a `Div` has one fixed id; a custom element uses a string or a
    user-defined id. `01` §3 item 5 and §5 change.
  - D21 (answers Q2): the wire crate is `foundation_ui_wire`. `02` §3.1, §4 and §5 change.
  - D22: one registry model on web and device. The event names the action; the registry finds
    it; the action gets the node, the parent and the data we extract. The action can be local
    or remote.
  - D23: the registry is user-built. The macro generates a struct named after the function, and
    the app registers it. No generated global registry, no fixed list of kinds. `11` §1 and
    §3.2 are rewritten. Q30 asks about `#[remote_action]`.

- 2026-11-12, seventh review pass (30 comments and answers):
  - D24 (Q3): enforce 8-byte alignment. D25 (Q4): the transport is a boundary concern; SSE,
    HTTP, WebSocket and ConnectRPC are all possible. D26 (Q5): stored `foundation_ai` data is
    out of scope. `02` §2 and §5 change.
  - D27 (Q7): retire the hand-written columnar code when the consolidated form delivers the
    same web functionality; one representation for tier 1 and tier 2. D28 (Q8): keep Arrow IPC
    and the other data formats. `03` §3.2, §3.5 and §4 change.
  - Q10, Q12 to Q17 are answered; the recommendations stand. `04`, `06`, `07` and `08` record
    the answers.
  - D29 (Q11): the server, WASM and Rust all send frames; the native side processes them. `05`
    §3 changes.
  - D30 (Q20): use the existing `<mount-stream>` paths and header negotiation; do not
    prescribe a Durable Object. `09` §3.4 and §5 change.
  - D31: an action is identified by its name, not a derived numeric id. `02` §3.3 and §3.5,
    `09` §3.2, `10` §3.2 and §3.6, and `11` §3.2 change. Q22 is removed.
  - D32 (Q23): the framework delivers state updates or DOM/mobile UI updates. D33 (Q24): the
    native update policy is not a current concern. D34 (Q25): build on spec 52 and decide what
    to keep or remove as the work proceeds. Q23 and Q24 are removed; `11` §5 changes.
  - `10` §3.1 states that `Interaction<T>` is typed by its `T`, and `input_value` stays a
    `String` inside that typed struct.

- 2026-11-12, eighth review pass (north star, PR review 5868672793):
  - D35: the north star. One FlatBuffers contract carries structured UI, data and actions
    across web, mobile, WASM and compiled Rust. Do not redesign everything.
  - D36: one cross-platform form set, plus platform-only forms for what the set cannot
    express. A change has one form; there is no core form beside a web or mobile form. Each
    runtime applies the common forms, applies its own platform forms, and skips the rest.
    `02` §3.2 and §3.5, `03` §3.1 and `04` §3.1 change.
  - D37: one action model with a registry in Rust or JS. The web `<script>` functions that
    become callable after mount stay, join the JS registry and never reach mobile. `05` §3,
    `10` §3.8, `11` §3.2 and `12` §3.1 change.
  - D38: platform capability hooks. Shared standard at the top, platform sets at the edges.
  - D39: `mount-stream` and `mount-data` on mobile too, over local, SSE, WebSocket or HTTP.
    `06` §3.7 is new.
  - D40: build on the current shape; keep the agreed parts.
  - New file `13-platform-capabilities.md`: the standard, the shared runtime and the platform
    sets, the message variant rule, the action and behaviour hooks, the live mount contract and
    the reuse map.
  - `README.md` is rewritten around the north star, with the four goals, the layer diagram and
    D35 to D40. Every idea file gains a short north star note.
  - `questions.md` gains Q31: the exact platform scope syntax.

- 2026-11-12, ninth pass (action markers):
  - D37 corrected: an action has two explicit markers. The declaration gives the platform
    scope (`#[action]`, `#[action(web)]`, `#[action(mobile)]`). The reference gives the origin
    (`server:`, `native:`, `js:`). A central action manager reads both and routes the call.
    The two markers are independent and compose.
  - D38 notes the composition: a scope routes a hook to a platform; an origin routes a call to
    a registry or transport.
  - The web `<script>` functions register as `js:` actions and stay web only.
  - `02` §3.3: `ActionRequest.action` carries `server:name`, and the server rejects another
    origin. `05` §3, `10` §3.2, §3.6, §3.8, §4, `11` §3.2, §4, `12` §3.1 and `13` §3.3,
    §3.5, §4 change.
  - Q31 covers the scope syntax and the origin registration. Q30 notes that the `server:`
    origin lowers the need for `#[remote_action]`.

- 2026-11-14: the owner review of the 17 items ends, and all 17 are closed (D41 to D58).
  - Item 16 was measured: `flatc` was downloaded and run; the pin is 25.9.23 (D57).
  - New feature 17, `toolchain-and-ci`, owns every external tool: the pins in the root
    `mise.toml`, the Android SDK task, the host check, the UniFFI proof and the CI steps
    (D58). Feature 01 loses its `flatc` pin to it. The "WebView control" feature becomes 18.
  - The tools are not installed yet. The feature installs and proves them when it starts.

- 2026-11-14: the revision pass folds D41 to D59 into `requirements.md` and all 17 feature
  files.
  - One root frame (D47): `Frame { schema_version; stream_id; sequence_id; kind }`, with the
    `FrameKind` union of `FrameRequest` and `FrameMessage`. One identifier, `EWF1`; one
    content type, `application/primal-frame`. A reader of the wrong kind gives
    `WireError::WrongKind`. Feature 01 writes the schema, the reader and `error_ext.rs`.
  - `Operation`, `Data` and `Control` are tables, and `Message` holds the three (D41, D44,
    D45). The shared set is twelve types, the web set sixteen, the mobile set three (D59).
  - An action returns `Result<(), ErrorTrace<ActionErrorT>>` and writes to `ctx.receiver()`
    (D49, D52). `Response` is removed. `ErrorTrace::new` needs an error type, so
    `ActionErrorT` gains `Display` and `Error` impls in feature 01.
  - The action reference text comes from `action_reference(origin, name)` (D50 (8)): a plain
    action writes `host:name`. The web manager falls forward to `server:<name>` when
    `ServerCaps.actions` holds the name. Feature 05 rejects one name under two origins.
  - Behaviours split by owner (D56): the names and the shared/web sets are feature 02
    (section 6.7), the marker lowering is feature 08, the web registry is feature 09
    (section 6.9), and feature 16 keeps the authoring enum, the component lists, the matrix,
    the build check and the four native bindings. This removes the cycle between features 08
    and 16 and the web features' dependency on feature 16.
  - The example is a cross-platform todo list (D48): `examples/ui_todo` in features 10 and
    11, with server actions, host actions, a live open count and a web page script.
  - Feature 17 gains the `cargo-ndk` 4.1.2 pin (six pins in total).
  - Feature 03 renames to `03-frame-writer`; the "tiers" wording goes with D41.
  - The state travels as a plain `[ubyte]` `EWS1` buffer, not a `nested_flatbuffer`
    (requirements R2; feature 01). A `nested_flatbuffer` makes the frame verifier decode
    attacker bytes before the tag check of feature 04. The reader calls
    `read_signed_state` at the ordered point.
  - The counts in requirements R5 and the feature 02 description are corrected to the D53
    and D59 split: sixteen web forms and the behaviour name tables.

- 2026-11-13: the design specification is written from the owner decisions D1 to D40.
  - `requirements.md`: glossary, the decisions adopted, the spec stories, the context map,
    the three layers, the limits table, the rules for every feature and the Feature Index.
  - `start.md`, and one `start.md` and one `feature.md` for each of 16 features under
    `features/`. Each feature is a story with a bounded context, law worksheets, numbered
    invariants, acceptance scenarios, a technical breakdown with fault tables, a test table,
    the verify commands and a "Done when" list.
  - The eight open questions take their recommendations (A1 to A8 in `requirements.md`
    section 2.2). Nine design refinements over the research are listed as R1 to R9 in
    section 2.3. The owner confirms both lists at approval.
  - Three GitHub issues record what the design work found: #547 (CI does not run the
    JavaScript runtime tests), #548 (the `Broadcaster` backlog has no limit), #549
    (`chacha::encrypt` takes its nonce from the global entropy source).

## Historical feature checkpoint

The following table records an earlier stage. See the [completion audit](completion-audit.md) for current status.

Seven of 19 features are complete. Feature 07 is implemented. Its repository clock check remains open under [issue 594](https://github.com/ewe-studios/ewe_platform/issues/594).

| # | Feature | Model | Status |
|---|---|---|---|
| 01 | wire-schema-and-codegen | Sonnet | complete |
| 02 | vocabulary-and-platform-forms | Sonnet | complete |
| 03 | frame-writer | Sonnet | complete |
| 04 | signed-state | Sonnet | complete |
| 05 | action-runtime | Sonnet | complete |
| 06 | action-macro | Sonnet | complete |
| 07 | dispatcher-and-handshake | Sonnet | implemented |
| 08 | html-macro-core-vocabulary | Sonnet | complete |
| 09 | web-frame-applicator | Sonnet | complete |
| 10 | web-action-manager | Sonnet | complete |
| 11 | live-mounts-and-server-streams | Sonnet | complete |
| 12 | legacy-wire-retirement | Sonnet | in progress |
| 13 | native-core-and-commands | Sonnet | complete |
| 14 | native-ios-renderer | Sonnet | in progress |
| 15 | native-android-renderer | Sonnet | in progress |
| 16 | behaviour-matrix | Sonnet | in progress |
| 17 | toolchain-and-ci | Sonnet | complete |
| 19 | native-package-releases | Sonnet | in progress |
| 20 | migrate-to-frame-writer | Sonnet | complete |

Features 08 and 10 are complete. Feature 09 verifies local scope disposal. Implementation of features 11 through 16 is pending. Feature 12 now follows feature 20 for legacy removal.

**Phase gate for feature 13:** not open. It opens when the browser scenario of feature 10
is recorded here as passed.

## In progress

- The owner approves features 17 and 01. Feature 17 starts first.

- The owner reviews the adopted items one at a time (17 items: A1 to A8, five design
  choices, `WasmEnvelope`, `NativeBehaviour`, two known gaps). All 17 items are closed.
  The decision for each one is in `requirements.md` section 2.4 (D41 to D59).
  - Item 12 (R5) is closed by D53: four shared operations, and one web type for each of the
    other operations, with no flag.
  - Item 13 (R6) is closed by D54: the server sends a `ServerAction { hash, name }` list.
    There is no registry hash table, no released-version state and no client list.
  - Item 14 is closed by D55: `WasmEnvelope` goes away for UI operations only and stays
    for the general WASM ABI.
  - Item 15 is closed by D56: behaviours use the shared, web and mobile grouping, with an
    app-defined `custom` string in the web and mobile sets. `NativeBehaviour` becomes
    `UiBehaviour`, and the vocabulary version 2 adds the three enums and their maxima.
  - Item 16 is closed by D57: `flatc` 25.9.23 was downloaded and run. The flags of feature 01
    section 6.3 work, and the generated Rust and Swift writers ignore `force_align` on a
    vector, so the `Aligned8` helper is required. The pin is 25.9.23 because the npm runtime
    has no 25.12.19.
  - Item 17 is closed by D58: feature 17 (`toolchain-and-ci`) owns the toolchain. It pins
    `flatc`, the JDK, Gradle, Kotlin and the Android cmdline-tools in the root `mise.toml`,
    adds the `toolchain:android` task, and adds `scripts/toolchain/check.sh` and
    `scripts/toolchain/proof.sh`. Xcode stays host-managed. The tools are not installed
    now; the feature does that work when it starts.
- R4 is closed by D59: the shared set is twelve types (`CreateNode`, `SetText`, `SetProp`,
  `AppendChild`, `InsertBefore`, `Remove`, `ReplaceSubtree`, `BindAction`, `UnbindAction`,
  `AttachState`, `LiveMount`, `UiBehaviour`). D53 reads on top of it: five `DomOp` variants
  map to four of them, and the other fourteen get one web type each. D59 supersedes any
  earlier text that gives the shared set another size. R7 needs no decision: D50 states the
  same rule.
- The revision pass for D41 to D59 is complete: the 17 feature files and `requirements.md`
  sections 2.2, 2.3, 5.3, 5.4 and 5.6 are updated. The owner reviews the result.

## Current implementation

- Feature 17 passes the full macOS toolchain checks, simulator build and Android debug build.
- Feature 01 provides verified readers, writers, all four generated language bindings and the embedded browser module.
- All 23 Rust integration tests and 11 browser module fixture tests pass. The readers share the same 11 binary fixtures.
- The WebAssembly and standard-library-free builds pass. The generator detects changed output and preserves the last successful output on failure.
- The owner approved the release plan for feature 19. It specifies separate Swift and Kotlin source repositories and public template installation tests.

- The [wire package guide](../../../backends/foundation_ui_wire/README.md) documents the schema, actions, manual messages and shared binary fixtures.
- The Rust example runs in a separate consumer crate. The JSON request encodes to binary and decodes with the original fields.
- Each feature now requires a README task and a documentation check before completion.

- Commit `c359d7274` records the wire format, package guide, example and native toolchain.
- Issue #617 fixed two fixture lint errors. All 23 Rust tests and 11 browser fixture tests pass on Linux and macOS.
- The host authentication and compact library tests pass with the shared cryptography dependencies and explicit nonce support.

- Commit `6d4faf280` adds explicit nonce encryption and fallible context accessors. Issue #549 is closed.
- Features 03 and 04 each have a proposed contract change for owner review. Other checks continue.

- Feature 02 defines the vocabulary tables and migration from legacy operations.
  The generated browser tables match the Rust tables.
  All 40 wire tests pass with and without the standard library.
  The browser package tests pass with the embedded vocabulary.
  The [wire package guide](../../../backends/foundation_ui_wire/README.md) includes a runnable vocabulary example.

- Feature 04 passes 29 runtime integration tests and its package guide example. The host and WebAssembly checks pass.
- Signed state verifies each field and the tag. The owner must decide how the reader treats equivalent encodings.
- The authentication, keychain, context and generator tests pass. Issue #594 tracks four existing clock reads outside the runtime.

## Next

1. Review [feature 20](./features/20-migrate-to-frame-writer/feature.md). Its implementation depends on browser parity checks.
2. Apply the reviewed migration stages before switching the default browser protocol.
3. Apply the browser acceptance gate before native implementation.


## Revised state and action plans

- Feature 04 now proposes a signer installed in the context. The signer owns its output format.
- Feature 05 follows a counter from registration through a button event to the receiver.
- The existing state tests verify the earlier prototype. The new signer interfaces and examples are design work.

- Feature 04 now shows the same state round trip on the web, iOS and Android. The issuing host owns verification.

- Decision D60 lets the author choose the state owner on web, iOS and Android. A separate trigger can explicitly reference that owner.

## Feature 03 verification

- Version 0.0.3 provides the frame writer, aligned columnar batches and lazy table frames.
- All 87 Rust wire tests pass with and without default features. All 11 TypeScript fixture tests pass.
- Formatting, strict Clippy, WebAssembly checks, binding drift checks and the executable writer example pass.
- The runtime consumer passes 29 integration tests and its documentation example.

- The revised signer plan keeps the optional signing binding in the host context. Render and dispatch apply the same host policy.

- Feature 05 now uses the agreed todo action as its main example. Feature 08 tests its view update and state attachment together.

- Features 04 and 05 now trace the protected todo route from worker startup through session lookup, rendering and action invocation.

- Feature 05 shows the todo page, sibling input, action, protected routes and two consecutive submits in one example.

- The owner approved feature 04. Features 05 and 08 show how the receiver selects the todo list. Only the renderer writes the reserved state attachment.

- The todo route and action share one render function. The author chooses the page or section to emit. Feature 08 tests a section-only render.

- Features 05 and 08 now distinguish the returned tree, receiver output and root placement. The todo helper returns its tree to callers that compose views.

- Decision D61 defines the render boundary. Features 05, 07, 08 and 11 now use one complete render reply and ordered stream delivery.

- Added research study 15 and linked it from the requirements. The action plans now describe HTTP deadlines, socket handoff and asynchronous Rust completion. The renderer plans specify local scope disposal.

- Feature 08 specifies targeted append, insert, swap and removal. Feature 04 explains independent state and view updates with a signed todo row.

- Feature 04 is complete. Runtime 0.0.2 installs context-bound signers. Wire 0.0.4 transports their bytes. Protected route, custom fixture and Wasm entropy checks pass. Feature 05 distinguishes the shared persistent context from each action receiver.

## 2026-11-20. Action runtime and dependent features

- Feature 05 is complete in runtime 0.0.3. The manager routes events. The host invokes a typed handler with its own context.
- The todo test submits twice. It reads the signed attachment from the first reply and supplies it with the next request.
- Checked all 19 feature documents. Updated 01 and 04 through 10, plus 13 through 15.
- Feature 06 is ready for review. Its expansion uses the runtime action module and preserves the function's declared return type.
- The dispatcher, template, web and native plans share the same rules for invocation, signed output and transport replies.
- On macOS, 30 integration tests and three documentation tests passed. Strict Clippy, formatting and the WebAssembly target check passed.

## 2026-11-21. Action macro

Feature 06 is complete. Applications can import `#[action]` from runtime 0.0.4 and register the generated value by name.
The [runtime README](../../../backends/foundation_ui_runtime/README.md#register-and-run-an-action) includes a tested counter action.
The paired macro and core packages now use version 0.0.22.

- The native macro and runtime suites pass. The runtime suite includes 15 compiler diagnostic cases.
- The renamed consumer builds for macOS and WebAssembly. The WebAssembly action retains a local reference across an await.
- Strict Clippy and workspace formatting pass. Six generator manifest tests pass.
- Feature 07 is next. Its dispatcher can invoke the registered action with the host context.

## 2026-11-21. Handshake and action dispatch

Feature 07 ships in runtime 0.0.5. Server and local hosts use the same action dispatcher.
The [package example](../../../backends/foundation_ui_runtime/README.md#negotiate-a-connection-and-dispatch-an-action) runs a hello and submits an action.

- Accepted connections advertise scoped server actions. Resumed connections keep independent request and reply counters.
- The host selects a render target per request or looks it up for each control on a persistent host.
- Independent replicas exchange signed counter state. Concurrent users retain separate bindings, render targets and receivers.
- Raw view operations cannot supply signed attachments. The regression covers direct, nested and columnar operations. [Issue 628](https://github.com/ewe-studios/ewe_platform/issues/628)
- On macOS, 51 integration tests and five documentation tests pass. Formatting, strict Clippy and the WebAssembly build pass.
- The repository clock check still reports four existing violations in the agent RPC crate. [Issue 594](https://github.com/ewe-studios/ewe_platform/issues/594)
- Feature 08 can queue state targets through the receiver when template lowering begins.

Feature 20 review found a blocking browser parity case before the producer switch.
Child detachment and node deletion need distinct semantics. The current default still uses the legacy protocol. [Issue 629](https://github.com/ewe-studios/ewe_platform/issues/629)

Feature 20 now defines crate ownership, compatibility stages and browser checks. The owner approved the revised plan with the remaining features.

## 2026-11-21. Templates, browser frames and actions

Feature 08 is complete. Features 09 and 10 are in progress in this worktree.

- The template macros emit shared operations. Targeted renders keep the selector and its new subtree together.
- Vocabulary version 3 adds placement and child detachment. The writer filters both for older clients.
- The browser action manager passes 30 JavaScript checks. They cover shared routing vectors, state attachments, transport errors and pending calls.
- The template tests cover all ten shared elements and the five placement macros.
- One registered action appends a row and replaces a section in one frame. The test verifies all signed state values.
- The browser task export passes native tests for reverse-order wakes, teardown, and allocation ownership.
- The todo example passes its browser checks. Feature 09 also checks disposal of local signal scopes.

After features 08–10, proceed with the remaining features in dependency order. Feature 12 requires feature 20.

### Feature 09 browser verification, 2026-11-21

The browser applies EWF1 frames through its existing node registry. Both encoders agree on all 19 legacy operations.
The Rust test confirms the committed fixtures. The browser checks row and column encodings for every eligible shared operation.
Chromium received the Rust counter frame over server-sent events. A morph kept focus and released only the discarded local scope.
The browser and component JavaScript suites passed. The optional legacy megatron binary was absent.
The `foundation_wasm_ui` and `foundation_browser` UAT Rust tests passed. The strict `foundation_wasm_ui` Clippy check passed.
Issues [547](https://github.com/ewe-studios/ewe_platform/issues/547) and [629](https://github.com/ewe-studios/ewe_platform/issues/629) are closed.

The macOS toolchain check passes under mise, including Xcode, the Android packages, Gradle and the FlatBuffers compiler.

## Browser action acceptance

The feature 10 todo scenario passes in Chromium. A local WebAssembly action opens the dialog.
The server adds a todo and updates the live count. Local filtering and server toggling both work.
A second delete of the same item reports the domain error. The browser task passes all 19 smoke tests and the todo scenario.
This result opens the feature 13 native core gate.

The compiled WebAssembly fixture verifies external signal cleanup for feature 09. Features 11, 13 and 20 are in progress.


The compiled WebAssembly fixture registers a real Rust scope on a button. A remote frame replaces the button.
The `ewe_ui_dispose_mount` export runs its registered cleanup once. Removing the replacement leaves the count unchanged.
The local bridge isolates native threads. Removing a captured child scope releases the graph borrow before its destructor runs.

Feature 11 passes four Rust tests for live delivery and replay. Feature 14 shares six binary fixtures with the Android renderer.

### Feature 20. Rust producer migration

The default local and server transports write EWF1. Templates, signals, slots, the theme and mock receivers use generated operations.
The custom protocol example and external renamed-template consumer compile. Receiver tests cover failed delivery, sequence continuity and slot release.
All 19 operation constructors match the saved frame fixtures. The package guide records release measurements for one, four and sixteen text updates.

The native core passes eight application tests, its README example, both mobile target checks, and binding generation.
The core preserves frame order during concurrent pushes and listener callbacks (issue #634).
Swift and Kotlin renderer work has started. The release build now assembles device and simulator libraries.

## Web wire retirement checks, 2026-11-21

| Check | Command | Result |
|---|---|---|
| G1 and G2 | `mise run ui-web:test` | Browser fixtures cover all 19 old operations and equivalent columnar rows. |
| G3 | `cargo test -p foundation_wasm_ui --profile uat --test live_channel_tests` | All four channel tests pass. |
| G4 | `mise run test:browser` | Two Chromium pages receive the live todo update. The server disconnects both. Both resume. |
| G5 | `cargo test -p foundation_wasm_ui --profile uat --test app_tests --test reactive_structure_tests --test slots_tests` | All 31 tests pass. Each captured batch has the same ordered effects on both wires. |
| G6 | `EWE_UI_WIRE=frame mise run test:browser` | The browser smoke suite passes. The local and streamed button have identical markup. |
| G7 | Component behaviour tests through the installed frame runtime | All 13 assertions pass. |

Feature 11 and feature 20 are complete. Feature 12 can now remove the old encoders.

### Feature 15. Android package

The sibling package contains the core, binding and renderer modules.
The Kotlin reader matches all six native snapshots. The Kotlin tests cover gaps, event state, caps, commands and mount ownership.
The native binding builds for ARM64 and x86-64. The Compose renderer builds against Android 37.2.
The starter resolves the three local Maven artifacts by coordinates. Device verification is in progress.

### Post-retirement and native checks, 2026-11-21

Feature 12 removes the old browser and Rust encoders after the seven recorded checks.
The four Rust package suites passed 187 tests. A compile-fail test verifies that the retired operation type has no public import.
The rebuilt general WebAssembly fixture sends a host message and releases its slot.
The final frame-only browser suite passed on Chromium and Firefox. Two browser pages also passed the live todo test.

Both native todo applications passed the add, complete, filter and delete flows on the simulator and emulator.
The Android test repeated a deletion. Rust returned the expected action error.
Feature 19 validates 15 Maven inputs and the Apple device, simulator and macOS archive.
Public package verification still requires the first Git tags and Maven publication.

### Feature 15 completion on 2026-11-21

The Android API 36 emulator ran the Kotlin todo and the independent package-only starter. The todo added, toggled, filtered and deleted an item.
The live count changed from zero to one and back. A second delete returned `ActionFailed already deleted`.
The starter resolved the local Maven candidate, displayed zero, and refreshed to one after another app added a todo.
Kotlin source revision `fc42a81cf668084857ba65f503f6476e97a34ef6` is ready for release staging.
The final ARM64 and x86-64 binaries match their binding archive members byte for byte. The emulator and the temporary server stopped.

### Feature 16 browser and matrix verification

The three Rust matrix tests check the authoring identifiers, component usage and marker placement.
Both native source checks found all four shared bindings. Chromium moved focus after the frame installed a focus group.
The browser tests compare each shared binding with its component source. They also verify the binding registry against the matrix.
Strict Clippy passed for the wire, runtime, component and WebAssembly UI crates.

### Native iOS renderer and release candidate, 2026-11-21

Swift source commit `577a64abdb86793ace5bd50abcda36e8888b9f8b` passed 11 tests and matched the six Rust snapshots.
The iPhone 17 simulator ran the todo flow with Xcode 27.2. An outside tap, Escape and a downward swipe each closed the sheet.
The package-only starter imported EweUI. Its first Refresh check observed new control identifiers.
A later check changed the count before Refresh. The host reported a truncated request body. The visible count check is in progress.
The native package manifest records the three source commits, wire versions, package coordinates and binary digests.
The first local release preview uses core commit `07f90ee83`. Its Apple archive checksum starts with `1c339daa`.

### 2026-11-21 — WebView example bundles

The bundle command builds all three platform examples from their mode attributes.
The Android package contains the same frames, wrappers and WebAssembly modules as its public assets.
Chrome loaded the two Android source pages, their two packaged copies and the iOS page.
Each page rendered its heading. An Android user agent also rewrote the application link on all five pages.

Feature 16 passed 53 component tests, three matrix tests, 68 runtime tests and 91 reference-enabled wire tests.
The four shared behaviours have bindings on both native platforms. The web suite passed 160 tests with one optional fixture skipped.

### 2026-11-21 — WebAssembly host checks

The default and web feature sets pass strict Clippy for all targets in `foundation_wasm`.
The package matrix now repeats both checks. The web feature passes 79 Rust tests.
The rebuilt runtime fixtures pass 74 host integration tests and 145 interface integration tests.
Twenty-one optional tests skip because their older fixture is absent.
Issue [#598](https://github.com/ewe-studios/ewe_platform/issues/598) tracks the remaining testbed matrix coverage.

### Feature 19 Android starter runtime check

The standalone package starter passed on a new Android 36 ARM64 emulator.
Gradle resolved the three modules from the Maven candidate. The app displayed zero open todos.
A second client added one todo through the public action endpoint. The starter displayed one after the test tapped Refresh.
The staging script stopped the Rust host and removed the temporary device. Public resolution runs after the first publication.

The release tests built the Swift starter from a clean checkout and the Android starter with an empty Gradle cache.
The Android device check saw zero, added one todo through the real action endpoint, then saw one after Refresh.
Kotlin release input `a23e916f12a851ecca9d60fb4e13495912d1321f` adds the default branch to its test workflow.

### Feature 19 iPhone starter and request body check

The standalone Swift starter passed on an iPhone 18 Pro simulator running iOS 27.
The app displayed zero. A second client added a todo. Tapping Refresh changed the count to one.
The Android and iOS checks both used the public action endpoint and the local package candidate.

The HTTP server now waits for unread request bytes when headers arrive first.
All six connection tests passed. Three additional requests with delayed bodies each returned HTTP 200.
[Issue 648](https://github.com/ewe-studios/ewe_platform/issues/648) records the fix.
Public package installation requires the first release.

### Feature 12 final verification and feature 19 local candidate

Feature 12 is complete. The application and browser use the frame writer and reader.
The migration example builds a custom transport and reads its text update. Its package guide documents both interfaces.
The final macOS run passed 211 tests across the macros, signals, WebAssembly, browser and todo crates. It reported 42 existing ignored tests.
Five focused HTTP suites passed 38 tests. The full macOS HTTP suite has a repository exception under [issue 546](https://github.com/ewe-studios/ewe_platform/issues/546).
The additional connection suite passed six tests. The seven parity checks preceded removal. The migration spanned more than four commits.

The release preparation command built both mobile artifacts from core commit `686761cd9`.
The local candidate manifest is `target/native-ui/candidate/native-ui.json`.
It records three source revisions and both artifact digests.
Both standalone starters built from these artifacts. Swift passed eleven package tests. Android completed all 36 build tasks with an empty Gradle cache.
Public release signing and installation remain open.
Seventeen of the nineteen indexed features are complete. Feature 07 records its open clock check. Feature 19 awaits publication.

Feature 19 has a proposed monorepo source layout and iPhone todo design. Both await owner review.

Feature 19 now specifies GitHub Releases and Swift package tags in ewe_platform. Implementation awaits plan approval.

Features 21 and 22 specify the installable libraries under mobile/ios and mobile/android. Feature 19 releases both. The example apps consume them.

Features 21 and 22 now specify four runnable todo apps. Each platform has Todo Server and Todo On Device. The package-only starters remain release checks.

### Features 21 and 22. Mobile packages and four todo applications

Both libraries and all four applications now live in ewe_platform. Both packages passed clean consumer builds from candidate `8c5243b26`.
The Swift package passed eleven tests. The Kotlin library passed thirteen tests.
The Rust suites passed 92 wire tests, one server test and one offline action test for both platform configurations.
The browser integration suites passed 145 and 160 tests. Each suite skipped one optional fixture.

Todo On Device rendered its first screen and completed its task flow on each simulator with the test server stopped.
Android also verified that the installed application has no network permission.
Todo Server ran on both platforms. A second client read the saved task. Each on-device app kept its own store.
Both package-only starters displayed zero, sent Refresh, and displayed one after a second client changed the server store.
The iPhone simulator tests also passed with dark appearance and accessibility-extra-large text.
The unsigned physical iPhone build passed. Physical device execution was outside the simulator test run.

The monorepo candidate is in `target/native-ui/mobile-release-preview/`. Its manifest records both archive digests.
Swift built from a clean candidate package. The Android starter executed all 36 build tasks using a fresh Gradle cache.
Feature 19 still requires public publication and public dependency resolution.
Nineteen of 21 indexed features are complete. Feature 07 retains its repository clock check.

### Feature 23. Native design and themes

The project now has local design skills for Android and iPhone.
Feature 23 proposes native defaults, application themes and checks for both host types.
The design preview and baseline captures are ready for owner review.
Nineteen of 22 indexed features are complete. Features 07, 19 and 23 have open work.

The specification now links to both skills in the main project’s shared agent submodule.

### Mobile project templates

Feature 24 proposes two mobile templates for the existing project generator. Each supports a server or on-device Rust host. Implementation awaits review.

### Release integration checks

The feature branch now includes current master and release changes.
Cargo resolves 116 workspace packages. The release script verifies 22 nested lockfiles.
Three macOS key provisioning tests pass with age 0.12.
The release checks still need to pass on all three systems.

### Todo application walkthrough

Part 1 records the Android and iOS entry points. The next part follows the screen into the Rust core.

### Mobile WebSocket actions

Feature 25 proposes WebSocket action delivery for Swift and Kotlin. The specification and the walkthrough link to the delivery contract.

### Connection sharing and resume

Feature 25 now specifies shared connections on all three platforms. Each subscription resumes through a protocol message.

### Proposed connection sharing defaults

Feature 25 now defines the sharing attribute and its transport defaults on all three platforms.

### ConnectRPC transport proposal

Feature 26 proposes host network adapters for Connect remote procedure calls on mobile and WebAssembly. Implementation awaits design review.

Feature 27 proposes one Rust package for the todo server, browser module, and mobile library. Implementation awaits review.

Feature 27 now proposes a browser LocalApp builder that accepts the application context and action registry.

Feature 27 now covers mobile startup and a Rust client that calls a remote Foundation service.

Features 26 and 27 now describe direct transport injection and native provider lookup.

Feature 23 now specifies explicit container tags and per-tag components. The owner approves implementation of this section.

### Explicit container tags in Feature 23

Vocabulary version 5 adds Modal and BottomSheet. Overlay keeps its existing identifier.
Rust now sends the same Add dialog tree to all three platforms. The browser example no longer copies a named form field in JavaScript.
Each mobile tag has a dedicated component that renders its supplied children. The browser opens a native modal dialog.
The Rust runtime passed 68 tests. The Rust wire package passed 88 tests. All 12 TypeScript fixture checks passed.
Chrome verified measured layout, background input, modal focus, Escape dismissal, button submission, and keyboard submission.
Both todo examples passed their application flows on iPhone and Android. The native offline Rust test also passed.
The JavaScript suite passed 146 tests. One legacy test skipped because its optional fixture was absent.

Feature 08 implements Either in the shared markup macro. The todo toggle now selects its action inline.
The runtime passed 70 tests. The browser macro and reactive structure suites passed 41 tests.
The todo action and native offline tests passed. Compiler tests cover invalid branches and conditions.

Feature 28 proposes typed action input with String as the default. The signal-backed todo store remains a discussion example.

Feature 29 proposes an optional thread-safe signal runtime for native applications. The design awaits review.

Feature 29 now requires combined-build tests for queued hub updates and per-action replies.

Feature 29 now names SingleThreadedRuntime and MultiThreadedRuntime. Both create signal scopes. Runtime remains an alias for the local type.

### Feature 29. Thread-safe signals

Both named runtimes now expose scope creation. The new native writer returns the result of each atomic update.
Both runtimes share the height-ordered work queue. The local type alias and hub remain available.
All four package configurations passed on macOS. The browser todo flow passed in Chrome.
Linux and Windows cross-checks passed. Their native test runs remain part of the configured continuous integration matrix.

Feature 05 now specifies local-first lookup on both web and mobile surfaces.

Feature 30 proposes reusable frame readers and a simpler HTTP route surface for the todo example.

Feature 30 now separates HTTP route attributes from the proposed view integration crate.

Feature 30 assigns explicit and attributed route registration to Router.

Feature 30 defines Router::mount for handwritten and generated route handlers.

Feature 30 now gives initial routes a full-view response contract and leaves placement targets to explicit updates.

The owner approves the Feature 30 view-handler integration. Implementation starts with its route and response dependencies.

Feature 30 adds HttpApp::mount as a direct delegate to Router::mount.

Feature 30 requires lazy response bodies and independent tests for source inspection and rendered output.

The owner assigns Features 23 through 30 to one implementation agent. Finish and verify Feature 30 first.
Then review Features 23 through 29 and complete the remaining work one feature at a time in dependency order. Feature 29 already records completion.

### Feature 30 implementation

The wire reader now accepts files and asynchronous byte streams. Both readers use one decoder.
The shared router registers a method, path, and handler. Native adapters accept ordinary functions.
The view handler selects HTML, a frame, or JSON in its return value.
The body writer retains the request scope and writes each body once.
The todo server registers its routes without reading or writing frames. A successful mutation publishes the open count.
The browser integration test passes with the installed Chrome executable. It covers add, cancel, delete, filter, and live replay.
The iPhone simulator passes all three offline and server application tests.
The Android emulator passes startup, mutation, replay rejection, and offline store isolation.
The HTTP, wire, runtime, and signal suites pass. The generator reproduces the checked-in bindings.
Feature 30 is complete.

Feature 23 now requires shared utility classes and platform-specific overrides from one theme.

### Feature 23. Shared classes and native hosts

Vocabulary 7 carries the class list on a shared control. Earlier vocabulary rows stay fixed.
One Rust theme supplies the browser stylesheet and the mobile utility manifest.
Both public hosts accept a theme. Changes preserve the screen connection.
Android uses a Material top app bar, segmented buttons, list items, and checkboxes.
The runtime and wire suites pass. Chrome verified computed color and padding on a real todo row.
The iPhone and Android application checks cover local and server actions.
Visual checks and device tests for a live theme change continue.

The revised entry sheet design places Cancel and Add on one row on iOS and Android. The user approves the entry sheet layout on both platforms.

The Material confirmation dialog now places Cancel and Confirm beside each other.
The Pixel checks passed in light, dark, and branded appearances.
Each check compares the button positions, cancels once, and then confirms deletion.
The [device captures](features/23-native-design-and-themes/feature.md#device-captures) show each result.

Both entry sheets now group Cancel and Add below the input. The controls keep their node identifiers.
The iPhone and Pixel tests verified both buttons above the software keyboard in all three appearances.
Cancel discards the typed draft. The submit button and keyboard retain the original input binding.
The six entry captures show the revised layout. The Pixel test also checks its keyboard inset.

Feature 23 is complete. Twenty Swift simulator tests and six Android device tests passed.
The on-device and server applications passed on both platforms after the sheet change.
The browser verified theme changes on the displayed row. The wire, runtime, and theme suites passed.
The accessibility checks used the platform control trees. No person reviewed synthesized speech.
Feature 27 starts with the single todo package. Keep the three platform outputs and existing application calls.

### Feature 27. One todo package

The server, browser and both mobile hosts build from one manifest. The public mobile constructors keep their names.
The browser loaded the new Wasm module and ran local and remote actions. Both iOS and Android application suites passed.
The Rust network client passed immediate and deferred negotiation, local service access, and invalid reply tests.
The native provider looked up each service once. Two actions used the same native handle.
Feature 27 stays open for the Connect service provider from Feature 26.

Feature 31 proposes shared control tags. Feature 05 proposes direct host service access. Both design changes await approval.

The user approves direct host service access in Feature 05 and all control tags in Feature 31. The current implementation agent owns both changes.

Feature 26 now requires an ordinary typed service call from Swift and Kotlin through their native network clients.

### Feature 26. Connect through a platform client

The generated Actions and Todos clients use the same platform HTTP transport.
The example serves ordinary typed data on a separate router with one procedure.
Android instrumentation received task 42 and a typed NotFound error from that service.
The Android Connect screen passed add, filter, delete and isolation checks.
The generated streaming test received two messages before the response ended.
Swift and browser verification continues.

Feature 32 defines named placement for all applications. The todo migration verifies one live endpoint across three platforms.

Swift and Kotlin each called the generated GetTodo procedure through the native network client.
Both received task 42, “Buy milk”, and a typed missing-task error for 999.
The service ran without a screen or a Foundation frame.
Both mobile application suites passed. Chrome passed remote actions, local actions, and event-stream replay.
Features 26 and 27 are complete. Work starts on direct host methods in Feature 05.
Issue 668 tracks view recovery after live replay history expires.

Feature 05 exposes the host context methods on the action context. Applications and tests now use those methods.
The runtime passed 75 integration tests, nine documentation tests, Clippy, and its WebAssembly build check.
Feature 31 adds twelve node kinds. The existing Modal and BottomSheet composition covers the thirteenth control.
The wire tests and the Android library build pass. Device and browser checks continue.

Feature 33 proposes automatic recovery for a view after replay expires. Issue 668 remains open until platform verification passes.

Feature 32 specifies two shared screen routes. The full todo screen uses /initial. The count screen uses /open-count.

The user approves Feature 32 with both shared screen routes. Implementation is queued.

Android ran all six renderer tests and both todo applications after the control migration.
The nine new captures preserved the approved layouts. Each theme passed the entry and confirmation button checks.

Feature 31 is complete. The iPhone 17 ran 20 Swift package tests and all three theme reviews.
The entry screenshots show the keyboard, Cancel and Add. The shared controls passed on web, iOS and Android.

Feature 34 proposes optional host graphics services on web, iOS, and Android. It awaits review.

The user approves Feature 34. The implementation agent adds it to the existing queue.

Feature 28 adds structured input to actions. Text remains the default.
Rust accepts a second input type. The browser, Swift, and Kotlin bridges expose explicit structured submission.
The wire fixture records nested input. Rust tests cover signed state, unit state, aliases, and decode failures.

Feature 35 proposes existing device access. Rust requests the device. The host invokes the configured local Rust action when ready.

Feature 28 is complete. All 78 runtime tests and 97 wire tests pass. Swift passes 21 simulator tests. Android passes its unit and emulator suites. Browser action tests, WebAssembly compilation, generated files, and strict Clippy checks pass. Feature 24 is in progress.

The user approves Features 28 through 35 for implementation. Feature 24 is in progress.

The user approves Feature 25 for implementation after the current mobile template work.

Feature 36 proposes Mathalley as a second todo view. The user schedules it after every other feature.

Feature 24 generates four mobile projects. The packaged archive contains 63 files, including the binary Gradle wrapper. Both remote starters pass the Refresh check. The iPhone simulator and Android emulator each show the server count change from zero to one. On-device application checks are in progress. The first public command installation depends on registry release issue #672.

Feature 24 is complete against local package candidates. Both generated on-device counters changed zero to one with networking disabled. The Apple build produced device and simulator slices. Android built both supported application binary interfaces. The generator, package, macro, and existing template tests passed. Strict Clippy passed. Issue #675 is closed after the Android safe-area check. The public mobile installation remains with Feature 19. Feature 25 is in progress.

### Feature 25. Shared connections

Two browser action managers used one live socket to the todo server. The server assigned each screen a separate session.
One screen added a todo. Only that screen received the three reply messages.
The focused browser suite passed 20 tests. The Swift package passed 21 simulator tests. Both Android unit test tasks passed.
Subscription replay, connection lifecycle tests, and native network checks remain in progress.


Feature 25 is complete. Chrome tested local actions, remote actions, and replay after a stream disconnected.
Two independent WebSocket clients shared one connection. They received their own replies and replayed from different cursors.
The server also delivered replay through server-sent events (SSE) and a length-prefixed HTTP response.
The iPhone 17 simulator and Android emulator submitted a todo over WebSocket.
Both platforms also received targeted replay errors through all three live transports.
The Swift package passed 23 tests. Android passed core tests and built the Compose library.
The browser suite passed 152 tests and skipped one. All 95 Rust wire integration tests passed.
The runtime, native core, HTTP adapter, and six live feed tests also passed.
Feature 32 is next. Feature 19 still requires release access for public package verification.


### Feature 32. Portable view targets

The browser, iPhone simulator, and Android emulator displayed one count update from the same running server.
Both mobile starters loaded `/open-count` and refreshed the count. All three full applications loaded `/initial`.
The common placement fixtures passed on all three renderers.
Each renderer applied the same frame to two views with identical element names and node identifiers.
The second view retained its count after the first closed. Columnar and table placements rejected duplicate names before replacement.
The browser suite passed 153 tests and skipped one. The iPhone simulator passed 24 tests.
Android passed its core tests and built the Compose library. Rust passed 79 runtime tests and 100 wire tests.
Rust also passed 11 runtime documentation tests and ignored two examples.
The first Feature 32 stages cover framework placement and the count. The Todo target migration remains open.


### Feature 33. Recover a receiving view

The browser, iPhone 17 simulator, and Android emulator recovered after the server discarded the requested history.
Each client started at one. Each loaded exactly one replacement snapshot through revision four.
The test published five before sending the snapshots. Each client applied that missing update and displayed five.
All three clients passed with a typed stream error and again with an HTTP 410 response.
Android also cleared its temporary connection error after recovery.
Thirty concurrent snapshot requests matched the committed count during twenty adds.
The Swift package passed 26 tests. Android passed core tests and built Compose.
The browser suite passed 156 tests and skipped one. Feature 34 is in progress.

### Feature 34. Host graphics in progress

- The Mac runs the shared compute shader on Apple M5 Metal. Its output is 1, 5, and 15.
- The wire vocabulary now includes the DrawingSurface element. All 101 wire integration tests pass.
- The native core exposes the host graphics service through its application context.
- The iPhone device and simulator libraries build. Browser and mobile presentation checks are in progress.

### Feature 34 complete. Feature 35 starts

- Chrome WebGPU, iPhone simulator Metal, and Android emulator Vulkan ran the shared shader.
- Each renderer passed two-surface pixel checks, zero-size suspension, stale handle rejection, and target recreation.
- The Mac Metal device passed loss and reinitialization. All five Rust graphics checks passed.
- The wire suite passed 101 checks. The JavaScript suite passed 157 checks and skipped one existing check.
- The todo browser module rebuilt. Its Chrome action, streaming, and reconnect checks passed.
- The graphics and native crates passed Clippy with warnings denied. No physical phone was connected.
- Feature 35 now adds requests for a host-owned device and replies through a registered local action.

### Feature 35. Host device verification

- The Mac passes nine graphics tests, including loss of a borrowed device and cancellation during a replacement.
- The iPhone 17 simulator passes the original Metal queue, texture, visible preview, and local refusal tests.
- The Swift package passes 29 tests on the simulator.
- The todo application imports its live channel from `foundation_wasm_ui::server`.
- The server uses the stream handler from `foundation_ui_http`. Only browser tests enable the browser driver.
- A fresh iPhone launch receives status 200 for the live stream and status 204 for the resume request.
- The investigation continues for the reported status 400. Browser and Android graphics verification also continue.

### Live stream compatibility verification

- Seven live channel tests pass. They cover replay and new publications for an older iPhone vocabulary.
- The todo server passes end-to-end subscription checks for version 11 over server-sent events and version 10 over streamed HTTP.
- Both requests resume on the open delivery session. The server still rejects a request that names another session.
- Chrome passes the server and local action test after the live route moves out of the browser test module.
- The iPhone 17 simulator opens the live stream with version 11 and version 12 in separate application runs.
- Both runs receive status 200 for delivery and status 204 for resume. Add, complete, and reopen work without manual reconnection.
- The original server on port 8080 keeps its in-memory todos during these checks. Each test uses an isolated server.

Feature 07 also passes its last check. The repository time source check reports zero violations.

## Host graphics and shared todo checkpoint

Feature 35 passes its graphics checks in Chrome, the iPhone 17 simulator, and the Android emulator.
The native Rust suite passes eight tests. The Swift suite passes 29 tests.
The Android graphics tests verify the final texture on the displayed surface.
Issue #692 tracks a separate Android dialog test failure. Physical phone coverage remains open.

The shared todo server publishes the open count. Connected clients also need the changed rows.
The sync repair owner handles the framework changes and the browser-to-phone test.
Port 8080 keeps the current session and its data during this work.

### Todo list synchronization

- Issue #693 tracks missing list changes on clients that subscribe to the todo stream.
- The server puts the list projections and open count in one ordered frame.
- The receiving view keeps its filter, dialog, and live mount during list changes.
- Browser and mobile checks exercise mutations from a second client and replay after a disconnect.
- The worktree server restarted on port 8080 with all four existing todo identifiers, titles, and completion values.
- Chrome and the iPhone simulator verified live row creation and completion on port 8080. The temporary check row was removed.
- The isolated iPhone test verifies draft and filter preservation plus replayed deletion without pressing Reconnect.
- The two-browser check, 95 wire tests, todo action test, and streamed replay checks pass.
- Chrome and the iPhone each added, completed, reopened, and deleted a todo. Both peer platforms received the changes.
- Chrome, iPhone, and Android each recovered by replay. The test recorded three initial snapshots and six resume requests.
- Android-origin checks remain open. The Android emulator stalled during text entry on the Google APIs image.
- The Android test image run stopped before the Android-origin sequence completed. Issues #693 and #698 remain open.

### 2026-11-22 — Android to Chrome and iPhone

The Android test emulator starts all four actions on one isolated server.
The table shows the row named `Android peer todo` on each receiving client.

| Android action | Chrome row | iPhone 17 simulator row |
| --- | --- | --- |
| Add | The row has a Complete button. | The row has an empty circle. |
| Complete | The row has a Reopen button. | The row has a check mark and a line through its title. |
| Reopen | The row has a Complete button. | The row has an empty circle again. |
| Delete | The list has no matching row. | The list is empty and shows zero open todos. |

The server reports three live connections after deletion.
Each client loads its initial view once.
Both receiving clients show all four changes without manual reconnection.
These checks complete the two remaining directions in the six-direction test.
Issues #693 and #698 contain the results and are closed.
After the test, the iPhone simulator connects to the regular server on port 8080.
The restored screen shows five open todos.

## Graphics worker shutdown

The base Linux Advanced Micro Devices 64-bit (AMD64) test process exited with status 139 in four default-concurrency runs.
A serial run on the same binary passed.
The fix adds an asynchronous shutdown method and a test for concurrent waiters.
The fixed Linux AMD64 suite passed three default-concurrency runs. Each run passed seven tests and skipped three hardware tests.
The full crate checks and native Linux 64-bit Arm (ARM64) checks remain open.

### External drive verification on 2026-11-22

Branch `resume/69-graphics` starts at `35939b13e`.
Its worktree uses the Git directory on the external drive.
The browser build at this checkpoint fails with Rust error E0063.
The browser constructor omits the worker completion receiver. [Issue 700](https://github.com/ewe-studios/ewe_platform/issues/700)

The repair closes the canvas queue when the shared queue drains.
Both queues finish their accepted work before the owner releases its resources.
A browser test starts shutdown from a service clone while the browser host remains open.

The WebAssembly library and its browser test program compile.
The full Chrome graphics test passes on the Apple Metal 3 adapter.
The shared service completes the accepted canvas request before shutdown returns.
The next canvas request fails as expected.
The screenshot samples match red, blue, and blue.

Native Arm Linux passes seven default tests and three adapter tests in separate runs.
The adapter report identifies Mesa llvmpipe as a software renderer.
On macOS, the Metal adapter also passes all ten tests across those two runs.
Clippy rejects two unnamed default values in the lease tests.
The test now names both graphics descriptor types. [Issue 701](https://github.com/ewe-studios/ewe_platform/issues/701)

After the lint repair, two native Arm Linux runs each pass all ten tests together at default concurrency.
Both runs use `cargo test --profile uat -p foundation_ui_gpu --test integration -- --include-ignored`.
Strict Clippy passes on native Arm Linux, Linux AMD64, and macOS.
The macOS repeat passes seven default tests and all three Metal adapter tests.

The full Linux AMD64 crate check passes formatting, build, strict Clippy, tests, and the WebAssembly check.
The default integration test passes seven tests and skips three adapter tests.
The workspace manifest still reports three unused dependencies. [Issue 596](https://github.com/ewe-studios/ewe_platform/issues/596)

### 2026-11-22 — Integration with master

The local candidate merges preview `dc3776fa4` and master `17e64db06`.
Its merge commits are `d2cce054e` and `1307ac73a`.
The review covers 96 package manifests, 12 lockfiles, four Rust files, and one workflow.
All 118 workspace packages resolve with the locked versions.
All local version requirements match their workspace packages.
The workflow retains all 11 changed feature steps and all seven changed master steps.

- Issue #702 covers the clock methods on the action context. The repository check now recognizes these approved methods.
- Issue #703 covers the native error derives. The error types retain their names, variants, and message text.
- Issue #704 covers development dependencies. The repository check now counts error traces in test sources.
- Issue #705 covers the graphics error derives. The graphics service uses the workspace derives.

All 131 infrastructure tests pass. The browser script suites pass 172 tests and skip one.
The native, wire, web handler, and remote call suites pass 129 tests and ignore one documentation example.
The keychain and graphics suites pass 85 tests. A separate macOS run passes all three graphics hardware tests.
The action context test passes for the forwarded clock methods.
The runtime suite passes 79 integration tests and 11 documentation tests on macOS. It ignores two documentation examples.
The macro and browser crates pass 44 unit tests.
The macro integration suite passes 54 tests with an external build directory.
The remaining migration test passes when Cargo builds inside the checkout.
Issue #712 tracks the external build directory failure.

### 2026-11-22 — Native graphics checks on Linux

Issue #713 records two Linux build warnings in the native graphics bridge.
Only Apple and Android build the device grant constructor. Both platforms use it to import a device.
Other targets return the existing incompatible surface error. That path now ignores both the target and the graphics instance.
The Linux AMD64 gate passes formatting, the all-targets build, and strict Clippy at `e0640f9cf`.
Linux passes eight default, ten app, and eleven tasks integration tests.
Each configuration passes one documentation test and skips the builder example.
macOS passes eight default integration tests and one documentation test. It skips the same example.

## Todo target audit

Feature 32 migrates the live count. The Todo agent owns the remaining target migration under issue #714.

The revised Feature 32 plan assigns mutations to the server. Host actions own dialogs, cached search, filters, and game navigation. The revision awaits approval.

The owner bans numeric anchors in application code. Issue #714 covers removal of the remaining Todo anchors.

The review adds optimistic submission, frozen search results, and a separate one-minute block demonstration to the proposed design.

The proposed full Todo page renders record changes from the local store. Server writes return and publish the same typed change.

The proposed optimistic flow covers Add and Delete. The local store tracks each pending request until reconciliation.

### Todo browser module after a checkout move (issue #715)

`EWE_TODO_MODULE` selects the browser module at server startup. The server checks the file and header before it prints the address.
On macOS, five temporary servers verified normal startup, bounded replay history, backup restoration, native startup, and data-only requests.
The first three served the same 1,001,876 module bytes and the generated Connect client from the external checkout.
The restore check found the saved test title in `/initial`. The data-only check returned task 42 with a missing module override.
Both Rust action tests and both JavaScript transport tests passed on macOS.

One local action renders the full Todo page rows and count from the same store revision. The store confirms a pending todo after applying its committed change.

### Complete Linux AMD64 graphics run

The project Linux image runs the graphics test binary from commit `776b98b6c` with `--include-ignored`.
Mesa supplies the software Vulkan adapter. All ten tests pass at default concurrency. No tests skip.

## Todo target migration status

Twelve application constants still assign numeric targets from 40 through 51.
The Todo agent owns removal from shared rendering, actions, and host startup.
Issue #714 stays open until the migration passes renderer checks.

## Specification 69 completion review

The [completion audit](completion-audit.md) covers every assigned feature number.
The audit separates current checks, earlier platform runs, and pending work.
The shared Todo renderer now has one entry point. Feature 10 no longer directs callers to the retired browser wrapper.

### Feature 17 Android tool version check

Issue #720 fixes the repository check for Android tool versions. The workflow checks the wrapper and catalog in `mobile/android`.
The current Gradle and Kotlin versions pass. Missing files and mismatched versions fail the check.

Feature 06 proposes compiler selection for action bodies. The current macro already provides runtime scope selection.
The owner approves the extension. The Todo agent owns the compiler changes and external consumer checks.

### 2026-11-22. Todo target migration and action output roles

The combined worktree has one Todo registration list and one dialog declaration for each intent.
The shared page uses named targets for the list, filter, count, dialog, search, and notification.
A committed change carries data to the receiving view. The host applies it to the local cache in order.
The Android core passes 18 tests, including named-view allocation. Compose compilation passes.
The iPhone simulator passes 29 tests and a separate named-view allocation test.
The macOS Swift suite passes 24 tests with the local task-enabled library and zlib.
The JavaScript suite passes 158 tests and skips one test.
The browser bundle check passes in Chrome for the readable and compact files.
The action macro keeps metadata on each output. The runtime selects browser, mobile, and server implementations independently.
All four external dependency graphs select the expected platform libraries. Each release artifact contains only its eligible handler markers.
The native server and combined builds each pass two dispatch tests. Chrome sends `server:add_todo` from the browser-only build.
The application uses one registration list. The browser release of Todo builds with local pending storage.
The server keeps the original position for a repeated deletion.
Pending Todo checks include durable retries, restart recovery, and the updated three-host run.
Issue #714 stays open.

Feature 27 proposes build-time staging beside the executable and one server constructor.
The revision moves the seeded data service to test support. It awaits approval.

The Feature 27 proposal now uses one asset declaration for development disk reads and embedded release files.

The browser test build found a public macro dependency failure in issue #723.
The browser package now exports its template types. The macro uses that export when the caller imports the browser package alone.
The compiled Chrome fixture passes for both runtime bundles after the fix.

### Feature 32 search during a pending deletion

The host removes its confirmed deletion from frozen search results. Unrelated results stay visible until the query changes.
The restart test keeps the original creation identifier and displays the pending title and retry button.
Four Todo action tests and three native dispatch tests pass on macOS.
Chrome adds, completes, reopens, and deletes a row on the isolated server.
The JavaScript suite passes 158 tests and skips one. The updated three-host run is pending under #714.

The native restart test now covers a server validation error after retry.
The app preserves the title, shows the server message, and lets the user edit the rejected submission.
A corrected title gets a new creation identifier. The pending store removes the rejected entry in the same write.
All three native dispatch tests pass.

A fresh full runtime run passes 80 tests, including the action and view compiler tests.
Chrome passes the delayed addition, failed request, retry, and confirmed deletion checks.
Feature 32 records the pending and retry screenshots.

Android now reports a foreign transport exception through the Rust error result. Issue #729 records this fix.
The callback conversion test passes. The Android app displays **Try again** after HTTP 503 and retries the saved addition.
All three hosts then display the new record, its completion, its reopening, and its deletion.

### 2026-11-22 — Todo changes reach all three hosts

One isolated server served Chrome, an Android Pixel emulator, and an iPhone 17 simulator.
The installed three-host test passed in 175.534 seconds.

| Origin | Add | Complete | Reopen | Delete |
| --- | --- | --- | --- | --- |
| Chrome | Both phones showed Browser peer todo. | Both showed Reopen. | Both showed Complete. | Both removed the row. |
| iPhone | Chrome and Android showed iPhone peer todo. | Both showed Reopen. | Both showed Complete. | Both removed the row. |
| Android | Chrome and iPhone showed Android peer todo. | Both showed Reopen. | Both showed Complete. | Both removed the row. |

Both phones showed pending additions before server confirmation. Each received a temporary server error and showed **Try again**.
Each retry produced one confirmed row. The browser kept its draft and selected filter during peer changes.
The iPhone resumed live delivery after disconnection and applied the deletion.
The test logs are in `target/agent-work/todo-logs/threehost-{peer,xcode}-before-resource.log`.

Chrome also passed the held-deletion test. The pending row showed **Deleting…** and retained the confirmed count.
A temporary error showed **Try again**. The successful retry removed the row and changed the count from one to zero.
The browser action regression passed over HTTP, WebSocket, and Connect RPC. Its separate external-peer test requires a live server.

The second run used the rebuilt native resource bindings. It passed the same three-host test in 185.201 seconds.
The four native pending and retry screenshots are in the Feature 32 screenshots directory.
The peer log and Xcode log are in `target/agent-work/todo-logs/threehost-peer.log` and `threehost-xcode.log`.
The Android screenshot also shows a stale channel error after successful reconnection. Issue #732 tracks that status message.
The separate one-minute block demonstration remains open under issue #714.

The owner approves one UUID per Todo in Feature 32. The Todo agent owns the record, protocol, binding, and fixture updates.

### Feature 27 resource verification

The Todo icon has identical bytes in Chrome, the installed iPhone simulator app, and the installed Android emulator app.
Both native readers also identify missing hosts, invalid paths, and browser-only resources.
The moved development server serves disk edits. The release server embeds its assets and runs alone.
Specification 90 Feature 3 records the resource implementation, package checks, and installer dependency.

### 2026-11-22 — One identifier per Todo

The submitting host generates a version four universally unique identifier (UUID) from injected entropy.
Pending additions, confirmed records, deletion receipts, and the typed data service use that same identifier.
The server rejects missing, numeric, and malformed identifiers. A delayed Add after deletion leaves the record absent.
Four action and startup tests and three native tests pass. Both socket replay and concurrent snapshot tests pass.
The Android data procedure returns the requested UUID and rejects a numeric string. The three-host run is in progress.

Feature 32 now documents routed child actions and direct transport errors. The next owner handles implementation.
Commit `2fc68c85a` already removed the separate notification marker.

## Feature 32 saved Todo list

The server restores version 4 universally unique identifiers (UUIDs).
Use `ui_todo --convert-backup SOURCE NEW` once for a numeric backup.
Save its identifier map with the two backup files.
Three command-line tests pass on macOS with the `uat` profile.
A separate loopback server restored eight converted records from a private copy of the live backup.
The GetTodo procedure returned each saved title and its new identifier.
All eight completion states and record positions matched the source.

Feature 32 assigns UUID generation with injected entropy to the shared UUID module. Implementation belongs to the next owner.

### 2026-11-22 — Three-host UUID acceptance

Chrome, the Android Pixel emulator, and the iPhone 17 simulator shared one isolated server.
Each host added, completed, reopened, and deleted its own record. Both peers received each change.
The test passed in 212.168 seconds. The browser recorded the same identifier through all four changes.

| Origin | Record identifier |
| --- | --- |
| Chrome | `fac5c420-80f2-4486-bae3-96ae757085f4` |
| iPhone | `d028b3cc-deb1-4b34-9c42-129adce51fc6` |
| Android | `47e076d3-ca6e-4928-a38d-627305db3547` |

Each phone retried a failed addition. Chrome separately retried both an addition and a deletion.
Both native data clients returned the requested UUID, reported an unknown UUID, and rejected a numeric string.
The browser regression passed over HTTP, WebSocket, and Connect RPC. Only the submitter saw its confirmation.
Seven Rust action and mobile tests passed. Both concurrent snapshot and socket replay tests passed.

The device log is `target/agent-work/todo-logs/uuid-threehost-xcode.log`.
The row log is `target/agent-work/todo-logs/uuid-threehost-peer.log`.

The packaging contract assigns Todo browser module production, validation, and staging to the build. Runtime migration remains pending.

Feature 27 requires the server build hook to produce the browser application and Connect bindings from a clean checkout. Implementation remains pending.

Feature 32 explicitly retires the custom Todo outbox when the shared action and storage path passes its acceptance checks.

Feature 32 assigns wire encoding and decoding to the framework. Todo handlers supply typed data or markup.

Feature 32 extends the simplification review to the entire shared Todo directory. The implementation remains with the next owner.

Feature 27 requires one deployed JavaScript entry and one framework resource handler. The current per-file routes await replacement.

Feature 37 consolidates the Todo redesign. The production startup branches still exist. Implementation and acceptance checks remain open.

Feature 37 now assigns browser startup, storage adapters, and transport wiring to their framework owners. Implementation remains open.

Feature 37 selects IndexedDB for durable browser Todo submissions and assigns both browser storage providers to `foundation_db`. Implementation remains pending.

## Feature 37 native transport selection

Feature 37 now specifies one iPhone startup path for all three action transports. Implementation and native verification remain pending.

## Feature 37 Android transport selection

Feature 37 requires all three transport tests and the independent WebSocket test on both Android and iPhone. Implementation and verification remain pending.

## Todo startup checkpoint

Both native Todo hosts now select one action transport and use one core factory. The Rust server uses `#[valtron]`. All three backup command tests pass. Native transport checks continue.

## Feature 37 native transport verification

Commit `e23b24019` passes the three transport checks on the iPhone 17 simulator and Android emulator.
Each test loads a fresh server view, opens the local dialog, adds a todo, completes it, and reopens it.
Each test checks the confirmed count. Each transport uses a separate server process.

- Swift runs `TodoTests/testAddTaskToFreshServerStore` through `xcodebuild test-without-building`.
- Android runs `scripts/ui_native/check-android-todo.py` with the `server` argument.
- Rust runs `cargo test -p ui_todo --test backup_cli --profile uat`. All three tests pass.

The first Android Connect run submits a partial title. The repeat passes. Issue #737 tracks this result.
The independent native WebSocket service remains pending.

## Independent native WebSocket service

Rust actions can open a host WebSocket through `AppWebSocket::open`.
Swift uses URLSession. Kotlin uses OkHttp. Each socket has its own lifetime.
The iPhone simulator and Android emulator pass the independent socket test.
Each test exchanges text and binary messages with an echo server.
Each closes that socket and receives a rendered count from the Todo action socket.

Run `TodoTests/testIndependentWebSocket` with `EWE_SOCKET_ECHO` and `EWE_TODO_URL`.
Run Android instrumentation `ReplayCheck` with `socket_echo` and `server`.
Supply a WebSocket echo endpoint and a running Todo server for each test.

## Shared Todo identifiers

Todo uses the version four identifier from `foundation_compact`. The host entropy source supplies its bytes.
The backup converter and pending Add use the same constructor. Todo no longer needs `shared/id.rs`.
Two identifier tests, four action tests, three backup tests, and three mobile Rust tests pass.
The browser WebAssembly target passes its Cargo check. The next action change moves pending Add into the host submission action.

## Typed child calls from native actions

A native host handler can now call `ctx.trigger_structured("server:save", &input).await`.
The framework publishes queued view updates before the send. It uses the screen's existing action manager and transport.
Immediate replies reach the screen listener. A socket handoff can finish before a reply arrives.
The handler receives routing and immediate transport errors through its Rust result.

All 11 native core integration tests pass on macOS. The network application test and the browser compilation check also pass.
Browser child dispatch and the shared Todo submission actions remain pending. The existing Todo send adapters still run.

## Feature 37 shared submission actions

The browser and mobile clients use the same host actions for Add, Delete, and Retry.
Each action saves its pending change, renders the preview, and calls the server through its context.
The browser runtime handles reply matching and child errors.
The mobile core uses the selected transport directly.
The browser manager tests, Chrome action test, and mobile Rust tests pass.
Browser startup, storage providers, and resource packaging still need work.
The iPhone simulator and Android emulator each added and updated a todo over all three transports.
The checks covered HTTP, ConnectRPC, and WebSocket.

## Feature 37 browser module loading

Todo uses the shared module loader for its browser module.
The loader reports the address and HTTP status for a missing resource.
The loader tests cover missing resources, invalid module bytes, and a valid streamed module.
The framework task regenerated the readable and minified bundles. Its check passed.

## Feature 37 three-client verification

Chrome, iPhone, and Android each sent changes that reached the other two clients.
The live test kept the receiving client's search and unfinished draft during updates.
The iPhone and Android tests retried a failed Add with its saved identifier.
A separate Chrome test retried failed Add and Delete requests and checked the confirmed count.
The Android replay client also submitted two Delete requests for the same identifier.
It checked both replies and verified that the data service returned NotFound after each request.

## Feature 37 browser startup

Todo now calls createApp with its view, initial route, delivery action, and transport selection.
The framework installs the browser host, registers Rust actions, negotiates the connection, and opens the view.
A separate browser application used default and custom transports in Chrome.
It recovered from a failed handshake and shared one startup operation between concurrent callers.
Closing the application removed the view and closed its custom transport.
The readable and minified runtime bundles both export createApp.
Todo still has browser storage imports. Its deployed entry still loads separate JavaScript modules.

## Feature 37 browser storage providers

The optional `browser-storage` feature in `foundation_db` supplies IndexedDB and localStorage.
Three Chromium tests pass for a standalone Rust consumer.
Both stores retain concurrent writes after two tabs reload.
Deleting one record preserves the other record.
The tests cover access denial, quota exhaustion, transaction abort, and empty memory storage.
The macOS database suite passes 255 tests.
Todo still uses the legacy browser callbacks. Issue #728 remains open until application tests verify independent pending changes.
The standalone consumer dependency check excludes the user interface runtime and the Cloudflare Worker crate.
Feature 37 scopes pending changes to the Todo server. Older browser records use the server at their original browser origin.

## Feature 37 browser pending records

The browser runtime installs the configured store during startup.
Todo selects IndexedDB and uses its server origin as the namespace.
Each pending Add or Delete has a separate record.
Startup validates the old localStorage map before it writes any records.
IndexedDB commits imported records and their receipts together. The old map remains available to older tabs.

The Linux database runner passes 535 tests across its configurations. Its package formatting check passes.
The browser runtime JavaScript suite passes 159 tests and skips one test.
Two Todo tests pass for shared connections and concurrent snapshots.

The macOS Chromium database suite passes four tests. The tests include transaction rollback and concurrent writes from two tabs.
The live mobile-peer test needs a separate server and remains disabled by default.
Two tabs submit different changes at the same time. Both changes survive reload and independent retries with their original identifiers.
Migration tests cover a corrupt source, a transaction abort, concurrent import, a late source write, and receipts after confirmation.
The lifecycle test boots all three providers from one cached binding module. It also retries after a failed boot.
The JavaScript loader suite passes 78 tests and skips 20. The eight loader-specific tests pass.

The native browser runtime passes 114 Rust tests in the `uat` profile. Two documentation examples are disabled.
The Todo release build produces the application bindings and all three WebAssembly modules.
The checked-in runtime bundles match the output of `ewe-wasm-bundle runtime --check`.
The tests use the working tree based on `b05f4a5a8`. The final macOS run includes documentation changes through `32379fa98`.

All changed Rust files pass the formatting check. The workspace check reports existing differences in 26 unchanged files.
Issue [#782](https://github.com/ewe-studios/ewe_platform/issues/782) tracks the loader restart fix.
Issue [#784](https://github.com/ewe-studios/ewe_platform/issues/784) tracks a module request that waits for HTTP response headers during Chromium navigation.

The native and WebAssembly Clippy checks finish successfully. Todo still reports existing warnings in its shared and theme code.

| macOS check | Command |
|---|---|
| Todo release modules | `examples/ui_todo/build-module.sh` |
| Runtime Rust tests | `cargo test --locked --offline --profile uat -p foundation_wasm_ui` |
| Todo integration tests | `cargo test --locked --offline --profile uat -p ui_todo --features browser-tests,mobile --no-fail-fast -- --test-threads=1` |
| Storage in Chromium | `mise exec -- target/uat/wasm-testbed bindgen backends/foundation_db/integration/browser --headless` |
| Runtime JavaScript tests | `node --test backends/foundation_wasm_ui/integration/test/*.test.js` |
| Loader JavaScript tests | `node --test backends/foundation_wasm/integration/test/*.test.js` |

The standalone storage test starts Chromium with popup windows enabled. The native Todo test sets this browser option itself.

The final default-server Todo run passes 14 tests on macOS and ignores one live mobile-peer test.
The two browser storage tests pass in 29.03 seconds. The server and host action test also passes.
The new test targets verify concurrent confirmation and migration separately. Issue #784 remains open for the independent HTTP stall.

The owner reports search styling defects on both mobile platforms and a gap under the iPhone entry sheet. Feature 23 contains the proposed revision.

Todo now declares search with the shared SearchInput control. Vocabulary version 13 adds this control.
The wire suite passes all 96 tests. The JavaScript runtime suite passes 160 tests and skips one.
Both mobile renderers are under test.

Issue #820 tracks pending additions that ignore search. Both Android Todo hosts now filter pending titles and restore them after clearing.
All three Rust mobile tests pass. The runtime suite passes all 80 tests.

### Android search verification

The Pixel emulator passes the search control test. The test checks editing, keyboard submission, clearing, restored values, and disabled controls.
Todo Server displays two tasks with an empty query. Search for “Review” displays the matching task. Clear restores both tasks.
The server test uses a local relay that rejects writes. Both original tasks remain on the shared server.

Compare the [light screen](features/23-native-design-and-themes/design/android-search-light.png), [open keyboard](features/23-native-design-and-themes/design/android-search-keyboard.png), and [large dark text](features/23-native-design-and-themes/design/android-search-dark-large.png).

### iPhone search and sheet verification

Both iPhone Todo hosts pass their search checks. The on-device test runs in light and dark appearances.
The large-text test checks that the keyboard leaves both sheet buttons visible.
The sheet reaches the physical bottom edge when the keyboard closes.
After the tests, the iPhone and Pixel show both original tasks from the server on port 8181.

Both Android Todo activities now select system bar icon colors from the current system appearance.
The Pixel shows dark status icons on the light surface and white icons on the dark surface.
The server host passes in [light appearance](features/23-native-design-and-themes/design/android-status-server-light.png) and [dark appearance](features/23-native-design-and-themes/design/android-status-server-dark.png).
The local host passes in [light appearance](features/23-native-design-and-themes/design/android-status-local-light.png) and [dark appearance](features/23-native-design-and-themes/design/android-status-local-dark.png).

### On-device Todo actions

Issue #821 connects the on-device Todo core to an in-process action service on both mobile platforms.
The local and network senders use the same display core factory.
Both local screens forward typed action results to the receiving view.
The Pixel emulator passed Add, Complete, filter, Reopen, and Delete in airplane mode.
The open count changed from zero to one after Add and returned to zero after Delete.
The deleted title disappeared from the device tree. The Pixel then returned to Todo Server and displayed both original tasks.
The iPhone 17e simulator passed the same workflow. Its test also verified that the Pending label cleared after Add.
All four Rust mobile tests passed. The new regression test checks the actual operations each platform receives.

## Feature 36. Mathalley

The owner approves Feature 36. Work starts on branch `work/69-mathalley` at `279a5fa2b`.
The reference commit is `11052a15411ed1534c2ba9e5f982fd7dc975ffaf`.

## Shared audio proposal

The owner approves the Feature 36 host sound session. The graphics agent owns implementation and playback checks.

### Mathalley integration checkpoint

The game runs on branch `work/69-mathalley` in `.worktrees/mathalley`.
Five Rust tests pass on macOS. A seeded run completes both games, three rounds, the tally, and restart.
The other tests check letterbox input, paused time, cues, volume, and independent sound sessions.

Chrome opens both games through the shared entry. A second client changes the count while the game is open.
Chrome retains the selected filter across two opens. Its independent sound output test passes.
The browser host copies a presented game pixel to its own texture. The Rust device lease exchanges red and blue.
The host reads the changed pixel from the same texture.

The iPhone 17 simulator presents the game twice and returns to the selected filter.
A second client adds a task while the iPhone displays the game. The server-backed test passes.
The iPhone drawable measures 1206 by 2241 pixels. Issue #722 tracks the old device limit of 2048 pixels.
The repair requests the adapter resolution limit and rejects unsupported surface sizes before configuration.

The Android application displays Train on the Arm emulator with the Vulkan graphics backend.
Two open and close cycles preserve the task and filter. The application also survives a background and foreground transition.
Browser, iPhone, and Android game captures are in the Feature 36 screenshots directory.

Chrome, iPhone, and Android each receive a task from a second client while Mathalley is open.
Each host shows both tasks when the user returns. The iPhone and Android tests use simulators.
Seed 13 selects two Train levels followed by Gumball. All three hosts display both scenes and receive answer input.
The iPhone and Android tests rotate the game. The rendered Gumball scene survives the change.
The screenshots directory contains the Train and Gumball scenes for each host.
The iPhone screenshots also include Gumball in landscape.
The iPhone Metal regression passes with a large drawable and rejects an unsupported resize.
All ten native graphics tests pass on macOS. Strict Clippy passes for the mobile and WebAssembly example builds.

Each native sound test compares seeded music with the same music plus the intro cue.
Both hosts preserve mute across a pause and resume. Closing the game releases only its own output.
Apple renders samples from the second view through its audio engine. Android advances playback through its audio track.
The browser uses Web Audio. Physical phone speakers and operating system interruption notifications still need a device review.

### Mathalley and offline Todo integration

The merged mobile hosts share the game command decoder and the local Todo service.
The signed iPhone server test opens the game, receives a peer update, and restores the filter and count.
The signed iPhone 17e passed both offline tests on commit `e114627ee`. Two game visits preserved the selected filter and Todo.
Train and Gumball passed the seeded input and rotation test. The captures show both scenes and the restored list.
The independent Apple audio test also passed. Physical playback and interruption tests remain open.

The Todo build now packages the Mathalley browser library with the other application resources.
Its JavaScript bindings remain private. The game requests its binary when the player opens its view.
The browser regression check uses the production bundle and records resource requests across two game visits.
The package task `todo:test-android-game` now runs the Android capture check.

Issue #834 blocks delivery of the Mathalley action. The old hosts reject the 14-byte string because they expect 13 bytes.
Rust now uses one command type for both encoding and classification.
The standalone regression accepts the real action and rejects malformed messages.
The signed iPhone 17e opens Mathalley, keeps the Todo subscription, and passes the independent sound test.
Chromium opens the game from the production bundle and returns to Todo. Android verification remains in progress.

The installed Android application opens the game title and returns to the Todo list on the dedicated emulator.
The captured title shows the five score markers and the play prompt. The seeded gameplay check remains open.
Issue #841 recorded the missing Android accessibility label. The native surface check now passes.

The seeded Android replay reached Train and Gumball. Rotation kept Gumball visible.
The former frame check then timed out because it sampled the side inset. Issue #843 tracks the correction.
The corrected frame check recognizes all four captured scenes and measures the landscape surface at 1477 by 540 pixels.
The device returned to Todo. A full replay with the corrected command remains in progress.

The integrated package passed six Mathalley tests and four mobile Todo tests after the fix for issue 840.

### Native pending records

Issue #728 replaces the native pending file adapter with the framework key-value store.
Each Todo server has its own SQLite file. Each pending request uses its original operation identifier as the key.
A transaction writes each imported record and its receipt together. The old JSON file remains available for recovery.
Four database tests passed. They cover rollback, concurrent connections, import receipts, and timestamps from the host clock.
Two native file tests and six Todo host tests passed. The Android and iPhone arm64 simulator release checks passed.
An Android 36 installation retained a failed addition after process restart. A retry confirmed the same item and count.
The same installation imported an old JSON file, retried its addition, and deleted the confirmed item.
Another process launch showed zero pending items. The old file kept its original bytes.
Headless Chromium passed the transaction abort, import receipt, and late-write checks against the packaged application.
Two browser tabs recovered independent failed requests after reload. Each confirmation removed only its own request.

### Confirmed Todo records

The server saves each submission, receipt, current value or deletion, and stream position in one record.
The maintenance command imports confirmed records and converts old backups.
All seven durable store tests pass. They cover restart, malformed content, cancellation, concurrent writes, encoding failure, and database errors.
All ten live channel tests and three maintenance command tests pass.
Three independent server processes used the same temporary database. The second process served the original item through the initial page and GetTodo.
The third process rejected a lookup after deletion. Retrying the original creation kept the tombstone at position two.

### Todo server construction and resource checks

The Todo action registry decodes view data through the framework. The game route uses its separate command decoder.
Three server module checks passed, including duplicate identifier rejection.
The relocated server served its page, bundle, browser binary, and initial view from an empty working directory.
Both live connection and snapshot race tests passed against the durable server.

The earlier package requested the site root when a proxy mounted it below a subdirectory.
[Issue 839](https://github.com/ewe-studios/ewe_platform/issues/839) records the three failed requests.

The relocation check moved the server, its public directory, and its SQLite database together.
Both launches served valid WebAssembly and returned the same saved record through the typed Todo service.
The separate data fixture returned its seeded record, rejected an unknown identifier, and had no initial view route.
The production executable rejected the removed `--data-only` flag. These checks cover issues 715 and 828.

### Android drawing surface accessibility

The Android drawing surface exposes its label to accessibility services.
On Android 36, the installed Todo app reported “Mathalley game” on its native surface after the first frame.

### Master integration

The combined branch includes master to `3dfce6c11` (41 commits).
Git reported 123 conflicts in manifests, lockfiles, the release workflow and one changelog.
All conflicts are resolved.
A crate that both sides versioned keeps the larger version. Every path requirement names that version.
The branch keeps its workspace dependency form and its moved directories.
The publish job keeps the branch's retry task and runs `publish_crates.py` first, so issue 468 stays fixed.
`sync_release_tree.py` from master names the template directory under `foundation_ui_project`.
The new `foundation_sandbox` crate, the agent RPC core and the ordered publisher arrive from master.
`sync_release_tree.py --check` passes on the merged tree.
No leftover conflict marker remains.

### Workspace check after the merge

`cargo check --locked --workspace --profile uat` passes.
The first run found one error outside the merge in `foundation_proxy`.
The crate named a `digest` re-export that sha2 0.11 removed.
The JWK builder now calls `as_slice` on each P-256 coordinate.
All `foundation_proxy` tests pass.
The 145 Python CI tests pass.
`publish_crates.py --dry-run` lists the publish order from the merged manifests.

## Shared Android library staging

Issue [837](https://github.com/ewe-studios/ewe_platform/issues/837) is fixed for the shared build provider.
The provider no longer passes an output directory to `cargo-ndk`.
It builds into an explicit target directory and copies `lib<library>.so` from each triple's release directory.
The other known library files are still removed from each destination.
A missing artifact returns an error that names its path.
Two new tests cover both ABI destinations and the missing artifact. The Todo task test follows the same shape.
Strict Clippy passes for the crate, and all 26 native task tests pass.
The real Android build now finishes. Both architectures receive `libui_todo.so` (22 MB and 21 MB) and `libfoundation_ui_native.so` (11.5 MB).

## Android client continuation compiles

Issue [879](https://github.com/ewe-studios/ewe_platform/issues/879) is fixed.
The Android graph builds `foundation_netio` without the `multi` feature, so the split extensions are not sendable there.
The old alias forced `Send` on every non-wasm target.
`ExchangeContinuation` now names the concrete split type. Its `Send` bound follows the selected extensions.
No in-tree caller of the alias exists besides the function that returns it.
`cargo check -p foundation_netio --target aarch64-linux-android` passes with the Android compiler.
The host build without the `multi` feature also passes; it failed before the change.
All netio test suites pass, with 1242 tests in the largest. Strict Clippy reports no warning.
The wasm check passes with the `std` and `wire-native` features.
The full `native:build-android --with-todo` run now finishes in 1 minute 24 seconds and stages both libraries.

## Phone-sized graphics surfaces

Issue [722](https://github.com/ewe-studios/ewe_platform/issues/722) is fixed.
The device asked for the 2048 texture limit in its configuration. A 1206 by 2241 phone surface then failed the check on the worker.
The device now asks for the adapter's own two-dimensional texture limit. A zero report uses the documented 2048 fallback.
Attach and resize check the extent before every configuration.
An unsupported extent returns `ExtentUnsupported`, which carries the width, height and limit.
The surface owner stays available, and the next valid configuration presents.
`GraphicsError` is unchanged; the new variant maps to `IncompatibleSurface`.
Five new tests pass, including a Metal attach, a rejected oversized resize and a later presentation on this Mac.

## On-device Apple module maps

Issue [811](https://github.com/ewe-studios/ewe_platform/issues/811) is already fixed by commit `3881e0553`, which is on master.
The application archive holds no `HeadersPath`, so `EweCoreFFI` supplies the only `include/module.modulemap`.
The generated `CounterFFI/module.modulemap` stays in its own directory, where `SWIFT_INCLUDE_PATHS` finds it.
A generated `CounterApp` built and launched on the iPhone 18 Pro simulator with Xcode 27.2 and the iOS 27.2 kit. It showed the counter and the Increment control.
The regression assertion already exists in `bin/ewe_ui/tests/mobile.py`.

Issues [719](https://github.com/ewe-studios/ewe_platform/issues/719) (native release versions) and [834](https://github.com/ewe-studios/ewe_platform/issues/834) (typed Mathalley command) were also fixed on master. All three issues are closed.
Issue [714](https://github.com/ewe-studios/ewe_platform/issues/714) stays open until the native renderer checks run.

## 2026-11-27 — Todo native core verification

Six Todo mobile integration tests pass on macOS with the `uat` profile and the `mobile` feature.
The tests check dialog dispatch and cancellation for the iPhone and Android configurations.
They also check list updates, frozen search results, and retry after restart.

Issue [714](https://github.com/ewe-studios/ewe_platform/issues/714) remains open.
Check list updates, filter state, dialogs, and notifications in Chrome and both installed mobile applications.
The separate one-minute block demonstration remains open.

## 2026-11-27 — Todo renderer verification

These checks cover the Todo list, filters, dialogs, and notifications before the countdown change.

- Chrome loads the packaged browser application. The server and browser action test passes with two tabs.
- It checks row changes, the selected Done filter, and the draft while the peer adds a row.
- It checks Add cancellation, delete confirmation, and the notification on the client that adds the row.
- The installed iPhone application keeps the Done filter and the typed draft while Chrome adds a row.
- It displays the completed row and removes it after the connection resumes. A local Add displays the confirmation.
- The installed Android application hides an open row under Done and keeps the Add dialog during the tested changes.
- Its independent check opens and cancels the Add dialog. It then adds, completes, reopens, and deletes a row.
- A local Add shows the row, one confirmed open item, and the **Todo added** notification.

The full peer test passes in 322 seconds with Chrome 157, an iPhone 17 simulator, and Android 16.
Each peer adds, completes, reopens, and deletes one row. The other two peers show each row change.
The test holds and fails one Add from each phone. Retrying confirms the original row.
The server, replay fixture, and Android package use the combined source at `b3fa90f7a`.
The iPhone runner directs the test to the installed Todo Server application on iOS 27.0.
The one-minute block check belongs to the separate countdown change.

Run the browser test with `cargo test --locked --profile uat -p ui_todo --features browser-tests --test todo_browser_tests`.
Follow the peer test setup in the [Todo example guide](../../../examples/ui_todo/README.md#verify-list-changes-from-a-browser-peer).

- [Chrome confirmation](features/32-portable-view-targets/screenshots/verified-chrome-confirmation.png)
- [iPhone confirmation](features/32-portable-view-targets/screenshots/verified-iphone-confirmation.png)
- [Android confirmation accessibility labels](features/32-portable-view-targets/screenshots/verified-android-confirmation.txt)

## Android Mathalley device initialization

The Android 16 Ranchu emulator exits when the graphics device names a Vulkan object.
The native host omits the Vulkan debug utility extension on this emulator and keeps validation.
The same Todo installation opens Mathalley, presents Train, and accepts an answer.
The score changes from zero to 100. Back returns to the same Todo list.
The application keeps its endpoint and application data during the update.
A second game visit shows a blank surface in the same process. Issue [1078](https://github.com/ewe-studios/ewe_platform/issues/1078) tracks this separate failure.

## Shared Android drawing window lifetime

The shared Android drawing view retires its window before it asks the graphics owner to release it.
Mathalley waits for release before it closes the dialog. The native owner keeps the graphics device for the next window.
A replacement can reuse the name of a retired window. A live duplicate still returns an error.
The native and graphics tests pass on macOS. The Compose framework test and Todo Debug package build for Android.
The Android 16 Ranchu emulator opens the title through the ordinary Todo launcher and keeps it visible.
The Todo list, application identifier, and data directory stay the same after the in-place update.
Both game visits in one process show a stable title, draw Train, and accept a correct answer.
Back restores the same Todo list after each visit. Android records no crash for that process.
Three Android framework tests pass on the same emulator.
The replacement test verifies a red frame on the new window and rejects the old frame callback.
The other tests verify two independent windows and a Vulkan device that the host owns.

## 2026-11-28 — Android emulator sound

The shared Android launcher enables sound by default.
Set `EWE_ANDROID_MUTE=1` or `EWE_ANDROID_AUDIO=0` to mute a new emulator.
Remove the unconditional mute flag from the Todo launcher so it follows the shared setting.

On the Android 36 ARM64 review device, the emulator output contains the Mathalley intro notes.
The game shows `SOUND OFF` after the mute tap. The captured signal drops about 40 decibels to the noise floor.
The host capture measures digital output. A physical speaker check remains open.
See [issue 1083](https://github.com/ewe-studios/ewe_platform/issues/1083).

## Chromium navigation completion

The browser driver waits for the load event for the session, frame, and document loader that Chromium identifies.
A fragment change completes on the command response. A failed navigation returns the browser's error.
A local service holds a script response in one tab while a second tab loads.
The previous driver reports success for the blocked tab. The fixed driver waits for that tab's timeout.
A replacement document in the same tab also leaves the requested load pending.
Chrome for Testing 157 passes all 40 browser driver tests on macOS.
Google Chrome 158 passes all three navigation regressions on macOS.
The Linux continuous integration image passes all 40 tests with browser tests enabled.
Run its browser tests one at a time on the emulated host.
[Issue 1143](https://github.com/ewe-studios/ewe_platform/issues/1143) records the driver defect.
[Issue 784](https://github.com/ewe-studios/ewe_platform/issues/784) tracks the separate Todo server header stall.

## 2026-11-28 — Android landscape replay

The patched local Todo app reaches Gumball in portrait and landscape on the Android 36 review emulator.
The replay finds the left edge of the landscape game at pixel 128 and calculates a tap inside answer 8.
Android stops the app during the input dispatch timeout. The score change remains unverified.
See [issue 843](https://github.com/ewe-studios/ewe_platform/issues/843) and [issue 1146](https://github.com/ewe-studios/ewe_platform/issues/1146).

## 2026-11-28 — Android failure banner

The Android host applies the status bar inset while it shows a live failure banner.
The Android 36 test moves the banner from y=0 to y=128, below the status bar.
After Retry, the normal Todo title uses its original bounds.
See [issue 849](https://github.com/ewe-studios/ewe_platform/issues/849).

## Native dedicated connections during replay

Android and iOS use the dedicated connection for an explicit dedicated mount after replay negotiation.
A dedicated connection resumes from its own stream cursor.
A keep-alive request retains a separate connection for each dedicated mount at the same endpoint.
The Android core suite passes 19 tests. The Swift host suite passes 25 tests.
Both suites reproduce the wrong connection selection before the fix.
[Issue 1062](https://github.com/ewe-studios/ewe_platform/issues/1062)

## 2026-11-28 — Android dialog Back

The Android 36 ARM64 emulator passes the isolated dialog Back test and all four tests in its class.
The full Android user interface test suite passes all ten tests.
The Back test checks one dismissal and the removal of the dialog. No source change is necessary.
See [issue 692](https://github.com/ewe-studios/ewe_platform/issues/692).

## 2026-11-28 — Android Todo replay input

The Android replay waits for editor focus and a visible keyboard before it enters a title.
The replay checks the full title in the focused editor before it submits.
On Android 36, the touchscreen keyboard and the updated input sequence both save full titles through Connect.
See [issue 737](https://github.com/ewe-studios/ewe_platform/issues/737).

## 2026-11-28 — Android landscape score

The replay passes on the same emulator at the issue's 1560 by 720 landscape size.
It finds the game at x=83 and taps answer 8 at (772, 572).
The score increases from 1000 to 1250, and the replay returns to Todos.
The test restores the original display size after the run.
Issue 1146 tracks the separate full-size focus timeout.

## Issue evidence and unsigned acceptance checks

[Issue 879](https://github.com/ewe-studios/ewe_platform/issues/879) is closed after the Android continuation build record.
[Issue 722](https://github.com/ewe-studios/ewe_platform/issues/722) is closed after the macOS Metal test passes attach, rejection, and recovery on one owner.
[Issue 837](https://github.com/ewe-studios/ewe_platform/issues/837) is closed.
The [native package preview](https://github.com/ewe-studios/ewe_platform/actions/runs/46060536936/job/140713453224) builds both target libraries with the shared provider.
It installs and launches both Todo applications, then passes the offline and server screen checks.
The [unsigned acceptance inventory](completion-audit.md#earlier-feature-12-14-and-16-checks) records the current checks and remaining evidence.

## Native search input fixture

The reference generator adds the search input to the native presentation fixture.
The Rust, Swift, and Kotlin packages use the same frame and expected snapshot.
The Rust reference suite passes 102 tests. The Swift fixture test and six Kotlin conformance tests pass.
[Issue 1158](https://github.com/ewe-studios/ewe_platform/issues/1158)

## 2026-11-28 — Android features 23 and 32

The isolated Android local fixture submits from the keyboard, completes a row, selects Done, and preserves a row after Cancel.
The server fixture confirms removal of the selected row. Its current record is empty.

TalkBack speech reaches the host output.
The recordings identify Add, the selected All filter, the unchecked Complete box, the checked Reopen box, and Delete.
Direct touch exploration reaches Delete on the same screen. These results use recorded speech.

The countdown test uses 130 percent text size. Back keeps the pause in effect.
The accessibility tree hides the background controls while the modal is open.
An independent client adds a Todo during the pause. The Android app shows it behind the modal.
A restart preserves the pause. Input returns after 67.82 seconds, including polling.
The countdown check uses the rendered frame and accessibility tree.

## Bounded legacy Todo records

The browser checks the encoded size of the old Todo record before it sends that record to WebAssembly (Wasm).
The default limit is one mebibyte. The browser store accepts an override.
An oversized record reports an error and stays in local storage.
The native file provider already checks the file size and reads through a bounded reader.
[Issue 726](https://github.com/ewe-studios/ewe_platform/issues/726)

## Feature 37 native and browser checks

The native storage test binary from `9042cc69d` passes all seven cases again.
The native record provider, Todo records, and mobile test sources match the combined branch.
The concurrent core test retains both keys after two independent failures.
Each retry removes only its own pending key.
The Chromium application test repeats this sequence across two tabs.
The WebAssembly (Wasm) storage test runs against two separate browser consumers. All five cases pass.
[Issue 728](https://github.com/ewe-studios/ewe_platform/issues/728)

Both iPhone simulator suites pass with the Todo package from `8a76496d9`.
The ordinary data service test receives the fixture item `Buy milk` and the typed missing-record error.
A separate XCTest opens the installed icon and verifies its SHA-256 hash.
Android instrumentation streams the same seeded item and checks the missing-record error.
A separate Android instrumentation test verifies the installed icon.
Both platforms use the `todo_data_fixture` example under `examples/ui_todo/tests/fixtures`.

The Chromium browser test suites pass six enabled cases at `d23a07603`.
The browser and iPhone completed synchronized changes through the replay fixture.
The Android peer task used a separate path for title input. Its first-character wait expired.
[Issue 1163](https://github.com/ewe-studios/ewe_platform/issues/1163)

The package builds with `cargo build --locked -p ui_todo --profile uat` and the `--release` setting.
The development check moves the executable and `public/ui_todo` directory together.
The release check moves only the executable.
Run `node examples/ui_todo/tests/mounted_package.mjs <binary> <chromium>` for either package.
For the override, add `static/v2 /api/` after the browser path.
Commands and devices use scratch stores.

Run `cargo test --locked --profile uat -p ui_todo --features browser-tests` for the browser checks.
The three targets are `browser_pending`, `browser_resources`, and `todo_browser_tests`.
Set `PRIMAL_TEST_CHROMIUM_BIN` to Chromium and use one test thread.
The separate live shared-count case needs three connected hosts.

## 2026-11-28 — Native socket action recovery

Android and iOS wait for an action reply with the same stream identifier and sequence number.
A connection failure or timeout returns control to the pending operation.
The view loader waits for fresh connection capabilities, which include the stream identifier.

An Android proxy drops the first Add action before it reaches the server.
The pending row shows Try again. The connection banner offers Retry.
The proxy holds the new capabilities for 10.49 seconds. Banner Retry completes after the proxy releases them.
Row Try again saves one confirmed Todo. The isolated database contains one matching record.

The iPhone simulator repeats the dropped Add with the native socket.
Reconnect waits while the proxy holds its capabilities for 4.45 seconds.
Row Try again removes the pending status and confirms one Todo. The isolated database contains one matching record.
The simulator user interface test passes.

The Android core and user interface suites pass 19 and 6 tests. The Swift suite passes 29 tests on macOS.
The native channel tests cover rejected, missing, late, mismatched, and cancelled replies.
The Android shared channel test also restores two streams with separate capability replies.
See [issue 727](https://github.com/ewe-studios/ewe_platform/issues/727) and [issue 1148](https://github.com/ewe-studios/ewe_platform/issues/1148).

## Focused feature gates

The retired application programming interface (API) compile-fail test passes.
The nested build reports three unused dependency patches.
The TypeScript wire reader passes 12 fixture tests. FlatBuffers compiler 25.9.23 confirms the generated files match.
Seven runtime lowering tests and three component behaviour matrix tests pass.
The continuous integration (CI) planner selects all six requested packages after the database version repair.
This check tests plan generation. The operating-system runs remain separate.

The Android peer test now uses the editor focus and full-title check used by the regular Android task.
Android and Chrome complete the held Add, failed reply, retry, confirmation, Complete, Reopen, and Delete.
Chrome sees the same identifier after retry. The Android capture records pending and retry states.
The synchronized test with the iPhone simulator remains in progress.
[Issue 1163](https://github.com/ewe-studios/ewe_platform/issues/1163)

The locked metadata check passes for the full workspace and eleven standalone manifests.
The six-package continuous integration plan succeeds.
[Issue 1164](https://github.com/ewe-studios/ewe_platform/issues/1164)

## Apple Todo simulator checks

The iPhone simulator runs iOS 27 with Xcode 27.2 build 27B52.
Todo On Device passes five tests. Todo Server passes six tests.
The runs include server and local changes, list filters, and the large entry and search controls.
The tests skip the optional theme and peer setups when their environment values are absent.

The VoiceOver service speaks Add, selected Open, Complete, selected Done, selected Reopen, and the Todo title.
The Actions menu speaks Delete from the Todo row.
The automated double tap does not open the confirmation. Confirmation activation still needs a physical iPhone check.

The pause test passes. VoiceOver speaks the pause title, the remaining seconds, and Input resumed.
The test opens the pause with a direct tap before it enables VoiceOver.
Its sampled focus stays in the modal while it is open.

The resource build separates layout validation, page generation, and publication.
All six staging tests and both runtime tests pass.
Clippy passes with warnings denied for `foundation_resources` with `browser-package,server` and all targets.
The rebuilt development Todo passes the mounted Chromium check again.

## Feature 37 three-host verification

The synchronized test passes with Chrome, the iOS 27 simulator, and the Android 16 emulator.
Each client adds, completes, reopens, and deletes one Todo.
The other clients see each mutation. The peer filter and draft keep their state.
Both native apps show a pending addition and then a retry after the proxy returns an error.
Retry confirms the same operation. Chrome applies the change after its live feed resumes.

The replay server uses the mounted package from `8a76496d9` and the reactor fix in `64f5f4fb7`.
The Rust Chromium checks include the navigation fix in `474404fc2`.
The Android peer helper uses the verified source in `142966ed7`.
The Apple application uses the scratch TodoServer build. The Android emulator uses installed Todo Server 0.1.0.
The separate socket tests cover the native transport changes in `e6004d9a8`.
The reported mobile results use a simulator and an emulator.

Build the fixtures with `cargo build --locked --profile uat -p ui_todo --examples`.
Start `node examples/ui_todo/tests/mobile-list-peer.mjs` from the repository root.
Set `EWE_TODO_PEER_ADB` to the Android Debug Bridge executable and select the emulator with `EWE_TODO_PEER_ANDROID_SERIAL`.
Use the printed server and driver addresses as the two XCTest runner variables.
Set `TEST_RUNNER_EWE_TODO_PEER_ANDROID=1`.
Run the TodoServer scheme with `testBrowserPeerUpdatesRowsWithoutReplacingFilterOrDraft`.
See the [list check](../../../examples/ui_todo/README.md#verify-list-changes-from-a-browser-peer).

The browser and native pending and retry screenshots remain in the [Feature 32 captures](features/32-portable-view-targets/feature.md).
The [acceptance ledger](completion-audit.md#feature-37-acceptance-ledger) records all twelve checks.

## Apple renderer focused checks

The Swift host applies a known text row after it reports an unknown node in the same frame.
The same frame supplies server capabilities. The action core receives those bytes once.
The focused test passes on macOS with Xcode 27.2 and the local framework archive.
The test uses the current renderer and host source files. The test fixture stays in the scratch checkout.

## Native release preview prerequisites

The first preview builds both Android Todo application variants and the native Apple library.
The Apple job stops at Maven dependency validation. The Android job stops at browser binding generation before installation.
The workflow installs the locked Protocol Buffers and WebAssembly binding commands.
The Maven checker accepts managed external versions and requires the exact candidate version on both Ewe dependencies.
The branch preview tests version 0.1.2. The shared branch still selects version 0.1.1 for public mobile packages.
The [second preview](https://github.com/ewe-studios/ewe_platform/actions/runs/46060536936) runs both checks.

## 2026-11-28 — Android full-resolution landscape replay

The replay waits for the game dialog after the first landscape frame.
It captures the round result before it restores the original rotation.
Two runs at 2400 by 1080 reach Round 1 Complete with three hearts and return to Todos.
Android reports no additional Application Not Responding (ANR) exit.
Three baseline captures also show a successful landscape answer when the replay waits long enough to capture the result.
The Todo task test passes.
See [issue 1146](https://github.com/ewe-studios/ewe_platform/issues/1146).

## Scoped operating-system plan

The local Apple and Android toolchain checks pass.
The Apple check uses Xcode 27.2. The Android check confirms the locked Java, Gradle, Kotlin and Android tools.
The package plan selects 14 Linux packages, 13 macOS packages and 11 Windows packages.
The repository limits active jobs to eight on Linux and two each on macOS and Windows.
The nested lockfile check passes with registry access.
The [scoped hosted run](https://github.com/ewe-studios/ewe_platform/actions/runs/46063284113) uses revision `89fde9934`.
That revision includes the Todo role-warning and Vulkan graphics fixes.

The physical iPhone check for VoiceOver Delete and countdown speech remains open.
[Issue 1168](https://github.com/ewe-studios/ewe_platform/issues/1168)

Two unused WebAssembly time reexports are removed.
The time serialization implementations stay in their existing modules.
The locked `foundation_compact` WebAssembly check with `serde` reports no warnings.
[Issue 472](https://github.com/ewe-studios/ewe_platform/issues/472)

## 2026-11-28 — Vulkan aggregate device features

The device lease validator reads promoted feature fields from the Vulkan 1.1, 1.2, and 1.3 aggregate records.
It accepts the aggregate chain with all required fields and rejects a missing required field.
Both focused tests pass on the Android 36 Arm emulator and the Linux AMD64 continuous integration image.
These tests exercise the device creation records without creating a device.
See [issue 691](https://github.com/ewe-studios/ewe_platform/issues/691).

## Unknown behaviour on Kotlin

The Android renderer reports the original unknown numeric identifier and unknown custom name.
The public frame test verifies both reports, the retained node, and the following text update.
The test fails with UNKNOWN before the fix and passes with 999 after it.
The Kotlin core suite passes 20 tests.
[Issue 1171](https://github.com/ewe-studios/ewe_platform/issues/1171)

## Todo server role warnings

The server and maintenance binaries build in the acceptance profile with no compiler warnings.
The mobile-only library builds with no compiler warnings.
The WebAssembly (Wasm) client builds with warnings denied in its release profile.
Run the builds with the `server`, `mobile`, or `web` feature for the corresponding target.

The action target passes all fourteen tests with both roles active.
The backup target passes all three tests.
The moved development package passes the Chromium mount and client action checks again.
[Issue 789](https://github.com/ewe-studios/ewe_platform/issues/789)

## 2026-11-28 — Graphics worker and browser verification

The Linux AMD64 integration process exits with status zero on two default-concurrency runs.
Each run passes 14 tests and skips three adapter tests.
A separate run enables the adapter tests and passes all 17 tests.
The shutdown test waits for the owner to release its provider before the test exits.
[Issue 696](https://github.com/ewe-studios/ewe_platform/issues/696)

The graphics library and the browser test build for WebAssembly (Wasm).
Google Chrome 158 completes the graphics test on the Apple Metal 3 adapter.
The shared service finishes an accepted canvas request before shutdown returns.
The next canvas request fails while the browser host stays open.
The three pixel samples match red, blue, and blue.
[Issue 700](https://github.com/ewe-studios/ewe_platform/issues/700)

Strict Clippy passes on Linux AMD64 for all graphics targets.
The lease tests name the adapter options and device descriptor types in their default values.
[Issue 701](https://github.com/ewe-studios/ewe_platform/issues/701)

## Release and fixture follow-up checks

The external Cargo target fixture uses a temporary package and separate migration files.
It reports `migrations: group is missing migration number 2` on the current branch.
Set `CARGO_TARGET_DIR` outside the checkout and run the `embed_migrations_rejects_a_gap` macro test.
The fixture repair first appears in `067b4523e`. [Issue 712](https://github.com/ewe-studios/ewe_platform/issues/712)

The wire constructors initialize the generated request and reply fields directly.
The strict library check passes. The wire integration target passes all 96 tests.
[Issue 846](https://github.com/ewe-studios/ewe_platform/issues/846)

The retired failure limiter and its recording method are absent.
The active state signer returns `StateError::MissingEnv` for a missing clock or random number generator.
The missing-services test passes in the runtime integration target.
[Issue 619](https://github.com/ewe-studios/ewe_platform/issues/619)

The Android build proof uses the existing Kotlin pin alongside the Android Gradle Plugin (AGP).
The pinned Gradle check compiles Kotlin with AGP 9.5.1 and Android platform 36.
The application archive, manifest, and signature checks pass.
Gradle reports no compatibility warning for `Configuration.setVisible`.
[Issue 615](https://github.com/ewe-studios/ewe_platform/issues/615)

### Fresh iPhone simulator launch

Two newly signed scratch app identities use the same installed Todo server build.
The debugger-paused launch command returns after 3.23 seconds.
Its capture shows the launch screen title while the process waits for the debugger.
The normal launch command returns after 0.58 seconds.
Its later capture shows the full Todo view. SpringBoard records scene readiness.
Neither capture run shows the earlier timeout in the filtered launch service logs.
A physical iPhone is unavailable for this repeat. [Issue 831](https://github.com/ewe-studios/ewe_platform/issues/831)

- [Debugger-paused launch](features/23-native-design-and-themes/design/ios-first-install-paused.png)
- [Normal launch](features/23-native-design-and-themes/design/ios-first-install-ready.png)

### Todo server idleness after a peer closes

A fresh Chrome starter completes one Refresh against the scratch Todo server and exits.
Before the fix, the process consumes 9.17 to 23.67 central processing unit (CPU) seconds per 12-second interval.
After the fix, it consumes 0.02 to 0.03 CPU seconds per interval.
The socket regression fails before the fix. All eight connection tests pass after the fix.

A read that reaches the end of the peer input closes the handler.
A blank line leaves the handler ready to check the next buffered request.
The public reader retains its previous return values.

Six clients repeat the response check over 48 reused connections.
All 4,800 script responses have status 200 and contain 769,431 bytes.
The largest header wait is 188.949 milliseconds.
The scratch server uses a separate Todo store. [Issue 673](https://github.com/ewe-studios/ewe_platform/issues/673)

## 2026-11-28 — Browser verification instructions

The package guides now point to the current browser frame and behaviour specifications.
The browser guide runs the retained row and column checks and links to the old parity record.
The JavaScript browser and component suites pass 175 tests. One legacy fixture stays excluded.
[Issue 1176](https://github.com/ewe-studios/ewe_platform/issues/1176)

## 2026-11-28 — Linux native bridge verification

Strict Clippy passes for all targets of the default native package on Linux AMD64.
The default integration suite passes all 11 tests and exits with status zero.
The graphics crate also passes its Linux WebAssembly build check.
[Issue 713](https://github.com/ewe-studios/ewe_platform/issues/713)

## Native preview keyboard and replay checks

The hosted candidate stage builds and verifies both starters.
The full preview then reports two application test failures.
The iPhone test cannot find the expected space key label on Xcode 26.6.
With the test repair, Xcode 27.2 passes search and entry in both appearances and all three theme capture paths.
[Issue 1179](https://github.com/ewe-studios/ewe_platform/issues/1179)

The installed Android test checks successful repeated deletion. The task expected an old refusal result.
The scratch emulator reports success after both deletion attempts and both missing-record checks.
[Issue 1181](https://github.com/ewe-studios/ewe_platform/issues/1181)
The [application test preview](https://github.com/ewe-studios/ewe_platform/actions/runs/46067419598) uses revision `8ce2352b9` with both repairs.
The [revision coverage ledger](completion-audit.md#revision-coverage-after-the-scoped-run) tracks package evidence after the operating-system run's source commit.

## 2026-11-28 — Standalone browser runtime

The embedded browser runtime loads as one module.
The connection module exports the same connection manager as the standalone runtime.
The generated regular and minified bundles match.
The JavaScript suites pass 176 tests and skip one legacy fixture.
The WebAssembly testbed passes both integration tests, including the isolated staged runtime.
[Issue 1177](https://github.com/ewe-studios/ewe_platform/issues/1177)

## 2026-11-28 — Search input guide

The search input example imports the template macro and supplies a query and host action name.
The runtime guide passes 12 documentation tests. Two existing examples stay excluded.
[Issue 1182](https://github.com/ewe-studios/ewe_platform/issues/1182)

## 2026-11-28 — Package examples and parity audit

The wire writer, vocabulary, standalone text update, and custom protocol examples run.
The renamed reactive fixture builds. The renamed action fixture builds for native and WebAssembly.
The generated wire bindings match. The TypeScript wire reader passes all 12 fixtures.
The wire suite passes 92 tests with default features disabled. Its WebAssembly build check passes in the same configuration.
Both WebAssembly crypto host probes pass.
The runtime guide passes 12 runnable examples and retains two existing exclusions.
The audit lists the package gates for features 01 through 13, 17, 20, and 27 through 31.
The global time source guard reports two agent shutdown calls. The clock parameter guard passes.
[Issue 1180](https://github.com/ewe-studios/ewe_platform/issues/1180)

## macOS audit Android toolchain sample

The scoped run passes its plan job. Its separate macOS build job stops before the Android sample compiles.
Gradle reports different SDK paths from the runner and the pinned configuration.
The workflow clears the deprecated SDK variable for the sample.
The shell check confirms that the pinned path reaches the sample command.
The hosted macOS sample builds and verifies its archive. [Sample job](https://github.com/ewe-studios/ewe_platform/actions/runs/46088801494/job/140804585088) [Issue 1185](https://github.com/ewe-studios/ewe_platform/issues/1185)

## Strict Todo lint check

The strict Todo check passes for the server and both nested WebAssembly builds.
It uses `cargo clippy --locked --profile uat -p ui_todo --lib --bins --no-deps -j1 -- -D warnings`.
The server action suite passes 14 tests. The native client suite passes seven tests.
Chromium passes three tests for countdown expiry, imported records, and pending changes across tabs.
The browser suite takes 72.81 seconds.

The browser transport now documents the errors from its three fallible entry points.
The Todo changes keep the serialized request and the same state transitions.
[Todo lint issue](https://github.com/ewe-studios/ewe_platform/issues/1175)
[Transport documentation issue](https://github.com/ewe-studios/ewe_platform/issues/1183)

## 2026-11-28 — Simulator graphics extent and device ownership

The iPhone simulator passes all three Metal graphics tests.
The owned surface test rejects the oversized extent with the public surface error.
The next valid resize presents. Readback finds both expected colors.
The handoff tests use the original Metal queue and texture and check host refusal.
The Android 36 Arm emulator passes both owned surface tests and the borrowed Vulkan test.
[Issue 1186](https://github.com/ewe-studios/ewe_platform/issues/1186)

## 2026-11-28 — Mobile, release, and graphics audit

The audit maps features 15, 19, 21 through 26, and 32 through 36 to their evidence.
It records device tests, public package checks, and the available local package results.
The Android lending guide describes the accepted Vulkan aggregate records.
[Issue 1188](https://github.com/ewe-studios/ewe_platform/issues/1188)

## 2026-11-28 — Scoped source formatting

The formatter updates 23 changed Specification 69 source and test files.
The staged Rust files match the formatter output byte for byte.
The workspace format check reports 21 remaining files outside this scope.
[Issue 1184](https://github.com/ewe-studios/ewe_platform/issues/1184)

## 2026-11-28 — Strict Foundation UI package lint

Strict Clippy passes for all default wire, runtime, and browser UI targets on macOS.
It also passes for the wire reference target and the browser UI tasks and build hook.
The live channel suite passes ten tests. The vocabulary suite passes three tests.
The reference integration suite passes 102 tests. Its portable target fixture still matches the saved bytes.
[Issue 1187](https://github.com/ewe-studios/ewe_platform/issues/1187)

## Android template build variants

The current generator creates a fresh composed on-device Android counter.
Gradle builds its debug and release application packages in both task orders.
Each build uses a local 0.1.2 publication compiled from the current Android library sources.
The package check uses the x86-64 Android target.

The check compares each staged shared library with the corresponding Cargo output.
It compares the executable section in each application package with that staged library.
Both orders produce the same result for each build type.
The debug and release executable sections differ.

| Build type | Executable section hash |
| --- | --- |
| Debug | `5ad697a2b4694be1b0acbe227900da95ddb7997d158ee614548b7416ee800db4` |
| Release | `50c7358bfc6acf2bc72c771f474f30118aa26506ac84a693a013aed71fad1e86` |

Both native provider tests pass. The tests cover the legacy directory and a failed rebuild.
The legacy test checks all four supported Android processor targets.
The failed rebuild test confirms that both previously staged variants remain available.
[Android variant issue](https://github.com/ewe-studios/ewe_platform/issues/800)

### Final acceptance review

The [remaining closure gates](completion-audit.md#earlier-closure-gates-28-november-2026) account for all 36 features.
Issue 1190 tracks the served Todo web-only page action. The existing shared and remote actions pass.
The native wire suite passes 19 writer tests. The native writer removes both `HtmlMorph` and `ScriptNode`.
The focused Swift host suite passes six renderer tests. It uses a local Mac archive and excludes the unrelated Todo bridge.
The new test checks the next row after an unknown node and one exact capabilities callback.
Both native behaviour matrix checks and the Python test pass. The browser suite passes 176 tests with one recorded legacy skip.
The integration test module declaration removes the Node warning in issue 1191.

## Todo browser page action

The packaged Chromium page handles `host:scroll_to_top` on the Todo title.
The test moves the page down 300 pixels and presses Space.
The viewport returns to zero. The title keeps focus. The action sends no request.
The same test selects the Done filter with no request.
The existing browser server and host action suite also passes.

All seven native host tests pass. The first frame contains no web script or scroll binding.
The native filter stays local. The strict Todo Clippy check passes.
[Page action issue](https://github.com/ewe-studios/ewe_platform/issues/1190)

### Workspace formatter and time-source guard

The pinned workspace formatter passes at `d735d249a`. The formatter changes 23 Rust files.
The CI package passes 40 tests. The task package passes 19 tests.
Issue 1189 is closed. The clock-parameter guard reports no violations.
Issue 1180 remains open for the Linux `foundation_core` build recipe.

## Native package platform test prerequisites

The scoped Windows shard passes its graphics test. The native task build fails while it opens the staged project templates.
The embedded path now uses the platform path join. The local packager suite passes 10 tests. The native task integration suite passes 29 tests.
The next Windows run verifies the original path from Cargo's output directory. [Issue 1193](https://github.com/ewe-studios/ewe_platform/issues/1193)

The macOS Todo package test needs the locked WebAssembly binding tool.
The workflow uses the planner's package names to select the tool setup.
The Windows Todo shard also installs the WebAssembly target.
The local plan selects the correct shards. The local setup exports wasm-bindgen 0.2.130.
The next hosted run verifies the selected setup. [Issue 1195](https://github.com/ewe-studios/ewe_platform/issues/1195)

## Release archive cycle check

The pinned Rust 1.98.0 workspace cycle check passes.
The macro crate uses a path-only database dependency in its migration tests.
The normalized macro archive omits that development dependency.
The locked migration fixture passes its expected gap rejection.
[Publication cycle issue](https://github.com/ewe-studios/ewe_platform/issues/1196)

## Browser package source root

The Chromium package fixture reproduces the generated source failure with a symlinked Cargo target.
The package resolves the generated directory once and copies each resolved file after its boundary check.
The fixed fixture publishes the companion module and rejects a nested source link outside its source directory.
The published output stays byte-identical after the rejected build.
[Issue 1197](https://github.com/ewe-studios/ewe_platform/issues/1197)

## Hosted native candidate archive

The Apple preview passes both starter builds and both iPhone Todo application suites on Xcode 26.6.
The uploaded candidate contains the unsigned 0.1.2 archives for source revision `8ce2352b9`.
Both archive digests match the downloaded build record.
The Android preview runner remains queued.
[Verified candidate artifact](https://github.com/ewe-studios/ewe_platform/actions/runs/46067419598/artifacts/15234251065)

## Native release source alignment

The installed application generator passes all eight tests.
A generated mobile project uses one native Git tag for the native core and resource provider.
A mixed browser target selects that same source for browser packaging.
The web-only path keeps its existing registry requirement.

The scratch Git consumer locks one resource package for the native and mixed browser roles.
The lock checks retain the expected feature sets.
The public release still requires the approved version and source, the protected environment, and published inputs.
[Release prerequisites](features/19-native-package-releases/release-prerequisites.md)

## Windows Todo compatibility preview

The Windows preview uses the product candidate `ec8819205`.
Its test-only commit `63c937cee` selects the normal Windows package recipes.
The planner selects Todo, the native task, the project generator and vectors.
Two Windows shards can run at once. The product candidate remains isolated until the Windows evidence is available.
[Windows compatibility preview](https://github.com/ewe-studios/ewe_platform/actions/runs/46074778509)

### Windows storage compatibility

The first Windows Todo build stops in the libSQL 0.6 dependency stack. The native system crate uses a Unix path API.
The [Windows compatibility preview](https://github.com/ewe-studios/ewe_platform/actions/runs/46074778509) tests source `ec8819205` for issue 1194.
The source selects libSQL 0.10.0 for all workspace consumers and keeps the Todo local feature.
On macOS, 14 Todo actions, 15 SQLite virtual file system tests, and 24 vector tests pass.
The new Todo server reopens a test database from the old package. The initial response contains the original completed item.
The database crate also passes its default build check and strict lint for both libSQL feature sets.
The Windows Todo and vector packages stop before their tests. The compiler cannot read the generated `libsql-ffi` bindings path.
The path has a Windows verbatim drive prefix. Issue 1205 tracks the failure.
The Todo reopen test with a Unicode file name remains pending.

Issue 519 tracks the separate JSON file-state store. The old Windows suite passes the plain-key compare-and-set test.
The namespaced test fails. A name with a slash becomes a file name with a colon.
The full database package remains excluded on Windows. A proposed recipe selects four local libSQL test files.
The planner schedules that recipe. All 14 selected tests pass on macOS.
The [next Windows run](https://github.com/ewe-studios/ewe_platform/actions/runs/46080239956) tests the partial recipe at preview commit `47cfbf6f4`.
The standard Windows job finds no generated binding file. It stops before the four test targets run.
Three compiler controls read a present binding with ordinary, native verbatim, and mixed paths.
Ordinary Cargo passes the Unicode reopen test from a new short-path checkout.
The test drops both handles before reopening the database. It confirms the import receipt and deletion.
The package executor keeps the discovered checkout path for Windows child processes.
The standard recipe passes all 14 local libSQL tests with the 0.10 candidate. The executor regression also passes.
Git Bash and PowerShell controls create the file at ordinary short and deep paths.
The short verbatim path reports success without a file. The deep verbatim path fails with a missing path error.
Todo and vector tests still need a run with the corrected executor.
Issue 519 records the excluded full database suite. The partial recipe still needs the matching product dependency graph.
[Windows differential run](https://github.com/ewe-studios/ewe_platform/actions/runs/46086332741/job/140804306826)

### Physical phone handoff

The Feature 23 handoff gives the signed scratch install and both first-launch paths.
Feature 32 gives the VoiceOver speech and focus checks. Feature 36 gives the physical sound and interruption checks.
The results still need physical devices.

## Windows generated wire fixture checkout

The Windows test output differs from the generator only in line endings.
The new Git attributes preserve line feed for the generated vocabulary and the native snapshot text.
The automatic CRLF checkout check reproduces the old change and preserves all four tested files after the fix.
The byte comparisons and binary wire fixtures stay the same.
[Issue 1202](https://github.com/ewe-studios/ewe_platform/issues/1202)

## Canonical Swift release manifest

The Windows native task test builds its templates and runs the release tests.
Two checkouts can return different manifest line endings for one checksum commit.
Read the manifest blob from the selected Git revision.
Check the original archive checksum and the manifest from both checkout modes.

The forced checkout regression reproduces the failure on macOS.
The native integration suite passes all 29 tests with the fix.
The hosted Windows native task suite passes all 29 tests.
The checksum regression passes in both checkout modes.
[Windows native shard](https://github.com/ewe-studios/ewe_platform/actions/runs/46080239956/job/140785098550) · [Issue 1204](https://github.com/ewe-studios/ewe_platform/issues/1204)

## Native package preview follow-up

The unsigned 0.1.2 preview at `8ce2352b9` passes on Apple and Android.
The Android task builds both architectures, runs both Todo apps, and checks the repeated delete result.
The Apple job builds both starters against the local candidate archives.
The source predates the latest generated template and native library staging fixes.
[Hosted preview](https://github.com/ewe-studios/ewe_platform/actions/runs/46067419598) · [Android assertion](https://github.com/ewe-studios/ewe_platform/issues/1181)

The current preview at `4e4a50b9d` includes the template source and Android build type staging fixes.
This source differs from `957736c46` only in the nine package version references.
All eight local generator integration tests pass.
The hosted preview and both generated Android archive build orders pass.
The approved publication waits for the protected environment and release credentials.
[Exact version proposal](features/19-native-package-releases/release-prerequisites.md#verified-012-proposal)
[Current preview](https://github.com/ewe-studios/ewe_platform/actions/runs/46079128868)

The Windows precursor builds the embedded project templates and runs 29 native task tests.
The Swift manifest assertion fails before the canonical checkout fix.
The separate project crate links on Windows and defines zero tests.
Its generated project assertions run in the command-line application crate.
[Native shard](https://github.com/ewe-studios/ewe_platform/actions/runs/46074778509/job/140763397493) · [Project shard](https://github.com/ewe-studios/ewe_platform/actions/runs/46074778509/job/140763397530)

## UI component Linux test lint

The Linux package job stops at 14 strict Clippy diagnostics in two integration tests.
Keep the existing assertions and test cases.
Run the existing Linux strict lint and test commands before delivery.
[Issue 1208](https://github.com/ewe-studios/ewe_platform/issues/1208)

The Linux AMD64 build passes the exact strict Clippy gate.
All 56 integration tests pass. Two existing documentation tests stay ignored.

## Resource build hook Linux test lint

Extract the fixture setup from the existing Cargo build hook test.
The exact Linux AMD64 strict Clippy commands pass with both server feature sets.
The feature sets are `mobile-launch,server` and `browser-package,server`.
The Cargo hook suite passes both tests with each server feature set.
It checks directory changes, rejected inputs, recovery, and both external consumer profiles.
[Issue 1209](https://github.com/ewe-studios/ewe_platform/issues/1209)

### Browser WebSocket end of stream

The native client keeps the frame decoder across socket reads.
The decoder resumes partial headers, masks, and payloads after a timeout or a would-block error.
A raw close reports end of stream. A received Close frame retains its status and reason.
The first browser replay confirms the raw close after a valid handshake.
The focused Rust tests cover partial bytes, empty reads, and complete close frames.
[Issue 1212](https://github.com/ewe-studios/ewe_platform/issues/1212)

## Windows project template names

The generated application test fails to find embedded templates on Windows.
The candidate uses slash names for template selection and keeps each original data key.
All 12 packager tests pass on macOS. The eight application tests and strict packager Clippy pass.
The Windows fixture checks backslash names, carriage return and line feed, and invalid entries.
[Issue 1211](https://github.com/ewe-studios/ewe_platform/issues/1211) · [Windows candidate run](https://github.com/ewe-studios/ewe_platform/actions/runs/46086332741)

The separate packager test checks generated file paths with native path components.
Its expected file lists and workspace member are the same.
All 12 packager tests pass with the fixture correction on macOS.
The hosted Windows suite passes all 12 tests. The plan enables its normal recipe.
[Issue 527](https://github.com/ewe-studios/ewe_platform/issues/527)

## Windows browser test fixtures

The portable browser run finds a diagnostic path format mismatch.
The connection fixture now reads the full upgrade header and joins the endpoint thread.
The raw socket close and idle timeout tests pass with the WebSocket client repair.
All 20 default browser tests and strict Clippy pass on macOS.
The hosted Windows default recipe passes all 19 tests without an endpoint panic.
[Browser test job](https://github.com/ewe-studios/ewe_platform/actions/runs/46090234572/job/140813003067) · [Fixture issue](https://github.com/ewe-studios/ewe_platform/issues/1210) · [Socket close issue](https://github.com/ewe-studios/ewe_platform/issues/1212)

### Native WebSocket server shutdown

The real nonblocking socket test reproduces a server poll after peer end of stream.
The server now retires the connection after raw end of stream.
It still parks on a would-block or timeout result. A received Close frame still drains the task.
The 176 focused WebSocket tests pass with both socket paths.
[Issue 1214](https://github.com/ewe-studios/ewe_platform/issues/1214)

### NetIO redirect policy lint

The NetIO package requires strict Clippy for its default and QUIC feature sets.
Both commands and the default build check pass on macOS.
The macOS default suite passes 1,340 tests.
The Linux recipe passes both strict lint checks. It passes 1,338 default tests and 1,501 QUIC tests.
Each of these suites records two existing ignored documentation tests.
The lint exception applies only to the four independent options in `RedirectConfig`.
[Issue 1213](https://github.com/ewe-studios/ewe_platform/issues/1213)

## Scoped host follow-ups

The baseline package jobs finish. The coverage record lists tests that ran and gates that stopped first.
The current Linux and macOS run selects only the remaining recipes.
The current Windows run covers the database, HTTP client, and generated application.
[Coverage record](completion-audit.md#completed-baseline-and-scoped-follow-up)

## Remaining issue review

The dated completion ledger checks current issue states against the feature criteria.
It records the remaining hosted tests, physical checks, release access, and historical decisions.
The original workspace dependency warning command passes without warnings.
[Completion ledger](completion-audit.md#historical-closure-ledger-28-november-2026) · [Issue 596](https://github.com/ewe-studios/ewe_platform/issues/596)

## Windows HTTP and project generator proof

Hosted Windows runs 82 portable HTTP tests in each of the default and `multi,quic` recipes.
Both runs pass with zero ignored tests from the selected suites.
The plan enables these two recipes. HTTP serving and its integration fixtures require Unix.
The dependency build reports the existing NetIO warnings in issue 489.
[HTTP shard](https://github.com/ewe-studios/ewe_platform/actions/runs/46086332741/job/140804306861) · [Issue 489](https://github.com/ewe-studios/ewe_platform/issues/489)

The Windows generator shard passes all eight application tests.
The matching source renders the templates with the same byte lookup keys.
The Windows packager and browser fixtures pass their separate recipes.
[Generator shard](https://github.com/ewe-studios/ewe_platform/actions/runs/46086332741/job/140804306868) · [Issue 1211](https://github.com/ewe-studios/ewe_platform/issues/1211)

## Application prepare command help

The prepare help lists Android and iPhone and describes the release profile.
The build help lists web and its offline option.
The legacy prepare command for web still returns the native target error.
All nine application tests pass. Strict Clippy passes for all application targets.
The composition test keeps every file assertion and extracts its iPhone checks.
[Help issue 1207](https://github.com/ewe-studios/ewe_platform/issues/1207) · [Test lint issue 1215](https://github.com/ewe-studios/ewe_platform/issues/1215)

## Application operations manuals

The command manuals cover generated builds, Todo tasks, native packages, and the browser runtime release.
The native publication manual records the organization signing secret and the repository fingerprint variable.
Declare the Android game check in the Todo manifest. Verify help and the three required options.
[Operations manuals](../../../bin/ewe_ui/docs/README.md) · [Issue 1216](https://github.com/ewe-studios/ewe_platform/issues/1216)

## Windows package path verification

The hosted packager recipe passes all 12 tests with zero ignored tests.
The three generator tests cover static files, a standalone package, and a workspace member.
The plan runs this package on Windows with its default recipe.
[Packager job](https://github.com/ewe-studios/ewe_platform/actions/runs/46090234572/job/140813003158) · [Issue 527](https://github.com/ewe-studios/ewe_platform/issues/527)

### Portable Windows browser gate

The package plan selects the portable browser default recipe on Windows.
The hosted test runs 19 checks, including both streamed upgrade cases.
A separate Chrome run passes all three navigation checks after the transport repair.
The local HTTP server fixture requires Unix. Issue 531 tracks the remaining server scope.
[Windows browser proof](https://github.com/ewe-studios/ewe_platform/actions/runs/46090234572/job/140813003067) · [Portable gate](https://github.com/ewe-studios/ewe_platform/issues/1203)

## Native release workflow identity

The protected native job creates a registrar GitHub App token before signing and a fresh token before publication.
Each token requests Contents write for the current repository. Token creation failure stops the job.
The updated release source needs a preview and owner approval. The protected environment and public checks remain pending.
[Release prerequisites](features/19-native-package-releases/release-prerequisites.md#release-prerequisites-for-the-updated-workflow)

## Native release preview with App tokens

The exact 0.1.2 preview revision changes only the native release workflow.
The manual preview passes the candidate and Android example jobs. The downloaded unsigned archives match the manifest digests.
The environment has both Central secrets and requires review by `influx6`.
A separate branch merges master and keeps version 0.1.2. See the integrated preview below.
The initial public signing key lookups fail. The release start record below gives the verified retrieval.
[Preview run](https://github.com/ewe-studios/ewe_platform/actions/runs/46099351076) · [Release prerequisites](features/19-native-package-releases/release-prerequisites.md#updated-012-preview)

## Integrated native release preview

The separate integration at `b00b5e70c` passes the macOS and Android preview jobs.
The unsigned 0.1.2 candidate identifies that revision. The two downloaded archives match their recorded digests.
GitHub skips publication and the public checks in the preview. The release start record below gives the later owner approval.
[Integrated preview](https://github.com/ewe-studios/ewe_platform/actions/runs/46106592555) · [Release prerequisites](features/19-native-package-releases/release-prerequisites.md#integration-with-master)

## Approved native release starts

The Ubuntu keyserver returns the public signing certificate to a fresh keyring.
The owner approves the verified integration commit for 0.1.2. The release tag points to that exact commit.
The tag run starts the candidate checks. The publication job waits for their results and the required reviewer.
[Tag run](https://github.com/ewe-studios/ewe_platform/actions/runs/46121293056) · [Release start record](features/19-native-package-releases/release-prerequisites.md#approved-012-release-start)

## Tagged native validation retry

The first tag attempt fails the Android plugin resolution and the iPhone simulator destination checks.
The exact source passes both checks in the earlier unsigned preview.
The failed-job retry uses the same release tag. Publication still needs a successful prerequisite run and reviewer approval.
[Attempt 2](https://github.com/ewe-studios/ewe_platform/actions/runs/46121293056/attempts/2) · [Release retry evidence](features/19-native-package-releases/release-prerequisites.md#tagged-validation-retry)

## Native release approval gate

The tag attempt passes both prerequisite jobs. Both unsigned archive digests match the downloaded files.
GitHub waits for the `native-ui-release` reviewer. Signing, publication, and the public checks follow that approval.
[Release approval gate](features/19-native-package-releases/release-prerequisites.md#release-approval-gate)

## Acceptance reconciliation

The owner accepts the extra Feature 12 commits and the additional Feature 16 source edits.
All required behavior and test coverage still apply.
The acceptance ledger inventories the 42 historical documentation cases and identifies the event and platform checks that remain.
[Acceptance reconciliation](completion-audit.md#acceptance-reconciliation-28-november-2026)


### Native action state and behavior regression checks on 2026-11-28

The browser frame suite passes 28 tests. Two focused behavior checks fail when the test run disables cleanup and reverses reporting.
The Swift package passes nine selected iPhone simulator tests. The Kotlin host passes both selected behavior tests.

The action tests cover fresh attached state, an empty sibling attachment, and a later live frame after a nil immediate reply.
The behavior tests cover sibling isolation, removal, remount, unknown identities, and the valid operation after those identities.

[Feature 14 action state check](features/14-native-ios-renderer/feature.md#action-state-regression-check)
[Feature 16 behavior checks](features/16-behaviour-matrix/feature.md#behaviour-dispatch-regression-checks)

### libSQL 0.10 storage verification

Commit `e21414550` pins the workspace to one libSQL version, 0.10.0.
The locked user acceptance test (UAT) profile passes 13 libSQL tests on macOS.
The tests cover key-value data, state, batches, and documents.
The hosted Windows run selects the same four suites with only the libSQL feature.
The preview commit changes only the test workflow.

[Hosted Windows storage run](https://github.com/ewe-studios/ewe_platform/actions/runs/46144926975)
[Todo server platform plan](features/37-todo-server-build-and-state/feature.md#windows-storage-and-server-completion)

### Windows dependency checkout

The first Windows jobs stop during the Git checkout for the pinned Durable Streams dependency.
The retry uses a short Cargo home. It passes all 13 libSQL tests with zero ignored tests.
The tests use the locked dependency graph and the UAT profile on Windows Server 2025.

[Checkout issue](https://github.com/ewe-studios/ewe_platform/issues/1268)
[Passing libSQL job](https://github.com/ewe-studios/ewe_platform/actions/runs/46146043319/job/140982229052)

### Windows file-store tests

The locked UAT run passes 44 tests across the six file-store and caller targets.
The new checks cover portable identifiers and legacy records.
The atomic update test checks that the record directory has no temporary files after writes.
The package plan restores the normal Windows database recipes.
On macOS, 43 tests pass before the atomic test reports a full temporary volume.
The same atomic test passes with a temporary directory on the build volume.

[Windows file-store job](https://github.com/ewe-studios/ewe_platform/actions/runs/46147156038/job/140985627441)

### Windows Todo server restart

The normal Todo server starts on a free loopback port on Windows.
The test submits one Todo through the public action service and reads it through the Todo service.
It stops the server, starts it on the same Unicode database path, and reads the saved record again.
The same test passes on macOS.

[Windows Todo process job](https://github.com/ewe-studios/ewe_platform/actions/runs/46147156038/job/140985627669)

### Nested workspace locks

The hosted plan stops when Cargo rejects the first stale nested lock file.
The local lock check passes all 37 tracked nested files after the repair.
The hosted retry checks the database, HTTP, and Todo packages.
The retry also checks the pinned tools on the hosted operating systems.

[Lock issue](https://github.com/ewe-studios/ewe_platform/issues/1275)
[Hosted retry](https://github.com/ewe-studios/ewe_platform/actions/runs/46149350659)

### Todo request-arrival logging

The native Todo server uses the shared HTTP request logger.
The terminal record contains the request method, path, and client address when available.
The Todo configuration omits query values, headers, and bodies.
The focused middleware suite passes four tests, including the enabled and disabled query settings.
The isolated Todo terminal smoke test remains in progress.

[Request logger issue 1084](https://github.com/ewe-studios/ewe_platform/issues/1084)

### Native package draft recovery

The protected release job signs the approved 0.1.2 candidate.
GitHub creates the draft, but the tag-based release lookup returns 404.
The job stops before it uploads an asset or requests a Central deployment.
The recovery change adds a draft lookup and a guarded dispatch for the same signed candidate.
Public publication and consumer checks remain open.

[Draft recovery](features/19-native-package-releases/feature.md#resume-the-approved-012-draft)

### Hosted database and Linux package reruns

The database runs at source revision `fb52b6178` pass all nine recipes.
Each of the Linux and macOS suites passes 268 default, 297 libSQL, and 268 testing cases.
The Windows suite passes 256 default, 275 libSQL, and 256 testing cases.
None of those recipes ignores a test.
[Linux and macOS](https://github.com/ewe-studios/ewe_platform/actions/runs/46153479222) · [Windows](https://github.com/ewe-studios/ewe_platform/actions/runs/46152582208)

Five of the six Linux baseline package reruns pass at `0b81fc978`.
The Todo restart test fails on the source before the bootstrap fix.
The current Linux HTTP and Todo run uses master revision `2568886b0`.
[Baseline replay](https://github.com/ewe-studios/ewe_platform/actions/runs/46150406097) · [Current run](https://github.com/ewe-studios/ewe_platform/actions/runs/46159917683)

### Current Linux HTTP and local Todo checks

At `2568886b0`, the delayed HTTP body test passes on macOS and in the Linux container.
Both runs use the locked user acceptance test profile. Each run passes one test with zero ignores.
The macOS Todo process target passes two tests with zero ignores.
It checks safe request logging and a saved record after restart.
The hosted Plan fails before the Linux HTTP and Todo jobs.
The new sandbox demo uses a stale lock for the local database crate.
A scratch metadata check regenerates a one-line change from version 0.0.11 to 0.0.13.
[Hosted Plan failure](https://github.com/ewe-studios/ewe_platform/actions/runs/46159917683/job/141024735362)

### Physical VoiceOver scope for the current closeout

That review defers the physical iPhone VoiceOver checks for Features 23 and 32. The final delivery removes them.
The open issue retains Delete activation, countdown speech, and focus for later verification.
The earlier accessibility criteria and simulator results still apply to their stated scope.
The iPhone launch, Todo Server, and Metal checks pass.
The Samsung graphics, rotation, and audio checks pass.
The owner hears Mathalley on both phones.
[iPhone Server](https://github.com/ewe-studios/ewe_platform/commit/d449584a6) · [iPhone launch](https://github.com/ewe-studios/ewe_platform/commit/98c4ec2b2) · [iPhone Metal](https://github.com/ewe-studios/ewe_platform/commit/823a77789) · [Samsung](https://github.com/ewe-studios/ewe_platform/commit/6f647a125)
[Open VoiceOver issue](https://github.com/ewe-studios/ewe_platform/issues/1168)

### Obsolete historical examples

The old Valtron expansion predates the root context and its environment. Remove the expansion sketch from the macro documentation.
The WireGuard entry-point snippet uses an undefined peer and handle. Remove that snippet.
Keep the remaining historical examples under review. The obsolete snippets do not become scenario files.
[Historical example inventory](completion-audit.md#feature-12-ignored-cases)


### Feature 12 native scenario replay on 2026-11-29

The replay uses scenario source revision `e30f535f7` on macOS.
The type identifier suite passes six tests.
The Valtron macro suite passes 11 tests. The timeout guard suite passes two tests.
The serial clock fixture and the Chromium served-page fixture each pass one test.
The container macro suite passes three live Redis tests. Docker records four container starts and removals.
The context argument fixture passes one test with an unavailable socket.
The WireGuard configuration fixture passes one test, and the proxy macro suite passes 13 tests.
The code-first service returns the expected greeting from a local server.
The typed message fixture passes on Linux in the continuous integration (CI) image.

### Feature 12 WebAssembly scenario replay on 2026-11-29

The embedded JavaScript host discovers and passes the exported WebAssembly sample.
The wrapper calls the original test body before it reports the result.
The Core WebAssembly suite passes all 48 cases, including the Valtron pool check.
The separate Deno host suite passes all 43 cases, with zero ignored tests.
The local Worker returns a successful response and emits the expected console trace.
A separate native process emits the expected trace to standard output.
Thirty-eight of the 42 historical scenarios pass. Two obsolete examples have approved removals.
Issues 1289 and 1290 blocked two scenarios in this run.
[Feature 12 scenario map](features/12-legacy-wire-retirement/example-scenarios.md)

### Sandbox demo lock integration

The sandbox demo lock now selects database crate version `0.0.13`.
The lockfile check passes on the focused fix branch.
The hosted retry runs the HTTP and Todo packages.
[Hosted retry](https://github.com/ewe-studios/ewe_platform/actions/runs/46166268661)

### Public starter task ownership

The native framework registers both public starter tasks in its release task set.
The Todo runner uses the same handlers for its existing starter names.
The starter fixture supplies the expected controls and the Todo server settings.
The Todo action fixture stays with the application and runs in its own process.
The development native crate moves to version `0.1.3` for the shared Rust interfaces.
The native integration suite passes 35 tests, including manifest-free Android dispatch with a process double.
The Todo task suite passes two tests, including both aliases.
One existing native documentation test remains ignored.
The repository and application runner registry checks each pass one test.
The built native and Todo runners each list their two starter commands once.
A separate replay confirms that the seed fixture changes a live count frame.
The Android starter passes with signed Maven files for version `0.1.2`.
The emulator passes with a 600-second boot limit after the first boot times out.
The Apple starter passes with the Swift source at `8f8a11572` and its signed binary archive.
Both live runs start without the Todo task manifest. Both check the count after Refresh and remove their device.
Clippy reports no warnings for the native and Todo task crates.
The extra public-only Apple replay resolves version `0.1.2`.
The replay stops before the app build while Xcode fetches nested tooling submodules.
[Swift package checkout issue 1306](https://github.com/ewe-studios/ewe_platform/issues/1306)
[Starter task issue 1303](https://github.com/ewe-studios/ewe_platform/issues/1303)


## Platform test host verification

The default platform test passes without Docker or Chromium access.
The Docker test reads the expected response from the exact named container.
A shorter container name fails before the test body.
The Chromium test opens a page and checks a document change made by JavaScript.
A failed Chromium launch stops the test before its body.
On macOS, 18 session tests pass in the default run. All four host tests pass in separate runs.
[Case 32](features/12-legacy-wire-retirement/example-scenarios.md) · [Issue 1289](https://github.com/ewe-studios/ewe_platform/issues/1289)

### Resolve workspace asset paths

Both asset derives use the workspace root that Cargo selects.
The tests check paths through directories without a manifest and preserve crate-relative paths.
A separate fixture checks explicit membership and a package that the workspace excludes.
The four asset tests pass on macOS with the `uat` profile.
[Workspace asset issue 1290](https://github.com/ewe-studios/ewe_platform/issues/1290)

### Complete Feature 12 scenario verification

The combined branch passes four asset tests and 18 default platform session tests on macOS.
Four separate runs pass the live Docker and Chromium checks and the host failure checks.
The scenario map records 40 verified cases and two obsolete cases that the owner approves for removal.
[Feature 12 scenario map](features/12-legacy-wire-retirement/example-scenarios.md)

### Current browser, wire and Apple binding checks

The WebAssembly runtime suite passes 184 tests. The component binding suite passes 15 tests.
Both suites report zero skips after the legacy module fixture is built.
The TypeScript wire suite passes 12 tests. The schema drift check uses FlatBuffers 25.9.23 and passes.
Both behavior matrix platform checks pass. The matrix checker unit test passes.
The Apple binding drift check and the Apple toolchain check pass with Xcode 27.2.
The current continuous integration planner selects both requested packages.
The pinned workspace format check passes after the formatter updates 33 source files.
[Formatting change](https://github.com/ewe-studios/ewe_platform/commit/e8c3b599e)
The Android host suites pass all 27 tests with the pinned Android software development kit (SDK).
The Rust lowering test rejects an unregistered behavior name on the selected node.
The browser and native tests check a different boundary. They report unknown identities after receiving a frame.
[Rust lowering regression](https://github.com/ewe-studios/ewe_platform/commit/3536d1778)
The WebAssembly Cargo check and the reverse dependency query pass.
The Xcode Swift toolchain passes all 32 macOS package tests with the signed 0.1.2 binary.
The local mount test records no additional connection.
The reference wire suite passes all 102 tests.
The Rust wire, runtime, and component suites pass. Clippy passes for all three and for the reference wire build.
Cargo reports unused local patches during the nested runtime compile-fail run. [Issue 1329](https://github.com/ewe-studios/ewe_platform/issues/1329)
The runtime and component suites retain four ignored documentation fragments. The corresponding integration tests pass.

| Documentation fragment | Passing integration test |
|---|---|
| Select one branch | `either_builds_only_the_selected_children_and_preserves_their_bindings` |
| Connect a Rust application to a server | `local_services_and_remote_capabilities_share_one_client` |
| Field event bindings | `field_binding_input_and_blur_drive_state` |
| Separator markup | `separator_is_pure_accessible_markup` |

The live browser command passes 17 browser smoke tests and three Todo browser tests.
The Todo browser suite leaves one case for the separate browser and native peer run.
[Shared count verification](#feature-32-portable-view-targets)

### Verify the diagnostic workspaces

Production Clippy, the normal build, and the local test loop pass for all 12 Feature 12 packages without warnings.
The runtime integration suite passes 83 tests. The macro integration suite passes 56 tests.
The retired application programming interface (API) fixture also passes in its published package layout.
The diagnostic runs retain the original snapshots and report no unused workspace patches.
The fixture driver rejects a wrong test name and reports a missing fixture. Both cases leave no scratch directory.
Stable Cargo packages all three test owners. Each archive includes its original fixtures and launcher.
The driver passes Clippy on macOS and compiles for the Windows GNU target.
[Diagnostic workspace change](https://github.com/ewe-studios/ewe_platform/commit/9670a461e) · [Issue 1329](https://github.com/ewe-studios/ewe_platform/issues/1329)

The updated browser commands run 199 tests together. The separate runs pass 184 runtime and 15 component tests.
The browser checks report zero skips. The schema drift check passes, and the TypeScript wire suite passes 12 tests.
The pinned Android host command passes. The full Xcode Swift host suite passes 32 macOS tests.
[Verification command issue 1332](https://github.com/ewe-studios/ewe_platform/issues/1332)

### Native release checks

The first current candidate run builds the Apple framework and both Android libraries.
It stops at staging because the published pin and the crate version differ.
The developer package uses 0.1.5 for the local candidate. The normal generator keeps 0.1.2 for both starters.
A temporary Maven repository contains all three 0.1.5 packages. Their dependencies use the same coordinates.
The local Apple verifier reads the signed 0.1.2 artifact. It passes 30 Swift tests and builds the simulator starter.
The public verifier checks both published tags. It resolves 0.1.2 and builds the generic device and simulator starters.
The historical device build reports an iPad orientation diagnostic. [iPad orientation issue 1341](https://github.com/ewe-studios/ewe_platform/issues/1341)
The historical signed-source build reports that there is no App Intents metadata to extract.
Xcode 27.2 builds the current package-only starter without warnings after its target disables unused extraction.
A control build with extraction enabled restores the warning and produces the same application property list.
The full Todo checkout builds the app and its user interface test bundle without scheduling extraction for either target.
Both bundles retain their identifiers, executables, launch screen values, and device families.
The app retains its display name.
[Xcode issue 1337](https://github.com/ewe-studios/ewe_platform/issues/1337)
The current Android Release compile and host tests pass without the former Kotlin warnings.
[Native candidate issue 1333](https://github.com/ewe-studios/ewe_platform/issues/1333) · [Kotlin warning issue 1334](https://github.com/ewe-studios/ewe_platform/issues/1334)

The release tag check accepts 0.1.5 and rejects 0.1.2 with the current split configuration.
The same check accepts 0.1.2 and rejects 0.1.5 with an older configuration.
The published native and Swift tags for 0.1.2 match the two revisions in its signed record.
The public check jobs use the signed artifact ID from the publication job. The workflow linter passes.
The Android device task test uses 0.1.5 from the signed record with a 0.1.2 checkout pin.
The local Maven task produces all three 0.1.2 modules. Its device task test keeps this version.
[Public device check issue 1335](https://github.com/ewe-studios/ewe_platform/issues/1335)

The unsigned 0.1.5 candidate at local revision `74d042bd` builds both archives.
The candidate record matches both archive digests and the three 0.1.5 Maven coordinates.
The separate Swift manifest uses the candidate archive address and digest.
The package passes 32 Swift tests. Its simulator starter and Android debug application build.
This replay archives the earlier starter settings. Its Swift build retains the extractor warning.
The current target correction passes the control build comparison above.

The focused rotation replay waits for a nonempty landscape game and checks the displayed image.
It samples 104 red pixels for Gumball and 317 cream pixels for the tally.
The test saves the paired captures, returns to Todo, and restores portrait.
The earlier failure remains in the audit for its original revision. [Rotation issue 1339](https://github.com/ewe-studios/ewe_platform/issues/1339)

The corrected TodoOnDevice scheme passes five simulator tests including rotation and two game returns.
The theme capture case remains opt-in. The tagged two-application run supplies the separate TodoServer result.
[Rotation correction](https://github.com/ewe-studios/ewe_platform/commit/915756880)

The current frame and behavior probes pass 37 browser tests, 20 native writer tests, and nine lowering tests.
The two Python checks also pass, including the command error for an unbound native dialog behavior.
The default app probe captures two actual EWF1 frames and shows value 5 in its mounted span.
The macro package keeps all historical executable scenarios. Its documentation replay passes one test and ignores four later fragments.
[Current probes](https://github.com/ewe-studios/ewe_platform/commit/1b541d6a9) · [Runnable macro scenarios](https://github.com/ewe-studios/ewe_platform/commit/bf37295f3)

The current browser suite passes 203 JavaScript tests without skips.
The direct runtime suite passes 188 tests. The additional tests cover live frame routing and shared scroll lock.
The strict native default and release task Clippy runs pass.
The signed artifact selection and local release version changes land together.
[Native release change](https://github.com/ewe-studios/ewe_platform/commit/6fbe90945)

### Verify the two iPhone app stores

Xcode 27.2 runs `testAddTaskToFreshServerStore` and `testOrdinaryDataService` on the iPhone 17 simulator.
Both tests pass against fresh loopback services and the verified resource handoff.
The final server frame includes `Server integration task` and excludes `Device-only task`.
The separate TodoOnDevice run supplies the local application proof.
The follow-up runs those two tests and `testIndependentGameSoundOnAppleOutput` on iOS 27.0.
All three tests pass. The fresh build emits no compiler warnings.
The final frame still includes the server task and excludes the local task.
[TodoServer warning issue 1355](https://github.com/ewe-studios/ewe_platform/issues/1355)

### Complete the Apple renderer review

The reviewer checks all nine Feature 14 stories against the renderer tests and the two Todo application runs.
The Xcode 27.2 TodoServer build passes without compiler warnings at `2f0a26288`.
The audit records the completed Feature 12, 14, and 16 review gates.
[Apple renderer review](features/14-native-ios-renderer/feature.md#reviewer-story-check) · [Current audit](completion-audit.md#current-signoff-against-sections-8-and-9)

## Native release 0.1.2 publication

The protected recovery publishes the approved 0.1.2 candidate.
Public downloads match eight Maven files and three GitHub release files from the signed candidate.
The Swift package tag points to the approved package revision.
Both hosted starter jobs stop during tool setup.
The public verification workflow provides a separate run for these checks.
[Public release](https://github.com/ewe-studios/ewe_platform/releases/tag/native-ui-v0.1.2) · [Recovery run](https://github.com/ewe-studios/ewe_platform/actions/runs/46159654050) · [Starter issue](https://github.com/ewe-studios/ewe_platform/issues/1297)

## Todo server route registration

The Todo server registers its routes through the shared application router.
The Linux server build and nine tests pass after browser preparation with the pinned WebAssembly binding tool.
The hosted Android example run remains open.
[Todo route registration issue](https://github.com/ewe-studios/ewe_platform/issues/1718)
