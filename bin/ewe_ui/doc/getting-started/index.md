# Start a FieldNotes application

Install `ewe_ui` with the [run manual](../../docs/operations/running.md).
Check the [build tools](../../docs/operations/building.md) for each target.
Run the first command from a directory where `FieldNotes` does not exist.

```sh
ewe_ui new --name FieldNotes --target web --output .
cd FieldNotes
```

## Check the starter with checkout dependencies

The generated `web/Cargo.toml` pins `foundation_resources` to `0.2.0`.
The public registry still lacks that version. [Release issue](https://github.com/ewe-studios/ewe_platform/issues/1440)

While the release is pending, use the repository checkout that built this `ewe_ui` command.
Add this table to the end of `FieldNotes/web/Cargo.toml`. Substitute the absolute path to your checkout.

```toml
[patch.crates-io]
foundation_resources = { path = "/path/to/ewe_platform/backends/foundation_resources" }
```

This setting supplies the exact build dependency from the checkout. It keeps the starter's browser and application code in your project.

## Build and open the application

Run these commands from `FieldNotes`.

```sh
ewe_ui build --target web
python3 -m http.server 8080 --bind 127.0.0.1 --directory web/dist
```

On Windows, use `py -3` in place of `python3`.
Open [the preview](http://127.0.0.1:8080/). The **FieldNotes** heading and the count `0` appear.
Wait for **Increment** to become available. Click it once. Check that the original starter changes the count from `0` to `1`.

## Change the counter

Replace the `increment` function in `application/src/lib.rs` with this function.

```rust
pub fn increment(value: u32) -> u32 {
    value.saturating_add(2)
}
```

The shared crate owns the count rule. The browser export calls it through the generated bindings.
The page gives that export its current count when you click **Increment**.
The browser script puts the return value in the page's output element.

Leave the preview server running. In another terminal, open the `FieldNotes` directory and run `ewe_ui build --target web`.
If the build tools already have the required downloads, you can use `ewe_ui build --target web --offline`.
Reload the preview. Check that the count starts at `0`. Click **Increment** twice. Check for `2` after the first click and `4` after the second.

## Follow the generated files

1. Open `ewe-ui.toml`. It declares the `web` target and the `application` shared directory.
2. Open `application/src/lib.rs`. The shared Rust function computes the next value.
3. Open `web/public/index.html` and `web/client/app.js`. The script connects the button to a Rust function through generated bindings.
4. Open `web/src/lib.rs`. The WebAssembly (Wasm) export calls the shared function.
5. Open `web/browser.toml`, `web/resources.toml`, and `web/build.rs`. They select browser inputs and stage the output.

The build prints the path to `web/dist`. The preview serves the staged page, the script, and the Wasm module from that directory. See [browser build inputs](../usage/index.md#prepare-a-browser-package).
Use the [named update exercise](#apply-a-named-update) to send a framework update to a specific element.

## Choose a mobile host

From the same parent directory, create a project for each host to compare them.

```sh
ewe_ui new --name FieldNotesRemote --target android --target ios \
  --app-id com.example.fieldnotes.remote --host server --output .
ewe_ui new --name FieldNotesLocal --target android --target ios \
  --app-id com.example.fieldnotes.local --host on-device --output .
```

The two projects each have an `android` and an `ios` directory. The local project also has `native-core`.
Follow the [native starter](../../../../backends/foundation_ui_native/docs/getting-started/index.md) for the endpoint, build, and expected results.
Use the [project guide](../../../../backends/foundation_ui_project/doc/getting-started/index.md) to read the generated manifest.

## Apply a named update

Run the [named count exercise](../../../../backends/foundation_ui_runtime/doc/getting-started/index.md#replace-one-named-count).
The exercise uses `id="entry-count"` in the view and targets it with `#entry-count`.
Follow the action through the receiving view and check that the count changes to `1`. The sibling still shows **Entries**.

## Check another lower-level interface

- Follow the [browser frame scenarios](../../../../backends/foundation_wasm_ui/docs/scenarios/apps-and-frame-operations.md) for a runnable renderer example.
- Write and read an [application frame](../../../../backends/foundation_ui_wire/doc/usage/index.md). Check the frame type and its operation.
- Build and invoke a guest with the [WebAssembly boundary](../../../../backends/foundation_wasm/doc/usage/index.md). Check the guest's returned value.
- Register the [FieldNotes task](../usage/index.md#add-a-local-task), run it with `Notebook`, and check its output.

[Command manual](../index.md)
