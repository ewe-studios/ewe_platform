# Start a FieldNotes application

Install `ewe_ui` with the [run manual](../../docs/operations/running.md).
Check the [build tools](../../docs/operations/building.md) for each target.
Run the first command from a directory where `FieldNotes` does not exist.

```sh
ewe_ui new --name FieldNotes --target web --output .
cd FieldNotes
```

The generated manifest pins `foundation_resources` to `0.2.0`. If Cargo cannot resolve that version, use the checkout test below.
The public registry has an open [release issue](https://github.com/ewe-studios/ewe_platform/issues/1440).
After the pin is available, build and serve from `FieldNotes`.

```sh
ewe_ui build --target web
python3 -m http.server 8080 --bind 127.0.0.1 --directory web/dist
```

On Windows, use `py -3` in place of `python3`.
Open [the preview](http://127.0.0.1:8080/). The **FieldNotes** heading and the count `0` appear.
Click **Increment** after the button becomes available. The count changes to `1`.

## Check the starter with checkout dependencies

Use the checkout that built your `ewe_ui` command. Install Python 3 and Chromium or Google Chrome.
Set `chromium` to the executable path. Run this command from the repository root.

```sh
python3 bin/ewe_ui/tests/web.py "$(command -v ewe_ui)" "$chromium" --workspace "$PWD"
```

The test generates its own FieldNotes tree and uses the checkout's Rust packages.
It builds the package online and offline, compares the output files, and checks that the counter reaches `1` in the browser.
Use the [build instructions](../../docs/operations/building.md) for the required browser and Rust tools.

## Follow the generated files

1. Open `ewe-ui.toml`. It declares the `web` target and the `application` shared directory.
2. Open `application/src/lib.rs`. The shared Rust function computes the next value.
3. Open `web/public/index.html` and `web/client/app.js`. The script connects the button to a Rust function through generated bindings.
4. Open `web/src/lib.rs`. The WebAssembly (Wasm) export calls the shared function.
5. Open `web/browser.toml`, `web/resources.toml`, and `web/build.rs`. They select browser inputs and stage the output.

The build prints the path to `web/dist`. See [browser build inputs](../usage/index.md#prepare-a-browser-package).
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
Follow the [native starter](../../../../backends/foundation_ui_native/doc/getting-started/index.md) for the endpoint, build, and expected results.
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
