---
approved: true
approved-by: user
approval-quote: "Get it done, consider it approved"
session-id: 01a26a02-e2fb-7a62-8213-71ed47aee563
approval-time: 2026-12-12T18:29:05.412Z
content-sha256: b8ab11ecce40586c60291e1b8469f7a599783a1e849d6692c06c1cbe3d7cc8d1
---

# Gallery services and cursors

How can one gallery browse server and private local images, restore its selection, and keep memory use bounded?
This note records the 2026-12-12 architecture discussion for [Browse an image gallery](../STORY.md).
The [feature plan](../plans/01-show-and-browse-the-gallery.md) tracks implementation and checks.

## Glossary

| Term | Meaning |
| --- | --- |
| Application service | Code that coordinates a use case and delegates domain rules to the model. |
| Checksum | A value calculated from file contents. |
| Cursor | A bookmark for a position in a specified ordering. |
| Snapshot | The complete list of Server image references at one point in time. |
| Server and Local | Server images come from the gallery server. Local images come from files the user selects on the device. |

## Owner decisions

> Yes, i am more aligned with DDD, then we can have BMC just be the localized Application Service.

- Use Domain-Driven Design (DDD) to separate domain rules, application use cases, and storage. The Backend Model Controller (BMC) is the local application service for the collection.
- The client displays Server images first in the order the server supplies. A cached Server image keeps its Server origin.
- The client appends Local batches in received order after the existing Local images.
- The server supplies a complete snapshot of Server image references and retrieval locations.
- The client checks for changes on open, every 15 minutes while running, and when the user selects the sync ring.
- Apply each new snapshot to Server references in one change. Preserve all Local entries.
- Keep cached Server images across sessions and show available copies on reopen while the client refreshes the snapshot.
- When the server is unavailable, keep browsing cached Server images and available Local files. Retry refresh failures automatically.
- Persist the outcome of each Server image load. Hide a Server image after its attempts run out and try that version again on the next launch.
- The Gallery Backend Service (`GalleryBackendService`) is the Backend Model Controller. It coordinates collection operations through `GalleryModel`.
- `GalleryModel` owns domain and business rules, including collection membership.
- Use a virtual list and cursors to resume at the current location and load the next items. Keep only the required parts of the list in memory.
- The Gallery View Service (`GalleryViewService`) owns `GalleryViewState`, including the current selection for each gallery.
- The Gallery View Service saves and restores its state through a view state store. Model persistence has its own boundary.
- The Gallery View Service announces selection changes. The notification service owns delivery and provides the guarantees the view service relies on.
- Preserve the selected image by identity across reorder. If it is absent, use its previous list position when available, then the first image.
- Use the Turso backend in `foundation_db` for the SQLite gallery store. Restore the selected image and theme from saved view state. [Turso local file storage](../../../../../backends/foundation_db/src/native/turso_backend.rs#L54-L124).

## Questions and answers (Q&A)

**What does Backend Model Controller mean here, and why use the term?**

The discussion used it to name the entry point that coordinates work on the collection behind the screen.
“Backend” identifies the service side of that boundary. “Localized” places responsibility with this application's gallery.
The Gallery Backend Service is the application service in the earlier Backend Model Controller discussion. A process or device can host it.
[Service Layer](https://martinfowler.com/eaaCatalog/serviceLayer.html).

**How does it fit Model–View–Controller (MVC) and Model–View–ViewModel (MVVM)?**

MVC divides presentation into model, view, and controller roles. Its controller receives interaction and calls the model side.
MVVM gives presentation state and commands to a view model. The view presents that state and sends user input.
Either presentation can call the Gallery View Service and use its state to update the screen.
[Model View Controller](https://martinfowler.com/eaaCatalog/modelViewController.html) · [Presentation Model](https://martinfowler.com/eaaDev/PresentationModel.html).

**Does a ViewModel take on application state for the view?**

It owns presentation state such as loading status and which controls are available. It can expose the selection supplied by the Gallery View Service.
An MVC controller can direct the view to disable Previous. A ViewModel exposes `canGoBack`, and the view reacts when its value changes.
`GalleryModel` owns collection membership rules. The client owns display order.
[Presentation Model](https://martinfowler.com/eaaDev/PresentationModel.html).

**How does DDD assign the responsibilities?**

| Role | Proposed responsibility in the gallery |
| --- | --- |
| Domain aggregate | A consistency boundary for related domain state. If the collection gains editing rules, its root can protect membership and stable image identity. |
| Model application service | `GalleryBackendService` uses `GalleryModel` to reconcile the Server snapshot and preserve Local entries. It can read pages and resolve an image by identity or position. |
| View service and store | `GalleryViewService` saves and restores `GalleryViewState` through a view state store. |
| Model repository | Retrieves and saves authoritative model records behind a storage interface. The native store can use Turso. A paged read can use a separate query interface if it needs one. |
| Domain service | Expresses a domain rule that spans multiple domain objects and has no natural owner among them. Add one only when such a rule appears. |
| Image cache | Holds reusable image bytes or decoded images. The cache keeps Server image copies across sessions, separate from model records. |

Use a paged read model for display. A read model provides data in the form the screen needs.
The Server snapshot transaction protects the consistency of that data. Add an aggregate if domain rules need a separate consistency boundary.
Keep per-gallery selection and theme in saved presentation state. Opening another gallery can then keep a separate selection.
[Eric Evans, DDD Reference, sections on layers, services, aggregates, and repositories](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf).

**Who owns the current selection?**

The Gallery View Service owns `GalleryViewState` for each gallery, including its current selection and theme.
This is the role previously called the Frontend Model Controller (FMC).
The view state store saves and restores this state. Model persistence stores records for `GalleryModel`.
`GalleryModel` owns membership rules. The client owns display order.

**Who delivers selection change notifications?**

The Gallery View Service changes the selection state and announces the change.
The notification service delivers the announcements under guarantees that the view service can rely on.
The view observes committed state. New-image and failure announcements trigger bubbles.

**How do the main image and thumbnails stay in sync?**

Both views observe the committed selection from the Gallery View Service.
The main view loads the current image. The thumbnail row marks the same identity.
The child-selection note shows how a thumbnail sends its image identity to the parent.
[Child selection](01-child-selection.md) · [Shared platform dispatch](../../../../../backends/foundation_ui_runtime/src/view/platform.rs#L51-L96).

**Who decides which images appear first?**

The client displays the Server group first in the order of the supplied snapshot.
It appends each Local batch after the existing Local images. It keeps the order in which batches and their images arrive.
The server supplies the complete list of its image references and their retrieval locations.
The Gallery Backend Service reconciles that snapshot with its Server references and preserves Local entries.

**Who determines when a Server or Local image changes?**

The server is the authority for Server image identities and updates. The Gallery Backend Service reconciles its references from the server snapshot.
Each Local reference stores its modification time, size, and checksum.
Check these values when a Local file enters a narrow window around the current image.
The window includes the current image and about two or three neighbours on each side.
When the window moves, check newly entered Local files. Reuse the validation for entries shared by both windows.

**When does the gallery reload a Local image?**

A difference in modification time, size, or checksum triggers a reload. This also applies when the file contents are unchanged.
After the reload succeeds, refresh the displayed image and update the stored metadata. Keep the same image identity.

**What does the gallery show while it refreshes Server images?**

Keep cached Server images across sessions. On reopen, show available cached images immediately.
Check for changes on open, every 15 minutes while running, or when the user selects the ring.
Reuse a cached image when its version is unchanged.
When a valid snapshot changes, replace the Server references together and preserve the Local entries.
If an image has changed, keep the cached image visible while the replacement streams. Switch to the replacement when it is ready.
Save successful and exhausted load results. Hide a Server image when it uses all its attempts.
Retry an exhausted version on the next application launch.

**How should the client check for changes?**

For a Hypertext Transfer Protocol (HTTP) snapshot, send the last entity tag (ETag) in the `If-None-Match` request header.
If it matches, the server sends `304 Not Modified` with no response body. A new snapshot gets a new tag.
A remote procedure call (RPC) can carry a revision and return an unchanged result.
The HTTP proposal uses the standard validator and status so the client can reuse existing transport behavior.
An RPC transport needs an explicit revision and result contract. Use it if the selected service already exposes that contract.
[RFC 9110, conditional requests](https://www.rfc-editor.org/rfc/rfc9110.html#name-if-none-match).

**What happens when the server is unavailable?**

I can keep browsing cached Server images and available Local files.
The gallery shows a nonblocking bubble with the text `unable to sync with server, retry later`.
The gallery retries failed snapshot checks automatically. Selecting the ring also requests an immediate check.
A message reports new Server images when they arrive.
Both messages disappear when selected or after two to three seconds. Browsing stays available while a message is visible.
The messages need no extra dismiss icon.

**How does the gallery show sync status and the theme control?**

Use the enlarged chat sketch as a shape reference.
Place two compact controls of equal dimensions at the top right with a small gap between them.
The sync icon is a solid disc with a small circular cutout.
Its whole band glows steadily when synced, pulses while syncing, and stays unlit when offline.
The crescent theme control has a thin white outline along its shadowed edge.
Use a crescent fuller than a thin sliver and slimmer than the previous moon design.
Exact control dimensions and spacing remain open.

**How does the gallery show an image's source?**

A small translucent badge sits in the bottom-right corner of each image.
A cloud marks Server images, including cached copies. A folder marks Local images.
The subtle badge background adapts to the light and dark themes.

**How do I add Local images?**

The File menu contains two actions.

- **Add Images…** opens a file picker that shows one folder at a time. I can select multiple image files in that folder. It adds only the files I select.
- **Add Folder…** opens a directory picker. It scans the selected folder and its nested folders asynchronously.

Both actions add to the existing collection and preserve the current selection.

**Which files does Add Folder scan and add?**

By default, the scan includes the selected folder and up to 15 levels of folders below it.
The depth limit is configurable. The selected folder is level zero.
The scan skips symbolic links and tracks visited directories to avoid cycles and repeat visits.
It skips images already in the gallery and skips files and folders whose names start with a dot.
The scan runs in the background and appends new batches in received order.

### Proposed service and paging

The virtual list pages through reconciled references in client display order.
Use the ordered columns for a cursor at each end of a page. The proposed columns are origin group and source ordinal.
Read forward from the last key and backward from the first key. Read only a bounded page at a time.
Keep the current image identity and a fallback position apart from a page cursor.
When the ordering changes, use the saved identity to locate a new page. If the identity is absent, apply the agreed position fallback.
Release distant pages and decoded images. Retain the selected image and nearby pages within configured limits.
The client can retrieve image content when the gallery needs it. The Local adapter reads resources that the local application can access.
Distinguish fetching visible items from drawing them. GPUI Base's virtual list draws a visible range from the items and sizes that the caller supplies.
[GPUI virtual list implementation](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/src/virtual_list.rs#L156-L229).

### Four hosts

| Host | Proposed path |
| --- | --- |
| Web | Draw a visible thumbnail range. Use a web adapter for browser file access and SQLite storage. |
| Android | Use the common page and selection behavior with Jetpack Compose. Use a device-local gallery store for metadata and saved state. |
| iOS | Use the same behavior with SwiftUI. Use a device-local gallery store and preserve the view's selected image across page changes. |
| Desktop | Use the same behavior with the existing GPUI host. Prove shared image rendering before testing the virtual thumbnail strip. |

The current Turso adapter is native. The web path needs an adapter for SQLite compiled to WebAssembly (Wasm).
Origin Private File System (OPFS) storage belongs to the browser origin. Picker access depends on browser capability and user permission.
Check permission before reopening a saved handle. Storage for saved metadata does not grant access to selected files.
Test the chosen browsers and file selection fallback before selecting the adapter implementation.
[Native storage exports](../../../../../backends/foundation_db/src/native/mod.rs#L1-L22) · [Browser handle permissions](https://developer.mozilla.org/en-US/docs/Web/API/FileSystemHandle/queryPermission) · [SQLite Wasm persistence](https://sqlite.org/wasm/doc/trunk/persistence.md).

Use the same acceptance scenarios in local and remote modes on all four hosts.
In remote mode, the service supplies the shared rendered view and Server references.
The view service and private file access stay on the device in both modes.
[Gallery framework and checks](../plans/01-show-and-browse-the-gallery.md#host-adapters-and-framework-changes).

## Example

I open a gallery with the Server images Coast and Forest followed by the Local images Dunes and Lake.
I select Dunes and use the dark theme. The Gallery View Service saves the image identity and theme through the view state store.
Before I return, the server supplies Forest, Canyon, and Coast in that order. I add a Local batch with Cliff, then Beach.
The client displays Forest, Canyon, and Coast, followed by Dunes, Lake, Cliff, and Beach.
The Gallery View Service restores the image identity and theme. The gallery opens on Dunes in the dark theme.
The view service requests the page around Dunes. It can release pages outside the retained range.
If Dunes is gone, the view service asks the backend service for the image at its earlier position. If that position is unavailable, it selects the first image.
If Coast comes from the cache, it still appears in the Server group.
If the server cannot respond, the ring stays unlit and the message reports the sync failure.
Dunes remains selected and both its Local neighbours and available Server copies remain browsable.

## Implementation details

Use a default bubble duration of 2.5 seconds and three neighbours on each side for Local validation.
Remove unreferenced Server copies only after a successful snapshot commit. Keep a copy while it is in use for replacement.
The plan tracks the proposed cursor encoding and HTTP transport, the web adapter work, and retry configuration.
[Feature plan](../plans/01-show-and-browse-the-gallery.md).
