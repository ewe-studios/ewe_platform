# Verification status

The research worker ran both Rust hosts against the same Kotlin device code on an Apple Silicon Mac.
Both hosts selected emulator-5562, read the visible greeting, and transferred 131,072 bytes in each direction.
The downloaded bytes matched the uploaded bytes.
Both hosts reported connection loss during an active shell request. Subsequent attempts retained the original selection.
The helper test dropped the Rust owner during a blocked call. Rust terminated and reaped the child, and the waiting caller returned.

These observations cover the research probes. Production integration and Linux and Windows verification remain open.
The probes used the host Android Debug Bridge server. Direct connections and physical phones still need comparison.

The reproduction instructions and logs are local files in this worktree under `.artefacts/android-device-host/paired/`.

Both probes also passed after transfer to the Spec 100 worktree.
The reproduction uses a local copy of the exact Hello application package.
The fixture shut down its headless test emulator after the run.
The separate demonstration emulator still showed its application.
See `jni-relocated.log` and `child-relocated.log` beside the earlier results.

The owner approves the [implementation plan](plan.md). The Android worker starts implementation in this worktree.

## Implementation

The Gradle build creates the host archive and the interactive test application.
The host archive uses published Dadb 2.0.0 and Okio 3.18.1.
A wire check of the production helper reports separate shell streams and remote exit status 7.
The same check transfers 131,072 exact bytes and installs and launches the test application.
These checks use only the fixture's headless Android emulator.

The production bridge passes the shell and binary transfer checks through direct and server connections.
The server check also reads the fixture's screen, taps its button, and observes the changed greeting.
A focused Rust check drops the production helper while a device shell blocks. It confirms that Rust reaps the process.
The full Rust integration suite passes five tests on the Apple Silicon Mac with the headless emulator.
Both runtimes transfer exact bytes and activate the same control through the public `Screen` driver.
Both runtimes retain the device selection after a forced disconnect.
The embedded runtime releases a blocked call and keeps the Java Virtual Machine (JVM) available for the next session.
The helper destructor kills and reaps its child before it returns.
See `.artefacts/android-device-host/full-rust.log` for the local test receipt.

Linux, Windows, and physical Android devices remain unverified.
