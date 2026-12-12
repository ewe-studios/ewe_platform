# Run the Gallery in Chromium

Use the workspace Rust toolchain, headless Chromium, and the tool manager from the repository.
The preparation script installs the pinned Node.js and WebAssembly tools and adds the Rust target.
Use the configured Cargo storage for your checkout.

1. Build the Gallery WebAssembly (Wasm) module and install SQLite Wasm.
2. Start the web host. Set the optional snapshot endpoint to a reachable Gallery service.
3. Open the printed address with `?mode=local` or `?mode=remote`.

```sh
bash ci/prepare-gallery-browser.sh
node examples/ui_gallery/web/serve.mjs
```

The default service supplies an empty snapshot. Use **File → Add Images…** or **File → Add Folder…** to add private images.
Use `--snapshot-endpoint http://127.0.0.1:9000/api/gallery/gallery/snapshot` to connect a Server gallery.
The service returns an entity tag (ETag) and a JSON document with an `images` array.
Each reference contains `id`, `name`, `version`, and `location`. The browser also accepts `url` for `location`.
Relative image locations under `/images/` resolve through the web host to the snapshot service.

The remote response contains the Gallery shell. In local mode, the browser mounts that shell.
Both modes run the same Rust Gallery service for selection, sync, and state.
SQLite and the image cache use the Origin Private File System (OPFS).
The server receives no private file requests.
The build output and local evidence use the checkout's ignored `.gallery-acceptance.local` directory.

Run the startup checks against the active server.

```sh
node examples/ui_gallery/tests/browser/startup.mjs http://127.0.0.1:8080/
node examples/ui_gallery/tests/browser/startup.mjs http://127.0.0.1:8080/ --platform
node examples/ui_gallery/tests/browser/startup.mjs http://127.0.0.1:8080/ --files
node examples/ui_gallery/tests/browser/startup.mjs http://127.0.0.1:8080/ --missing-local
node examples/ui_gallery/tests/browser/startup.mjs http://127.0.0.1:8080/ --motion
```

Set `GALLERY_CHROMIUM` to the Chromium executable when it is outside the default macOS location.
Stop the server with Ctrl+C.

Use the default empty snapshot for `--files` and `--missing-local`.
Connect a service with at least two Server images for `--motion`.
Run both browser modes against a test Server with the registered acceptance target.

```sh
cargo test --locked --profile uat -p ui_gallery --features browser-tests --test gallery_spec -- --test-threads=1
```
