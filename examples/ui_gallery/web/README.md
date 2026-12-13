# Run the Gallery browser checks

Use the workspace Rust toolchain and configured Cargo storage.
The preparation script installs the pinned WebAssembly (Wasm) tools and prepares the Gallery and SQLite assets in `.gallery-acceptance.local/framework/pkg/`.

```sh
bash ci/prepare-gallery-browser.sh
cargo test --locked --profile uat -p ui_gallery --features browser-tests --test gallery_spec -- --test-threads=1
```

Set `PRIMAL_TEST_CHROMIUM_BIN` when Chromium is outside the standard browser locations.
Each case starts a Rust test server and an isolated Chromium profile. The suite exercises both browser delivery modes.
The server delivers the initial Gallery view in remote mode. The browser mounts it in local mode.
Both modes use the same Rust Gallery service for selection, synchronization, and state.

Run only the browser startup and storage checks with this command.

```sh
cargo test --locked --profile uat -p ui_gallery --features browser-tests --test gallery_spec startup:: -- --test-threads=1
```

These checks exercise the production runtime, SQLite rollback and reopen, slide captures, missing images, and private file import without upload.
The origin private file system (OPFS) holds the SQLite database and image cache.
Find Portable Network Graphics (PNG) captures in `.gallery-acceptance.local/framework/browser/`.

## Earlier manual demo

The earlier host uses an existing legacy build in `.gallery-acceptance.local/pkg/`.
Start it with `node examples/ui_gallery/web/serve.mjs`. Open the printed address with `?mode=local` or `?mode=remote`.
The default service supplies an empty snapshot. Use **File → Add Images…** or **File → Add Folder…** to add private images.
Use `--folder-depth 2` to limit a folder scan to two levels below the selected folder. The default is 15 levels.
Use `--snapshot-endpoint http://127.0.0.1:9000/api/gallery/gallery/snapshot` to connect a Server gallery.
The service returns an entity tag (ETag) and a JSON document with an `images` array.
Each reference contains `id`, `name`, `version`, and `location`. The browser also accepts `url` for `location`.
Relative image locations under `/images/` resolve through the web host to the snapshot service.
Stop the manual server with Ctrl+C.
