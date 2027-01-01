# Build an image on a sandbox host

Use a native Unix operator build with image building and workload delivery.
On the build host, start the sandbox control service with its owner-only Unix socket.
Run these commands on the same host with a project that contains a Sandboxfile.

```sh
operation=$(openssl rand -hex 16)
ewe_sandbox image build-remote --connect unix:/path/to/control.sock \
  --operation "$operation" ./my-project
ewe_sandbox image build-result --connect unix:/path/to/control.sock \
  "$operation"
```

Use one 32-character lowercase hexadecimal identifier for each build.
Submission prints the identifier after the service accepts the complete context.
The result command prints the image key when the build ends.
Disconnecting the result reader leaves the accepted build running.
The service rejects changed input for that identifier.
Only the original caller can read or cancel the operation.

## Recover an accepted build

Use an operator with task history support on the build host. Open the same
control socket and use the build task identifier from `list`.

```sh
ewe_sandbox tasks --connect unix:/path/to/control.sock list --type build
ewe_sandbox tasks --connect unix:/path/to/control.sock show <task-id>
ewe_sandbox tasks --connect unix:/path/to/control.sock resume <task-id>
```

The history shows the build receipt and each confirmed state. Resume reads the
original accepted result. Retry also reads the original receipt. Both leave
the accepted build and its input unchanged. To stop an active build, use
`tasks --connect unix:/path/to/control.sock cancel <task-id>`.

If the control service has no task history, use `image build-result` with the
original receipt. Use `image build-cancel` to stop that receipt.

```sh
ewe_sandbox image build-cancel --connect unix:/path/to/control.sock \
  "$operation"
```

The service removes the staged input when the build ends.
Use `ewe_sandbox image rm <image-key>` on the build host when you no longer need the image.
The local `ewe_sandbox image build` command keeps its caller-owned lifetime.
See the [controlled service test](../../../tests/sandboxfile/service.rs).

The controlled listener test passes on Dark Tower Linux and Apple Silicon macOS.
It verifies reconnect, retry, explicit cancellation, execution timeout, and service restart.
The macOS fixture runs the task commands on a real Unix listener. It checks
caller scope, changed input, and recovery after loss of a client response.
See the [task recovery guide](how-to-recover-a-sandbox-task.md).
