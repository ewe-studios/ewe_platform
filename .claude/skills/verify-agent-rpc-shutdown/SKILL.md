---
name: verify-agent-rpc-shutdown
description: "Model-check the agent-RPC turn shutdown wake handshake with loom. Use when you change TurnShutdown, the register/fire order, or turn wake paths in foundation_ai_agentrpc."
---

# Verify agent-RPC shutdown wake

**Property.** Once `TurnShutdown::fire()` returns, every turn that registers during or after the fire must see the fired flag or have its waker drained.
No registered waker stays asleep.

**Harm.** A turn that misses the wake never sends its terminal event.
The registry aborts the session after the grace period.
The client sees a dropped stream instead of a typed failure.
A retry can run the turn twice.

## What this check covers

- The register/fire handshake in `backends/foundation_ai_agentrpc/src/core/turn.rs`.
- One `TurnShutdown` instance.
- Two tasks: one turn registers a waker; one shutdown fires the signal.
- The waker list models each waker as an identifier.
  `will_wake` is treated as equality, which is how `register` uses it.

What it does not cover:

- Executor scheduling.
- The `Ctx` timer.
- The registry's `TurnActivity` condition variable.
- More than two tasks or more than one `TurnShutdown`.

## Code under test

| Path | Lines | Role |
| --- | --- | --- |
| `backends/foundation_ai_agentrpc/src/core/turn.rs` | 46-48 | `fired: AtomicBool` and `wakers: Mutex<Vec<Waker>>`. |
| `backends/foundation_ai_agentrpc/src/core/turn.rs` | 61-71 | `fire()`: swap the flag, then lock and drain. |
| `backends/foundation_ai_agentrpc/src/core/turn.rs` | 81-90 | `register()`: check `is_fired()` before the lock, then push. |
| `backends/foundation_ai_agentrpc/src/core/turn.rs` | 403 | `GuardedTurn` registers `cx.waker()` on each `Pending` poll. |
| `backends/foundation_ai_agentrpc/src/core/registry/local.rs` | 447-453 | The shutdown driver. |
| `backends/foundation_ai_agentrpc/src/host/native/listener.rs` | 381-389 | The native wiring. |
| `backends/foundation_ai_agentrpc/tests/native_shutdown_tests.rs` | 179-213 | The existing shutdown test. It fires before the first poll, so it misses the race. |

## Tool

Use loom 0.7.2.
It exhaustively checks the interleavings of `AtomicBool` and `Mutex` operations.
The state space here is small.
The crate source is already in the local registry cache, so the check runs offline.

Why not the alternatives:

- Kani is not installed.
- Miri is not installed for the pinned toolchain.
- TLA+ is not in the repository.
  This check is a two-primitive handshake, not a cross-task protocol.

## Run the model check

The harness is a standalone crate.
It has its own `[workspace]` table, so it does not join the repository workspace.

```sh
cd .claude/skills/verify-agent-rpc-shutdown/harness
cargo test --test shutdown_race
```

This test uses the fixed ordering. It must pass.

```sh
cargo test --test current_race
```

This test uses the ordering in the code at authoring time.
Under loom it must fail with a counterexample.
That failure is the finding.
Do not weaken the assertion to make it pass.

Cargo uses the shared target directory from your user configuration.
Wait for the lock.

## Read a counterexample

loom prints a schedule.
Read it in the code's words:

1. The turn task calls `register`.
2. `register` reads `is_fired() == false` before it takes the lock.
3. The shutdown task calls `fire`. It sets the flag and drains an empty waker list.
4. The turn task takes the lock and pushes its waker.
5. Nothing drains the list again. The waker stays asleep.

Compare each step with `turn.rs:81-90` and `turn.rs:61-71`.

A real bug: the code matches the steps.
Report it with the file and the line.

A modeling error: the code already checks the flag under the lock, or `fire` drains again.
Update the model. Do not report a bug.

## The fix shape

Take the lock first.
Then check `fired` while you hold it.
Push only when the flag is false.

This makes the claim at `turn.rs:81-82` true: a signal that fires before the registration wakes the waker at once.

## Run against the real code

The model proves the handshake, not the compiled crate.
To check the real code:

1. Add `loom = "0.7.2"` to the `foundation_ai_agentrpc` dev-dependencies.
2. In `turn.rs`, alias the sync types under `cfg(loom)`:
   - `loom::sync::atomic::AtomicBool` and `loom::sync::Mutex` when `loom` is set.
   - `std::sync::atomic::AtomicBool` and `std::sync::Mutex` otherwise.
3. Move the handshake into a loom test under `backends/foundation_ai_agentrpc/tests/`.
   Register it in the crate's `tests/mod.rs`, in the same style as `native_shutdown_tests`.
4. Run `RUSTFLAGS="--cfg loom" cargo test -p foundation_ai_agentrpc --test <name>`.

Step 3 follows the project rule: tests live in `tests/`, never inline.
The production path must not change for a normal build.

## Coverage record

- Verified property: the register/fire wake handshake.
- Covered code: `TurnShutdown::{new, fire, is_fired, register}` in `turn.rs`.
- Authoring commit: `7275757e7`, the session snapshot.
  This check has not run, so it is not confirmed at any commit.
- Last confirmed: none.

Move the sync commit forward only after you run the check and confirm that the covered lines still match the model.

## Update the check

When `turn.rs` changes:

1. Open `turn.rs` and compare the register/fire order with `harness/src/lib.rs`.
2. Update the model and the mapping table.
3. Run both tests.
4. Record the new sync commit.

Do not update the model to match a bug.
Report the bug first.

## Status

Draft. The author wrote the harness but did not run it.

Next agent: run `shutdown_race` and `current_race`.
Confirm that one passes and one fails.
Then record the result here.
