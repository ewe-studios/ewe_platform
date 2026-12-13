# component_explorer

Install Java 17 and the Android development kit. Use an Android emulator or connect a device.

Run your server for **component_explorer**, or use a compatible endpoint that you already host.

Change the server address with the `server` launch option.
The emulator reaches the development computer at `10.0.2.2`.
The app permits Hypertext Transfer Protocol (HTTP) to that address in both builds. Use Hypertext Transfer Protocol Secure (HTTPS) for other addresses.
The screen requests the native representation from `GET /` by default.
The read-only launcher requires a local SDK candidate with the negotiated index API.
See the [mobile SDK release issue](https://github.com/ewe-studios/ewe_platform/issues/1731).
Use the `index_path` launch extra to select a different view route.
For the language case, pass `--es index_path /language/focused-command`.
Pass `--es server_actions component_catalog,open_language,change_language,refresh_language_files,open_language_file` to enable its actions.

Build and install the application. Set `device` to the selected device identifier.
Start the activity with the Android Debug Bridge (adb).

```sh
./gradlew :app:installDebug
adb -s "$device" shell am start -n io.ewe.examples.componentexplorer/.MainActivity \
  --es server http://10.0.2.2:8191 \
  --es index_path /language/focused-command \
  --es server_actions component_catalog,open_language,change_language,refresh_language_files,open_language_file
```

The application imports `io.github.ewe-studios:ewe-ui:0.1.2`. The package renders the controls.

## Launch artwork

Replace `../public/icon.png` with an opaque square image. Replace `../public/splash.png` with a centered image.
Set the light and dark background colors in `../public/launch-theme.toml`. Rebuild to package the updated files.

## Application resources

Declare shared files in `../application/resources.toml`.
The project build runs Cargo before packaging the bundle or application assets.
Install Rust and Cargo before the first project build.
The sample includes a shared title, a generated version, and a browser-only script.
Use the same logical name when reading a file on each platform.

## Sign a release

Set `EWE_ANDROID_KEYSTORE` to the private keystore file.
Set `EWE_ANDROID_KEY_ALIAS`, `EWE_ANDROID_STORE_PASSWORD`, and `EWE_ANDROID_KEY_PASSWORD` in the environment.
Run `ewe_ui build --target android --release` from the application root.
