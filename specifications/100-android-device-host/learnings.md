# Findings

The production Kotlin module uses the same adapter for the helper and embedded entry points.
Maven Central supplies Dadb 2.0.0. The earlier paired probe used a later source commit.
The published library passes the production helper's standard stream, transfer, and package checks.
See [the Dadb release artifact](https://central.sonatype.com/artifact/dev.mobile/dadb/2.0.0).

The production wire check observes separate output and error streams and a nonzero exit status in both connection modes.
The focused Rust check receives end of file from the helper after the owner's destructor kills and reaps it.
The production Rust integration tests show that the embedded runtime can close a blocked shell and open another session.
The helper test observes the child exit immediately after final owner drop, even with a shell reader active.
Both Rust modes report a failed request when the selected connection ends. Later requests cannot select a different device.
