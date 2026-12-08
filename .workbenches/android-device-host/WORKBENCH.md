# Android native library integration with dadb

The goal is to add host device control to the Android tooling for `foundation_ui_native`.
Our Kotlin library will adapt device operations from `dadb`. Rust `Screen` will use the same selected device for each operation.
The owner requests a featureless specification while the team compares the two host modes.

## Integration scope

- Provide a reusable host component alongside the [Android libraries](../../mobile/android/).
- Let the [Rust screen driver](../../backends/foundation_ui_native/src/tasks/device/android.rs) use a handle for one selected emulator or phone.
- Expose shell commands, exit status, binary uploads, and binary downloads through that handle.
- Let Rust choose how it starts the Kotlin code for a session.

The Kotlin component runs on the development computer. The exact module name and default host mode remain open.

## Question

How can a Rust host call Kotlin to control one selected Android device?

## Scope

Study two ways to run the same Kotlin device library.

- Load a Java Virtual Machine (JVM) inside the Rust process.
- Start one Kotlin helper process for the test session.

Trace two calls to the same device. Include a binary transfer and a device error.
Identify which process owns the connection and which component closes it.
Check startup, cancellation, packaging, and support on Linux, macOS, and Windows.

## Review

The worker reports local observations and cites the runtime documentation.
The coordinator reviews those observations and presents them to the owner.
The owner reviews the findings before the coordinator records design decisions.

## Agreed comparison

Run the same Kotlin operation through both Rust hosts on one selected emulator.
Read the visible greeting, transfer binary data, and confirm that a disconnect reaches the caller.
When the final owning Rust handle drops, its Drop implementation must terminate and reap its helper.
Verify cleanup with a live helper during a blocked operation.
