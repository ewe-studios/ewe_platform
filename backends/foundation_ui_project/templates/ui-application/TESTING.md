# Check {{ PROJECT_NAME }}

Run these commands in the project root with the Rust toolchain installed.

```sh
cargo test --manifest-path application/Cargo.toml --test units
cargo test --manifest-path application/Cargo.toml --test integration
```

{% if MOBILE_LAUNCH %}Select each mobile test explicitly after you prepare its device.
{% endif %}
Each test checks the title and zero. It presses Increment twice and checks one and two.
Review each capture under `application/target/acceptance`.
{% if "web" in RESOURCE_TARGETS %}
## Browser

Install Chrome or Chromium and the browser build tools for `ewe_ui`.
Build the web application before the test. A normal test run includes the browser check.
On Linux and macOS the driver serves the build on a private local port.
On Windows serve `web/dist` and set `EWE_WEB_URL` to that page.
The browser runs headless by default. Set `PRIMAL_TEST_HEADFUL=1` to see the window.

```sh
ewe_ui build --target web
cargo test --manifest-path application/Cargo.toml --test acceptance -- --exact counter::web
```
{% endif %}{% if MOBILE_LAUNCH and HOST == "server" %}
## Counter server

Before each mobile run, start a fresh application server with the title {{ PROJECT_NAME }}.
Serve zero at the root and register the increment action.
Set `EWE_COUNTER_SERVER` to its address as seen from the selected device.
{% if "android" in RESOURCE_TARGETS %}Android emulators reach a local server at `http://10.0.2.2:8080`.
{% endif %}{% if "ios" in RESOURCE_TARGETS %}Apple simulators reach a local server at `http://127.0.0.1:8080`.
{% endif %}{% endif %}{% if "android" in RESOURCE_TARGETS %}
## Android

Start a test emulator. Put the Android Debug Bridge (`adb`) on the command path.
Replace the example serial with the one from `adb devices`.
The test stops and restarts only the generated application on that emulator.

```sh
export EWE_ANDROID_SERIAL=emulator-5554
ewe_ui run --target android --device "$EWE_ANDROID_SERIAL"
cargo test --manifest-path application/Cargo.toml --test acceptance -- --ignored --exact counter::android
```
{% endif %}{% if "ios" in RESOURCE_TARGETS %}
## Apple simulator

Install Xcode on macOS. Select a simulator identifier from `xcrun simctl list devices available`.
Replace the example value. Open the result bundle in Xcode to see the captures.
{% if HOST != "server" %}
The driver runs `ewe_ui task run app:prepare --target ios` before Xcode loads the application library.
Put `ewe_ui` on the command path or set `EWE_UI_BIN` to its absolute path.
{% endif %}
```sh
export EWE_IOS_UDID=SIMULATOR_IDENTIFIER
cargo test --manifest-path application/Cargo.toml --test acceptance -- --ignored --exact counter::ios
```
{% endif %}
