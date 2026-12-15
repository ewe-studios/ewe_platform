# Check a background command after a request deadline

Use the generated sandbox client on the native Linux execution host.
Connect to the guest through its private owner socket. The socket limits access to the host account that owns it.
The current command-line interface does not expose the background flag.

1. Open `Exec` with `background` enabled and a command execution limit.
2. Set a shorter deadline on the remote procedure call (RPC).
3. Wait for the `Started` event. Keep the command pending until the request deadline expires.
4. Expect `DeadlineExceeded`. Use a new request on the same private owner socket.
5. Let the original command finish. Use `FileRead` to read a result that the command saved inside the guest.

A separate command can finish while the first command waits.
The owner can read a file the command writes after the first request expires.
The service does not replay the original standard output or exit event to a new request.

## Run the local check

Run this check on a Linux development host from the repository checkout.
It starts a local guest service fixture and uses an owner-only Unix socket.

```sh
cargo test --locked --profile uat -p foundation_sandbox --no-default-features \
  --features 'slave testing' --test mod -- \
  background_command_keeps_its_execution_budget_after_request_deadline
```

The check expects a request deadline error, an independent exit result, and a saved result from the original command.
The fixture stops the guest service and removes its files when the check ends.
Both background command checks pass on Dark Tower Linux.
See the [regression test](../../tests/slave/exec.rs).
