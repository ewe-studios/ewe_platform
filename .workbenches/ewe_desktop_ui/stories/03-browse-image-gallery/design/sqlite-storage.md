# Gallery storage and visible outcomes

Use the same layout and controls before and after the storage change.
The storage adapter supplies the same image order, selected image and theme.

| State | Visual reference | Verify |
| --- | --- | --- |
| First use | [Empty Gallery](gallery-empty.png) | Show the empty message only after the database opens. |
| Existing collection | [Light Gallery](gallery.png) | Keep image order, the selected image and its marker. |
| Reopen | [Dark Gallery](gallery-desktop-dark.png) | Restore the same theme, selection and image references. |
| Navigation | [Slide](gallery-slide.png) | Keep direction and the incoming image. |
| Storage unavailable | Existing startup error and Retry control | Give the reason. Keep the original files. Never show an empty replacement collection. |

The database switch changes storage behind the existing Gallery repository.

```mermaid
flowchart TD
    A[Gallery Local or Remote] --> B[SqlGalleryStore]
    B --> C[foundation_db QueryStore]
    C --> D[RusqliteStore]
    D --> E[Native database thread]
    D --> F[Browser database worker]
    E --> G[SQLite file]
    E --> M[Memory for this store]
    F --> N[Memory for this browser store]
    F --> H[Private storage for this site]
```

The browser worker owns the database connection. The host keeps images and permission handles outside the database.

## Shared handle

Both tabs use the same worker for the same private database.

```mermaid
flowchart LR
    A[Tab one handle] --> C[Foundation database owner]
    B[Tab two handle] --> C
    C --> D[Dedicated Rust worker]
    D --> E[rusqlite]
    E --> F[sqlite-wasm-rs]
    F --> G[sqlite-wasm-vfs private storage]
```

Use the same screen comparisons after an owner change. Keep the last committed selection after restart.
