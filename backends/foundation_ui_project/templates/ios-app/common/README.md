# {{ PROJECT_NAME }}

Open `{{ PROJECT_NAME }}.xcodeproj` in Xcode. Select an iPhone simulator and the `{{ PROJECT_NAME }}` scheme.
{% if HOST == "on-device" %}
Install Rust and Xcode. Add the Rust targets before the first build.
On an Intel Mac, use `x86_64-apple-ios` for the simulator.
{% if not COMPOSED %}The library build script uses Python 3 to read Cargo artifact messages.{% endif %}

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
{% if COMPOSED %}cd ..
ewe_ui build --target ios{% else %}./build-rust.sh{% endif %}
```

Run the scheme. Tap **Increment**. The count increases on the device.
Change the `increment` action in {% if COMPOSED %}`../native-core/src/lib.rs`{% else %}`rust/src/lib.rs`{% endif %}. Run the script again after each Rust change.
{% else %}
Set `EWE_SERVER` in the scheme environment. The default address is `http://127.0.0.1:8080`.
The debug build declares a Hypertext Transfer Protocol (HTTP) exception for `127.0.0.1`. Use Hypertext Transfer Protocol Secure (HTTPS) for other addresses.
Run the scheme. The screen requests the native representation from `GET /` by default.
The read-only launcher requires a local SDK candidate with the negotiated index API.
See the [mobile SDK release issue](https://github.com/ewe-studios/ewe_platform/issues/1731).
Set `EWE_INDEX_PATH` to select a different view route.
For the action-backed Todo sample, set `EWE_INDEX_PATH=/open-count` and `EWE_SERVER_ACTIONS=refresh_count`.
Tap **Refresh** in that sample to send `server:refresh_count`.
Change the initial route and action in `App/App.swift`.

Run your server for **{{ PROJECT_NAME }}**, or set `EWE_SERVER` in the Xcode scheme to a compatible endpoint you already host.
{% endif %}
Build from a shell with Xcode selected.

```sh
xcodebuild -project {{ PROJECT_NAME }}.xcodeproj -scheme {{ PROJECT_NAME }} -destination 'generic/platform=iOS Simulator' build
```

The application imports EweUI {{ VERSION }}. EweUI renders the controls.

{% if COMPOSED %}## Launch artwork

Replace `../public/icon.png` with an opaque square image. Replace `../public/splash.png` with a centered image.
Set the light and dark background colors in `../public/launch-theme.toml`. Rebuild to package the updated files.

{% endif %}## Application resources

Declare shared files in `{{ RESOURCE_PACKAGE }}/resources.toml`.
The project build runs Cargo before packaging the bundle or application assets.
Install Rust and Cargo before the first project build.
The sample includes a shared title, a generated version, and a browser-only script.
Use the same logical name when reading a file on each platform.
