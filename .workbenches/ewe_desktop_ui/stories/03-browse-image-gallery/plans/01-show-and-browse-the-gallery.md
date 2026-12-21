# Plan: Show and browse the gallery

Implement the [Gallery feature](../features/01-show-and-browse-the-gallery.md) in the [Gallery example](../STORY.md).
The [service discussion](../research/02-collection-service-and-cursors.md) records the decisions behind this plan.

The owner approved the documentation and design with “Get it done, consider it approved”.
The owner then approved starting the implementation with “once you are done, commit and get to work, i am not around, so work autonomously”.

## Glossary

| Term | Meaning |
| --- | --- |
| Application service | Code that coordinates a use case and delegates domain rules to the model. |
| Cursor | An opaque bookmark for a location in one ordered list revision. |
| Entity tag (ETag) | A Hypertext Transfer Protocol (HTTP) validator for a snapshot version. |
| Origin | An image's source group, Server or Local. In browser storage, origin means the site that owns the storage. |
| Snapshot | The complete ordered set of current Server references, with identities, versions, and retrieval locations. |
| WebAssembly (Wasm) | A format that lets compiled code run in the browser. |

## Design and package

[Interactive design preview](../design/gallery.html)

![Desktop gallery with the main image, arrows, and thumbnail row](../design/gallery.png)

[Desktop dark](../design/gallery-desktop-dark.png) · [Mobile light](../design/gallery-mobile-light.png) · [Mobile dark](../design/gallery-mobile-dark.png) · [Offline message](../design/gallery-offline.png) · [New images message](../design/gallery-new-images.png) · [Empty gallery](../design/gallery-empty.png) · [Slide in progress](../design/gallery-slide.png)

