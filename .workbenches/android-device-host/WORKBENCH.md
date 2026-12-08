# Android device control from Rust

The owner requests research before feature design.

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
