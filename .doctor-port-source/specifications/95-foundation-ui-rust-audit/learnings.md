# Specification 95 learnings

## 29 November 2026

Read the configured feature recipes as Cargo options. Some recipes disable default features.
Cargo serializes builds that share the UAT target. Several command runners can wait on one active build.
The direct Reactor lint exposes the same error pattern as the dependent crate lint.
A public starter build, a test suite, and a quiet Rust check cover distinct requirements.

## 30 November 2026

Inspect each command in the job transcript before adding it to the audit.
A job can run one default lint and several optional feature tests.
A successful Cargo command can report warnings from a dependency's native build.

## 30 November 2026

The platform Cargo commands can exit zero when third-party compiler output contains warnings.
The audit checks that output before it records a pass.
The pinned model headers use internal helpers that the Rust bindings do not call.
The compiler can mark those dependency directories as system headers while it checks both shims.
The model prompt batch must fit the configured decode limit before the shim submits it.

The virtual file system task waits for either an event or its stop signal.
Erasing both signal types before joining them loses their thread-safe type information.
The task keeps the two concrete types and registers the waker with both signals.

The Mach kernel rewrites a message header and its descriptors when it delivers the message.
The sender sets outgoing rights before forwarding that message.
The native regression checks a large receive buffer and two transfers of one shared memory region.

A library-only lint can pass while an integration test uses invalid narrowing casts.
The hosted package job lints all targets. The ConnectRPC test uses the same wire helpers as generated messages.

A child can close its private input pipe before the parent writes configuration.
The task needs the child exit status to distinguish a remote connection failure.
A successful child still reports the failed input write.

The single-thread executor guard has no destructor. The multi-thread guard has one.
A lexical scope preserves teardown order for both guard types.
The exact preload commands run before the lint of all test targets.
A failing test lint can then leave the exact command results available for review.
