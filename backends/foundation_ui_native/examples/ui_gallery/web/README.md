# Run Gallery in a browser

Use the workspace Rust toolchain and configured Cargo storage.
Install the pinned WebAssembly (Wasm) tool and prepare both Gallery modules.
The host build checks the preparation record and stages all four assets in the Cargo output directory.

```sh
mise trust --yes mise.toml
mise install --locked --yes github:wasm-bindgen/wasm-bindgen
rustup target add wasm32-unknown-unknown
export WASM_BINDGEN="$(mise which wasm-bindgen)"
cargo run --locked --profile uat -p ewe_ui -- browser-prepare \
  --manifest-path backends/foundation_ui_native/examples/ui_gallery/Cargo.toml
cargo run --locked --profile uat -p ui_gallery --features server --bin gallery
```

Open `http://127.0.0.1:8080/?mode=local` to mount the first view in the browser.
Open `http://127.0.0.1:8080/?mode=remote` to load the first view from the Rust host.
Use **File → Add Images…** or **File → Add Folder…** to import private images in either mode.
Both tabs can remain open. Tabs with the same host and port use the same private database.
Use `-- --folder-depth 2` after the Cargo command to scan through two levels below the selected folder.
The browser uses level 15 by default. Stop the host with Ctrl+C.

The default Server gallery is empty. Supply a Server snapshot address to load Server images.

```sh
cargo run --locked --profile uat -p ui_gallery --features server --bin gallery -- \
  --snapshot-endpoint http://127.0.0.1:9000/api/gallery/gallery/snapshot
```

The Server source returns an entity tag (ETag) and a JSON document with an `images` array.
Each reference contains `id`, `name`, `version`, and `location`. The browser also accepts `url` for `location`.
Image locations under `/images/` use the snapshot service's origin through the Gallery host.
Use `--wasm-dir` or `EWE_GALLERY_WASM_DIR` to read an external artifact directory.
For a server-only build with external assets, set `EWE_GALLERY_WASM_DIR` before the Cargo command.
The host checks that the directory has all four assets before it starts.
Prepare the browser again after a source or configuration change.
See `--help` for the listen address, port, and request timeout options.

## Run browser checks

Run the preparation command before the browser checks.

```sh
cargo test --locked --profile uat -p ui_gallery --test units
cargo test --locked --profile uat -p ui_gallery --features browser-tests --test gallery_spec -- --test-threads=1
```

Set `PRIMAL_TEST_HEADFUL=1` for visible runs. On macOS, set `PRIMAL_TEST_CHROMIUM_BIN` to `/Applications/Google Chrome.app/Contents/MacOS/Google Chrome`.
Each case starts a Rust host and an isolated browser profile. The suite exercises both browser delivery modes.
Set `EWE_GALLERY_DESIGN_DIR` before building to use a different fixture artwork directory.
Use a path from the workspace root or an absolute path. Supply `coast.jpg`, `forest.jpg` and `dunes.jpg`.
The server delivers the initial Gallery view in remote mode. The browser mounts it in local mode.
Both modes use the same Rust Gallery service for selection, synchronization, and state.

Run only the browser startup and storage checks with this command.

```sh
cargo test --locked --profile uat -p ui_gallery --features browser-tests --test gallery_spec startup:: -- --test-threads=1
```

These checks exercise the production runtime, SQLite reopen, slide captures, missing images, and private file import without upload.
Set `EWE_GALLERY_LARGE_SYNC_TIMEOUT_MS` to change the large snapshot check's 30-second sync limit.
The two-tab cases open both modes in one profile and import a different image from each tab.
Both images remain available after reopening the first tab and after restarting the browser.
The origin private file system (OPFS) holds the SQLite database and image cache.
Find Portable Network Graphics (PNG) captures in `.gallery-acceptance.local/framework/browser/`.
Set `EWE_GALLERY_CAPTURES` to an existing directory to preserve captures from earlier runs.
