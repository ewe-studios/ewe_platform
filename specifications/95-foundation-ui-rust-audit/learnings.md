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
