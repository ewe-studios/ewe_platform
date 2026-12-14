# component_explorer

Open `component_explorer.xcodeproj` in Xcode. Select an iPhone simulator and the `component_explorer` scheme.

Set `EWE_SERVER` in the scheme environment. The default address is `http://127.0.0.1:8080`.
The debug build declares a Hypertext Transfer Protocol (HTTP) exception for `127.0.0.1`. Use Hypertext Transfer Protocol Secure (HTTPS) for other addresses.
Run the scheme. The screen requests the native representation from `GET /` by default.
This generated project uses the checkout Swift package for the negotiated index API.
See the [mobile SDK release issue](https://github.com/ewe-studios/ewe_platform/issues/1731).
Set `EWE_INDEX_PATH` to select a different view route.
Set `EWE_INDEX_PATH=/language/focused-command` to open the command case.
Set `EWE_SERVER_ACTIONS=component_catalog,open_language,change_language,refresh_language_files,open_language_file` to enable the case actions.
See the [explorer launch guide](../README.md) for the service address and simulator commands.

Run your server for **component_explorer**, or set `EWE_SERVER` in the Xcode scheme to a compatible endpoint you already host.

Build from a shell with Xcode selected. Use the assigned worktree for the build output.
Link `../application/target` to the worktree Cargo target before the resource build.

```sh
workspace=$(git rev-parse --show-toplevel)
DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer \
  xcodebuild -project component_explorer.xcodeproj -scheme component_explorer \
  -destination 'generic/platform=iOS Simulator' -jobs 2 \
  -derivedDataPath "$workspace/.artefacts/component-explorer-ios" build
```

The checkout provides the EweUI library that renders the controls.

## Launch artwork

Replace `../public/icon.png` with an opaque square image. Replace `../public/splash.png` with a centered image.
Set the light and dark background colors in `../public/launch-theme.toml`. Rebuild to package the updated files.

## Application resources

Declare shared files in `../application/resources.toml`.
The project build runs Cargo before packaging the bundle or application assets.
Install Rust and Cargo before the first project build.
The sample includes a shared title, a generated version, and a browser-only script.
Use the same logical name when reading a file on each platform.
