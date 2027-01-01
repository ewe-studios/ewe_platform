# Read a background command after a request deadline

Use an operator and a Linux guest that support background result retrieval.
Connect from the client machine with the credentials that start the command.
Keep the sandbox identifier and the execution identifier for the result request.

To check a disconnect from the command line, choose an unused execution identifier.
Start the command from the client machine. Press Ctrl-C after it prints `ready`.

```sh
exec_id=$(openssl rand -hex 8)
ewe_sandbox exec "$sandbox_id" --connect "$endpoint" --background \
  --exec-id "$exec_id" --execution-timeout 20 -- \
  /bin/sh -c 'echo ready; sleep 5; echo finished'
```

Use the result command below. To exercise a response deadline, use the generated client.

1. Open `Exec` with `background` enabled and a command execution limit.
2. Set a shorter remote procedure call (RPC) deadline on that request.
3. Wait for the `Started` event. Keep the command pending until the request deadline expires.
4. Expect `DeadlineExceeded`. The command continues within its original execution limit.
5. Let the command finish. Read the result from the client machine with the same credentials.

```sh
ewe_sandbox exec-result "$sandbox_id" "$exec_id" --connect "$endpoint"
```

The command streams the original standard output and standard error.
The final event reports its exit code or signal, an execution timeout, and any truncation.
A running command reports that it is still running. Read the result again after completion.
Only the authenticated command owner can read its background result.
The result stays available across an operator restart while the original guest stays running.
If a named external guest receives a new sandbox identifier, run `ewe_sandbox list --connect "$endpoint"`.
Use the current sandbox identifier and the original execution identifier to read the result.

The guest retains results for five minutes by default.
It keeps a bounded prefix of the output and reports truncation if that prefix omits any output.
A retained identifier can report an expired result. Older identifiers can leave the finite result table.
Stopping or replacing the guest releases its retained output.
Stop the sandbox from the client machine when you finish.

```sh
ewe_sandbox stop "$sandbox_id" --connect "$endpoint"
```

## Run the local check

Run this check on a Linux development host from the repository checkout.
It starts a guest service fixture with a private Unix socket.

```sh
cargo test --locked --profile uat -p foundation_sandbox --no-default-features \
  --features 'slave testing' --test mod -- slave::exec::background
```

The checks cover request deadlines, concurrent reads, owner isolation, cancellation, truncation, and expiry.
Dark Tower Linux passes all nine checks with the native Linux guest.
The fixture stops the guest and removes the temporary files when it ends.
See the [regression tests](../../../tests/slave/exec.rs).

## Check cancellation during launch and completion

From the client machine, send an `ExecSignal` request with signal 9 and the original execution identifier.
Use the same credentials and sandbox that started the invocation.
Read the result by its execution identifier as shown above.
If cancellation wins, the result reports the signal and the guest reaps the process.
If the process already exited, the result keeps its original exit status.

Run the [controlled race checks](../../../tests/slave/exec.rs) on a Linux development host.

```sh
cargo test --locked --profile uat -p foundation_sandbox --no-default-features \
  --features 'slave testing' --test mod -- slave::exec::background_cancellation_during
```

One check holds the launch reply after the guest has installed the real process handle.
It cancels and reaps the process before releasing the reply.
The other holds an output pipe open after the process exits.
It sends the signal before the guest publishes the terminal event and verifies the original exit code.
Both controlled checks pass on Dark Tower Linux.
The fixture releases its gates, stops the guest, and removes its files.

## Run the local Cloudflare check

On Apple Silicon, use Kiri and build the Worker and a Linux AMD64 guest from the same source.
Follow the [local Cloudflare fixture setup](../cloudflare/how-to-run-a-cloudflare-sandbox.md#private-services).
Set the Worker module, Wrangler, and private service image variables from that setup.
From the repository root, run:

```sh
EWE_CHECK_BACKGROUND_RESULT=1 node infrastructure/sandbox_worker/test/access-workload.mjs
```

On macOS, both local owners recover the original output and exit code after disconnect.
A foreign signed subject cannot read either result, including when it supplies a forged owner header.
The fixture stops both guests at the end.
