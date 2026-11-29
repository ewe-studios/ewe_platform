# Set 2: Wasm, HTTP and valtron

Owner branch: `fix/ws-wasm`. Related specs: 29, 85, 92.

| Issue | Severity | Problem | State |
|---|---|---|---|
| #699 | high | The valtron task runner lost compilation and child cleanup | open |
| #1084 | high | The HTTP request logger prints query values when query logging is disabled | open |
| #1199 | high | The provider fault-injection tests are SIGKILLed with slow-poll warnings | open |

## #699: the valtron task runner

The task runner lost two guarantees: it must compile, and it must clean up its children.

Steps:
1. Read the issue and the failing cases. Name what regressed.
2. Restore the compile path and the child cleanup. A child must be reaped on every exit path,
   including a panic and a drop.
3. Prove with a test that fails on the current code: a child is gone after the runner stops; the
   crate builds for each target the CI runs.

## #1084: the query leak in the logger

The logger prints query values even when query logging is disabled. That can put a token in a
log.

Steps:
1. Reproduce with a request whose query holds a secret and logging off.
2. Redact at the one place that formats the URI. Keep the path, the method and the status.
3. Prove with a test: the secret never appears; with logging on, the query appears only when the
   configuration allows it.

## #1199: the flaky fault-injection tests

The tests die with `SIGKILL` and slow-poll warnings. The runtime kills a task that holds the
thread too long.

Steps:
1. Reproduce on Linux with the crate's test command. Record the warning and the poll that
   takes long.
2. Find the blocking or spinning poll. It is the same class as the wasm spin: a loop that does
   not park.
3. Fix the poll; remove the ignore or the opt-out that hides it. Do not raise a timeout as the
   fix.
4. Prove: the tests pass 20 runs in a row, and the warnings are gone.

## Finish

Commit and push each fix. Update the table with the commit and the evidence. Merge the branch
through its own pull request.
