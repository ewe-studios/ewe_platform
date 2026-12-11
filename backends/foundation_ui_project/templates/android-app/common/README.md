# {{ PROJECT_NAME }}

Install Java 17 and the Android development kit. Use an Android emulator or connect a device.
{% if HOST == "on-device" %}
Install the Android Native Development Kit (NDK) and set `ANDROID_NDK_HOME` to its directory.
Install Rust and build the application library.
{% if not COMPOSED %}Install Python 3 for the library build script.{% endif %}

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
{% if COMPOSED %}cd ..
ewe_ui build --target android{% else %}./build-rust.sh{% endif %}
```

The application stores its count on the device. Change the `increment` action in {% if COMPOSED %}`../native-core/src/lib.rs`{% else %}`rust/src/lib.rs`{% endif %}.
Run the script again after each Rust change.
{% else %}
Run your server for **{{ PROJECT_NAME }}**, or use a compatible endpoint that you already host.

Change the server address with the `server` launch option.
The emulator reaches the development computer at `10.0.2.2`.
The app permits Hypertext Transfer Protocol (HTTP) to that address in both builds. Use Hypertext Transfer Protocol Secure (HTTPS) for other addresses.
The screen requests the native representation from `GET /` by default.
The read-only launcher requires a local SDK candidate with the negotiated index API.
See the [mobile SDK release issue](https://github.com/ewe-studios/ewe_platform/issues/1731).
Use the `index_path` launch extra to select a different view route.
For the action-backed Todo sample, pass `--es index_path /open-count --es server_actions refresh_count`.
Tap **Refresh** in that sample to send `server:refresh_count`.
Change the route and action in `MainActivity.kt`.
{% endif %}
Build and install the application. Start the activity with the Android Debug Bridge (adb).

```sh
./gradlew :app:installDebug
adb shell am start -n {{ APP_ID }}/.MainActivity{% if HOST == "server" %} --es server http://10.0.2.2:8180/{% endif %}
```
{% if HOST == "on-device" %}
Tap **Increment**. The count increases without a network connection.
{% endif %}
The application imports `{{ MAVEN_GROUP }}:ewe-ui:{{ VERSION }}`. The package renders the controls.

{% if COMPOSED %}## Launch artwork

Replace `../public/icon.png` with an opaque square image. Replace `../public/splash.png` with a centered image.
Set the light and dark background colors in `../public/launch-theme.toml`. Rebuild to package the updated files.

{% endif %}## Application resources

Declare shared files in `{{ RESOURCE_PACKAGE }}/resources.toml`.
The project build runs Cargo before packaging the bundle or application assets.
Install Rust and Cargo before the first project build.
The sample includes a shared title, a generated version, and a browser-only script.
Use the same logical name when reading a file on each platform.

{% if COMPOSED %}## Sign a release

Set `EWE_ANDROID_KEYSTORE` to the private keystore file.
Set `EWE_ANDROID_KEY_ALIAS`, `EWE_ANDROID_STORE_PASSWORD`, and `EWE_ANDROID_KEY_PASSWORD` in the environment.
Run `ewe_ui build --target android --release` from the application root.
{% endif %}
