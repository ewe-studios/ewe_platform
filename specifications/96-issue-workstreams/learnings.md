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

## The traced-child race (#829)

- The whole `ptrace_vfs` suite failed at attempt 1 of 100 on native amd64 with
  `cat: /virtual/hello.txt: No such file or directory`. The tracer reported no
  error. The `openat` of the virtual path was passed through, so `cat` read the
  real filesystem. The mount table is constant; the tracee memory read that
  resolves the path is the only transient step. On a non-root host the memory
  read for a fork child is denied (issue #1393).
- The dup2 scenario failed when its `slot` fd reached 10 or more. Dash, the
  container's `/bin/sh`, parses `exec 27<file` as the command `27` and exits
  127. The test chose `slot = max(pipe fds) + 1`, and the parallel suite pushes
  the pipe fds above 9. The child then exits before its first redirection and
  the notification pipe closes: the reported symptom. Bash accepts multi-digit
  descriptors, so the scenario uses `/bin/bash`.
- Retry `process_vm_readv` and `process_vm_writev` on `EINTR`. For a stopped,
  attached tracee every other errno is a real failure.
- A tracer error must never leave the child running untraced. Keep a bounded
  trace of the last filesystem syscalls and the exec, fork, signal and exit
  events, and print it from the test on failure. The trace named the dash error
  in one run.

## Cargo target directories

- Cargo resolves `CARGO_TARGET_DIR` for each invocation. A task that runs Cargo
  in several directories must resolve the value once, against the package
  manifest, and pass the absolute path down.
- The compiler's JSON messages name each artifact. A consumer reads the path
  from the message instead of guessing `<target>/<triple>/<profile>/<name>`.