Use one large current image between Previous and Next, with one row of faded thumbnails below.
Next slides the incoming image from the right. Previous slides it from the left.
Clip each slide to the main image bounds. Keep the arrows and thumbnails in place.
Disable and fade the unavailable arrow at each end. Disable both for a single image.
Use a labelled, translucent cloud or folder badge at the bottom right of each image.
Keep the ring and crescent compact and equal in size at the top right.
Use the three approved ring states and the crescent outline from the [design discussion](../research/02-collection-service-and-cursors.md#questions-and-answers-qa).
Use the same light and dark theme for the controls and the badge backgrounds.
Provide exactly the File actions **Add Images…** and **Add Folder…**.

Put the shared application in `backends/foundation_ui_native/examples/ui_gallery`, package `ui_gallery`, with `backends/foundation_ui_native/examples/ui_todo` as the package precedent.
Use the same model, services, and view actions in all hosts. Add native adapters at the host entry points.
Use the existing local application and remote service transport paths.
In local mode, the host creates the shared view. In remote mode, the service supplies the shared rendered view and Server references.
In both modes, the Gallery View Service, private references, and file access stay on the device.
The view service supplies host-local resources for private images. Keep private paths and bytes out of requests and uploads.

## Required browser implementation

Apply the [Foundation reuse review](../../../checks/05-placement/check.md#foundation-reuse-review). Keep the approved design and user scenarios unchanged.
The earlier browser runs describe observed behavior. They do not prove delivery through the shared renderer.

| Current gap | Required change | Proof |
| --- | --- | --- |
| `tests/browser/startup.mjs` launches Chromium and sends protocol commands. | Use `foundation_browser::web::launch`, `Page` and the shared file chooser. Extend the browser library for request observations. | Verify startup, private import, reopen and absence of uploads in both modes. |
| `web/serve.mjs` starts a second server. | Use `ServerStub` for fixtures. Use Foundation Rust routes for application delivery. Register the real view and runtime assets. | Start each mode without a Node.js server. Check the initial document, a full frame and a named update. |
| `web/app.js` builds and updates controls. | Define one Rust `RenderPlatform` view with `html!` and named actions. Use `foundation_wasm_ui` locally and `foundation_ui_http` for server delivery. | Verify the same controls, selection and actions in each mode. Check private image data stays on the device. |
| Browser file, storage and image operations live in Gallery scripts. | Keep Gallery policy in Rust. Extend shared Wasm bindings and the JavaScript runtime for browser operations. Reuse `foundation_db` storage contracts. | Verify database rollback, reopen, file permission loss, missing images and cache cleanup. |
| Motion and readiness checks inspect the page directly. | Extend `foundation_inspect` for named image readiness, bounds and motion measurements. Use `foundation_browser` to collect observations and screenshots. | Capture before, during and after movement. Confirm reduced motion separately. |

Use [Greeting's Rust route](../../../../../backends/foundation_ui_native/tests/acceptance/greeting/app/server.rs) and [Hello's web driver](../../../../../backends/foundation_ui_native/tests/acceptance/hello/infra/drivers/web.rs) as references.
Use the shared tools bundle for inspection. Verify that the production bundle works without measurement code.
Remove each duplicate path after the shared implementation passes its corresponding checks. Preserve the original evidence for comparison.

## Proposed native and browser SQLite switch

The [shared Rust SQLite plan](01-show-and-browse-the-gallery-rusqlite.md) covers the next storage change.
See the [storage diagram and screen comparisons](../design/sqlite-storage.md).
The previous Turso decision below describes the existing release.

## Approved browser storage change

The owner approves the Turso browser storage change on 13 December 2026.
The owner approves the shared JavaScript binding and selects the [Turso browser example](https://github.com/tursodatabase/turso/blob/main/examples/javascript/database-wasm-vite/index.html) as the reference.
This change keeps the controls and screen layouts unchanged.
Use the existing [light](../design/gallery.png), [dark](../design/gallery-desktop-dark.png), and [empty](../design/gallery-empty.png) captures for comparison.

```mermaid
flowchart LR
    A[Gallery Rust repository] --> B[foundation_db QueryStore]
    B --> C[Turso browser package]
    C --> D[Private storage for this site]
```

The local and server views use the same database on the device.

1. Add a browser implementation of `QueryStore` to `foundation_db`. Keep the native Turso build separate.
2. Bind directly to [Turso for browsers](https://www.npmjs.com/package/@tursodatabase/database-wasm) through the shared WebAssembly bindings.
3. Pin [Turso 0.8.4](https://github.com/tursodatabase/turso/releases/tag/v0.8.4) and verify the package checksum. Serve the package assets locally without Node.js.
4. Use `connect("ewe-gallery.sqlite3")` on the same site. Report storage errors without switching to memory.
5. Keep browser handles on their owning thread. Return typed results to Rust callers.
6. Bind parameters, stream query rows, and preserve integer, binary, text, real and null values.
7. Use `batch(statements, "immediate")` for each transaction. Confirm rollback when a statement fails.
8. Preserve existing data. Test an earlier Gallery database copy before changing its storage location or format.
9. Replace Gallery's `BrowserSql`, database messages, SQLite worker and SQLite download with the shared adapter.
10. Keep file permissions and cached image bytes separate from database rows.

Set `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp` on the Gallery document.
These headers enable the shared memory that the Turso browser worker uses.
Use Rust for server logic and WebAssembly for local application logic.
JavaScript and package artifacts are available for the shared browser runtime and Turso.
Keep the Gallery application logic, fixtures, and tests in Rust.

Use Rust and `foundation_browser` for acceptance. Keep script evaluation out of the Gallery tests.
In both modes, import an image, select it, change the theme and close the browser.
Reopen the same test profile and site. Check the selection, order, theme and local image access.
Force a transaction failure and verify that no partial update survives a restart.
Check private data stays on the device. Run the 48 Gallery scenarios in each mode.
Use a separate test pointer and verify that the active application keeps focus.
Keep automated builds headless.

## Services and data

```mermaid
flowchart LR
    Host[Desktop, web, iOS, or Android host] --> View[GalleryViewService]
    View --> ViewStore[View state store]
    View --> Notices[Notification service]
    Notices --> Host
    View --> Backend[GalleryBackendService]
    Backend --> Model[GalleryModel]
    Backend --> Store[Model repository]
    Backend --> Snapshot[Server snapshot source]
    Backend --> Cache[Server image cache]
    Backend --> Files[Private local image adapter]
```

The view service owns selection and theme. The backend service coordinates collection operations and storage.

Use the Turso backend in `foundation_db` for native SQLite storage.
Keep the model repository, view state store, and image cache separate at their interfaces.
Store the validator, order revision, Server references, Local references, and image version results in model storage.
Use image identities scoped by origin. Keep a Server version and retrieval location separate from that image's identity.
Store the selected identity, fallback position, and theme in `GalleryViewState`, keyed by gallery.
Use separate storage namespaces for galleries. Keep image bytes in a bounded image cache outside model rows.

The following Rust signatures specify the application boundary. Concrete module and type names can follow the package conventions.

```rust
trait GalleryViewActions {
    async fn open(&self, gallery: GalleryId) -> Result<GalleryViewState, GalleryError>;
    async fn move_selection(&self, gallery: GalleryId, direction: Direction)
        -> Result<GalleryViewState, GalleryError>;
    async fn select_image(&self, gallery: GalleryId, image: ImageId)
        -> Result<GalleryViewState, GalleryError>;
    async fn set_theme(&self, gallery: GalleryId, theme: Theme) -> Result<(), GalleryError>;
    async fn refresh(&self, gallery: GalleryId) -> Result<(), GalleryError>;
    async fn add_images(&self, gallery: GalleryId) -> Result<(), GalleryError>;
    async fn add_folder(&self, gallery: GalleryId) -> Result<(), GalleryError>;
    async fn dismiss_message(&self, gallery: GalleryId, message: MessageId)
        -> Result<(), GalleryError>;
}

trait GalleryBackendActions {
    async fn page(&self, gallery: GalleryId, request: PageRequest)
        -> Result<GalleryPage, GalleryError>;
    async fn refresh_server(&self, gallery: GalleryId, trigger: RefreshTrigger)
        -> Result<RefreshOutcome, GalleryError>;
    async fn append_local(&self, gallery: GalleryId, batch: LocalBatch)
        -> Result<AppendOutcome, GalleryError>;
}
```

| Port | Contract |
| --- | --- |
| Model repository | Commit the Server references, source order, and validator together. Append eligible Local references in batch order. Read bounded pages and locate an image by identity or position. |
| View state store | Load and save one `GalleryViewState` for a gallery. |
| Snapshot source | Return unchanged or a versioned snapshot stream. Validate a complete snapshot before publication. |
| Image cache | Open a ready Server copy or stage a replacement stream. Publish only a complete, valid copy. Record the load outcome by identity and version. |
| Local image adapter | Pick files, select a folder, enumerate entries, read metadata, and stream image bytes. Keep paths and browser handles private. |
| Notification service | Deliver announcements for committed view state. Deliver new-image and failure announcements that trigger bubbles. |

Use native Rust asynchronous interfaces for operations that wait.
Build one environment entry in the host's `Ctx`. Include the ports, clock, timers, and other effects.
Use bounded streams for bodies, directory reads, and image decoding. Keep work that can wait off the rendering thread.
Deliver view changes through the named gallery targets. Apply the current image and thumbnail marker together from the same selection.

## Paging and selection

Store the origin group and source ordinal in display order. Group Server first and Local second.
The Server ordinal follows the snapshot. The Local ordinal increases in the order images arrive.
Use the pair as a unique ordered key within the gallery. Include the key, revision, and image identity in each opaque cursor.
A page returns references and a cursor for each available adjacent range.
For Next, query after the tail key in increasing order. For Previous, query before the head key in decreasing order and reverse that page.
Release distant pages and decoded images. Keep the current image and enough adjacent data for arrows and the visible thumbnail row.

On a revision change, locate the current identity in the new ordering before using its earlier position.
If the identity is unavailable, select the image at the earlier position. If that position is unavailable, select the first image.
If the gallery is empty, clear selection and disable navigation. Guard selection updates from stale page results.
Validate Local files as they enter the selected image window. Reuse checks for entries in both the previous and current windows.
A change in modification time, size, or checksum reloads that image. Save its new metadata after the reload succeeds and preserve its identity.

## Refresh and recovery

```mermaid
sequenceDiagram
    actor User
    participant View as Gallery View Service
    participant Backend as Gallery Backend Service
    participant Server
    participant Store as Model store and image cache
    User->>View: Open gallery
    View->>Store: Restore selection, theme, and ready images
    View-->>User: Show available images and pulse ring
    View->>Backend: Start refresh
    Backend->>Server: Request snapshot with saved validator
    alt Snapshot is unchanged
        Server-->>Backend: 304 Not Modified
    else Valid replacement snapshot
        Server-->>Backend: Stream references and validator
        Backend->>Store: Publish Server references and validator in one transaction
        Backend->>Server: Stream changed image versions
        Backend->>Store: Publish each ready version or record exhausted failure
    else Server is unavailable
        Backend-->>View: Refresh failed
        View-->>User: Keep available images and show failure message
    end
    Backend-->>View: Report refresh or image result
```

The gallery shows ready images before the refresh completes and commits Server changes separately from Local imports.

1. Refresh on open, every 15 minutes while running, or when the user selects the ring.
2. Coalesce concurrent triggers per gallery. Discard late results from an earlier revision.
3. Send the saved ETag in `If-None-Match` for the HTTP snapshot proposal.
4. Check status before reading the body. A `304` keeps the snapshot and avoids a body read.
5. Stage and validate a changed snapshot. Reject duplicate identities or an incomplete response before publishing.
6. Publish Server references and their validator in one transaction. Preserve Local references and their order.
7. Reuse ready versions. Keep the prior copy visible while a replacement streams. Switch only when the replacement is ready.
8. Retry failed loads within the configured attempt limit. Persist ready and exhausted results. Hide an image when its load attempts are exhausted.
9. Keep exhausted versions out of scheduled and manual retries in this session. Retry those versions on the next launch.
10. Retry snapshot failures automatically. Leave available images browsable through the failure.
11. Show a new-image or failure bubble while browsing stays available. Dismiss it on selection or after the configured duration.
12. After a successful snapshot commit, remove unreferenced Server copies. Retain the old copy in use through its replacement.

Use the exact failure text `unable to sync with server, retry later`.
Track Server reachability independently from an individual image load result.
Keep the previous valid snapshot when the next snapshot cannot load. Re-anchor the selection when its image becomes unavailable.
See the [HTTP conditional request contract](https://www.rfc-editor.org/rfc/rfc9110.html#name-if-none-match).

## Host adapters and framework changes

| Host or scope | Work |
| --- | --- |
| Web | Pick files and folders through a browser adapter. Keep Turso data and the image cache on the device for each site. |
| Android | Use the native picker and retain access to selected resources when the provider supports it. Use native SQLite storage. |
| iOS | Use the system picker and retain authorized access or an allowed app-private reference. Use native SQLite storage. |
| Desktop | Use native file and directory pickers. Render the shared image node in the production GPUI host. Keep loading off the window thread. |
| Shared images | Use a shared source and accessible label. Use named thumbnail buttons with images and their own selection actions. |
| Shared transition | Add a clipped horizontal slide through the existing transition support. Follow the host's reduced motion setting. |

The web adapter needs separate tests for picker capability, permission, and origin storage.
Before reusing a handle, check the available permission. Request renewed access only through a supported user action.
Test Turso persistence in the Origin Private File System (OPFS) for the current site.
Check storage availability and reopening in the browser that runs the acceptance case.
Use a supported file or directory selection input where the handle API is unavailable.
Treat an inaccessible file as unavailable. Exercise the selection fallback when access cannot be restored.
[Handle permission](https://developer.mozilla.org/en-US/docs/Web/API/FileSystemHandle/queryPermission) · [Turso browser package](https://www.npmjs.com/package/@tursodatabase/database-wasm).

Scan folders asynchronously from level zero. Include entries through the configured depth.
Skip symbolic links, track visited directory identities where available, and skip dot-prefixed files and directories.
Skip duplicate Local references. Keep the input order and append each eligible batch without moving the selection.

## Configuration and edge cases

| Setting | Default or decision |
| --- | --- |
| Refresh interval | 15 minutes while the gallery is running. |
| Folder scan depth | 15 levels below the selected folder. |
| Bubble duration | 2.5 seconds by default, within the agreed two-to-three-second range. |
| Local validation radius | Three neighbours on each side by default. |
| Page size, retained pages, and decoded image limits | Set bounded values in configuration. Confirm values from the first host measurements. |
| Snapshot and image size limits, timeouts, concurrency, retry budgets, and backoff | Use separate configurable limits. Document their defaults during implementation. |
| Cache cleanup | Remove unreferenced copies after the successful snapshot commit. Keep a copy while the view uses it. |

| Case | Expected handling |
| --- | --- |
| Snapshot unchanged | Preserve order and selection. Reuse cached copies. |
| Snapshot fails or is incomplete | Keep the published references. Continue browsing cached Server and available Local images. |
| Server image is replaced during an earlier load | Publish only the version in the current snapshot. Discard superseded in-flight work. |
| Replacement attempts run out | Hide the image for the session. Persist its outcome and keep other images available. |
| User changes selection during a background update | Re-anchor the latest selection. Discard obsolete view results. |
| A restored file is missing | Use the saved position, then the first available image, when the identity is unavailable. |
| Provider cannot read a Local file | Exclude it from available images. Keep Server data and other Local entries. |
| Folder import is cancelled | Keep the collection and current selection. |

## Acceptance and implementation order

The [feature](../features/01-show-and-browse-the-gallery.md) is the source for scenario names and observable outcomes.
Use one shared `ewe_specs` suite in `backends/foundation_ui_native/examples/ui_gallery/tests/acceptance/gallery/mod.rs`.
Register the suite in the package's acceptance target. Keep the specification, domain-specific language (DSL), and observation protocol shared.
Put the test modules at `tests/acceptance/gallery/{local,remote}/{desktop,web,ios,android}.rs` inside the package.
Keep host registrations thin. Place reusable host drivers under `tests/acceptance/gallery/infra/drivers/`.
Put shared fixtures under `tests/acceptance/gallery/infra/shared/`. Use `mod.rs` and ordinary Rust imports.
Start a fresh browser profile and tab per scenario. Never use a personal profile.
Run each scenario in both modes. Keep a fresh fixture per case and controlled persistence across its reopen steps.
Drive the real host through user actions and read the visible state through its observer.
Exercise the production file boundary with host-appropriate test resources. Use a controlled Server endpoint for status, delayed bodies, and version changes.
Use an injected clock for scheduled refresh, retry, and bubble expiry.
Capture before, during, and after a slide where motion is enabled. Cover reduced motion separately.
Record the test commands, outcome, host, revision, and screenshot paths. Run desktop on macOS, Linux under X11 and Wayland, and Windows.

| Feature outcomes | Host evidence |
| --- | --- |
| Layout, arrows, bounds, thumbnails, and slide | Observe named controls, image identity, bounds, opacity, and intermediate movement. |
| Order, origin, theme, and restore | Browse expected image identities and badges. Reopen the application and read the current image and theme. |
| Refresh, retry, cache, and failure | Observe ring and message state while a controlled Server endpoint changes versions or becomes unavailable. |
| Add Images and Add Folder | Drive both picker actions and observe order, exclusions, and preserved selection. |
| Local file changes | Change a nearby file and observe its new image under the same identity. Remove the selected file and check restore fallback. |
| Message lifetime | Exercise selection and clock advancement. Confirm that browsing remains available. |

1. Register the feature scenarios with the shared suite and the host modules. Capture failures against the current behavior.
2. Implement the Gallery services, injected storage ports, and named view actions.
3. Add host image, transition, picker, and storage support. Run the scenario suite while integrating each adapter.
4. Add focused model and storage tests for revision races, cursor boundaries, version handoff, and Local validation.
5. Run the [scenario parity check](../../../checks/03-scenario-parity/check.md), [Rust checks](../../../checks/10-stack-rust/check.md), and [document check](../../../checks/02-docs/check.md).
6. Record any remaining checks and the actual evidence in the workbench.

## Rapid thumbnail selection

Review the [click sequence and expected screens](../design/rapid-selection.md) for [issue 2212](https://github.com/ewe-studios/ewe_platform/issues/2212).
The owner requests immediate selection and permits one pending selection when the application is busy.
The owner requests completion of the listed Gallery fixes on 14 December 2026.

- Use the same selection action for all visible points on a thumbnail.
- Start the first selection immediately. Do not add a timer.
- Let the Gallery select an explicit latest-input policy for thumbnail actions only.
- Keep one pending image identity per live Gallery view while the action runs.
- Replace that identity on each new thumbnail click.
- When the action ends, use the current view to select the pending image.
- Discard obsolete input when the view closes. Never use a detached element or a previous list position.
- Report action failures. Release the pending state after success or failure.
- Preserve the existing protection for repeated saves and other actions.
- Keep application logic and acceptance tests in Rust. Use the shared browser runtime for input delivery.
- Verify the visible image, title, selection marker and saved selection in Local and Remote modes.
- Check each click position against the image bounds. Include the source badge.
- Compare single clicks and rapid clicks with the Chrome DevTools Protocol (CDP).
- Report the time to the decoded visible image, processor use and memory use.
- Measure empty and populated reloads separately.

CDP is the browser interface that sends test input and returns measurements.

## Gallery test identities

The owner requests the cache-based test identity change on 21 December 2026.
Use the platform random source with one static generator. Give each scenario its own cache.
Obtain both gallery names and the three image names from that cache.
Verify that repeated roles keep their names and separate scenarios get different names.
The change preserves the gallery layout and the existing design assets.
