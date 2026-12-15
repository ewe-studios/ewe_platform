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
Retry with the original input and identifier to recover a lost acceptance response.
The service rejects changed input for that identifier.
Only the original caller can read or cancel the operation.

```sh
ewe_sandbox image build-cancel --connect unix:/path/to/control.sock \
  "$operation"
```

The service removes the staged input when the build ends.
Use `ewe_sandbox image rm <image-key>` on the build host when you no longer need the image.
The local `ewe_sandbox image build` command keeps its caller-owned lifetime.
See the [controlled service test](../../tests/sandboxfile/service.rs).

The controlled listener test passes on Dark Tower Linux and Apple Silicon macOS.
It verifies reconnect, retry, explicit cancellation, execution timeout, and service restart.
