# Remote action starter

Open `Starter.xcodeproj` in Xcode. The app requests version 0.1.2 of the `EweUI` library from the `ewe_platform` repository.
Swift Package Manager checks the native archive checksum when it downloads the package.
The starter has no App Intents. Its target skips App Intents metadata extraction.
Remove `LM_SKIP_METADATA_EXTRACTION` from both target configurations if the app adds App Intents.

The app reads `/open-count` for its first frame. Refresh sends `server:refresh_count` to `/action`.
The server returns a replacement for the count view.

Set the server address in `App/App.swift`. Run the example server at port 8080 to use the default address.
The simulator uses the Mac loopback address. Use a reachable network address on an iPhone.

From the repository root, run `platform task run native:release:test-ios-starter` to verify a published version.
Pass `--local-package /path/to/swift-package` to test with a local Swift package.
Pass `--candidate /path/to/signed-candidate` to test a version after publication.
The test uses a temporary copy of the project. The checked-in project keeps its public package reference.
