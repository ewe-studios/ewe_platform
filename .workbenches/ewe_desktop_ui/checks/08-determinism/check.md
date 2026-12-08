---
id: determinism
trigger: after-feature
order: 08
scope: the feature executable specification
severity: high
---

# Check 08: The specification is deterministic

## Purpose

Fail when the executable specification depends on data from an earlier run,
fails in parallel, or waits with a sleep.

Each test creates its own data. The DSL aliases each value. The same test must
pass twice against the same system. Tests must pass in parallel.

## Falsifies

The claim that the feature specification passes on its own data, twice, and in
parallel.

## Limitation

The two `cargo test` runs start a new process. For a long-lived or remote system,
both runs use the same system. For an in-process driver, each run starts a new
system, so the second run proves only that a fresh system passes.

The parallel run always exercises shared process state.

For an in-process driver, add a same-process repeat test. It runs the
specification twice against one shared system:

```rust
#[test]
fn specification_passes_twice_on_one_system() {
    let system = Arc::new(Mutex::new(AcmeState::new()));
    let mut first = OwnershipSpec::new(SharedDriver::new(system.clone()));
    first.run();
    let mut second = OwnershipSpec::new(SharedDriver::new(system));
    second.run();
}
```

`run` is the method that `#[specification]` generates. The driver shares the
system. Adapt the state and the driver to the feature. Alternatively, run this
check against the deployment.

## Prerequisites

- The feature has a locked executable specification.
- The test target runs without external services, or uses stubs.
- The worktree is clean.

## Commands

Run from the repository root:

```bash
.workbenches/ewe_desktop_ui/checks/08-determinism/check.sh <crate> <test-target>
```

The test target is the file name of the specification, without `.rs`. For
`tests/ownership_spec.rs`, use `ownership_spec`.

Pass the tests directory as the third argument when it is not `tests`:

```bash
.workbenches/ewe_desktop_ui/checks/08-determinism/check.sh <crate> <test-target> <tests-directory>
```

For an in-process driver, the script requires the
`specification_passes_twice_on_one_system` test and runs it. For a long-lived or
remote system, pass `--remote` to skip that test:

```bash
.workbenches/ewe_desktop_ui/checks/08-determinism/check.sh <crate> <test-target> --remote
```

## Expected observation

- exit code `0`
- `determinism: two runs, a parallel run, and a same-process repeat passed; no sleeps`
- with `--remote`: `determinism: two runs and a parallel run passed; no sleeps`

## Failure meaning

- The first run passes and the second fails: the test shares data. Add an alias
  and a new isolation entity. Do not clean up after the test.
- The parallel run fails: two tests share an alias or a fixed value. Make the
  alias unique in the run.
- `sleep found`: replace the sleep with a wait for the concluding event. Await a
  future or a stream inside a timeout. Poll the state only when the system gives
  no event.
- `no specification_passes_twice_on_one_system test`: add the same-process
  repeat test from the Limitation section, or use `--remote` for a long-lived
  system.
- Both runs pass alone but the parallel run fails: check resource contention
  (two tests bind the same port, file, or lock), SUT concurrency, a version
  mismatch between driver and system, and environment drift. Make each cause
  explicit in the test data or the setup.

## Evidence for the fresh agent

Return the command, the exit code, the full output of each run, and the failing
test.
