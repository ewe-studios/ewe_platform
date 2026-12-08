# Verification status

The research worker ran both Rust hosts against the same Kotlin device code on an Apple Silicon Mac.
Both hosts selected emulator-5562, read the visible greeting, and transferred 131,072 bytes in each direction.
The downloaded bytes matched the uploaded bytes.
Both hosts reported connection loss during an active shell request. Subsequent attempts retained the original selection.
The helper test dropped the Rust owner during a blocked call. Rust terminated and reaped the child, and the waiting caller returned.

These observations cover the research probes. Production integration and Linux and Windows verification remain open.
The probes used the host Android Debug Bridge server. Direct connections and physical phones still need comparison.

The reproduction instructions and logs are local files in this worktree under `.artefacts/android-device-host/paired/`.
