# Learnings: agent RPC and native

## Build and test environment

- The CI container `ewestudios/ewe-platform-ci:linux-amd64-musl` runs under
  emulation on an arm64 Mac. `PTRACE_GETREGS` returns `EIO` there. Every ptrace
  spawn test then fails with the same symptom as issue #829: the tracer stops,
  the child runs on untraced and the notification pipe closes. Use the
  "Diagnose one test" workflow for a native amd64 Linux kernel.
- The container starts again for each `docker run`. Mount a persistent
  `CARGO_HOME` at `/opt/rust/cargo` and a target directory, or each run
  downloads the registry index again.

## Compiler and macro behaviour

- `#[tracing::instrument]` fails on a method that returns a boxed future with an
  elided lifetime when the future also borrows the arguments. The macro ties the
  return lifetime to `&self`. On the pinned `nightly-2026-09-20` this is a hard
  error (13 of them in `durable_file.rs`).
- Naming the lifetimes does not fix it: the impl then contradicts the trait's
  elided signature (`E0803`).
- The working form creates the span by hand, enters it for the synchronous work
  and attaches it to the returned future with `tracing::Instrument`.

## Context injection

- `Ctx::insert<T>` requires a sized `T`, so a trait object cannot be an entry.
  A host that injects a trait object wraps it in a named type. The archive uses
  `ArchiveSealer` for `Arc<dyn KeySealer>`.
- A side-effect source that a host has not configured must answer a typed error.
  The archive returns `AgentRpcError::ArchiveSealerMissing`; it never writes
  plain records.

## Cargo target directories

- Cargo resolves `CARGO_TARGET_DIR` for each invocation. A task that runs Cargo
  in several directories must resolve the value once, against the package
  manifest, and pass the absolute path down.
- The compiler's JSON messages name each artifact. A consumer reads the path
  from the message instead of guessing `<target>/<triple>/<profile>/<name>`.
