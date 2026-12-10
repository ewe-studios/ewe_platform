# Run an agent in a Firecracker guest

See the [operator how-to](../../backends/foundation_sandbox/docs/guides/how-to-run-guests-with-a-selected-kernel.md) for direct commands and expected results.

Build a Docker base, an ext4 guest image, and a Linux kernel. The agent uses a
local fixture that returns a predictable reply without a provider account.

Use a native Linux AMD64 host with Docker, Firecracker access to `/dev/kvm`, the
Linux kernel build tools, and `mkfs.ext4`. From this directory, run:

```sh
./build.sh
```

The Dockerfile installs Python and builds the agent service and client.
`Kernelfile` builds the kernel. `Sandboxfile` adds the fixture and manifest
to the Docker base and exports `builds/guest.ext4`.

The script builds matching sandbox tools in Docker. Set `AGENT_SANDBOX` to
use an installed operator that supports `kernel build` and Sandboxfile
`ADD`. Use that operator for the run command too. Released version 0.0.8
does not support this walkthrough.

Boot the AMD64 guest and start the service in the foreground:

```sh
export EWE_SANDBOX_SLAVE="$PWD/builds/tools/agent_sandbox-guest"
./builds/tools/agent_sandbox run --driver firecracker \
  --kernel ./builds/amd64/vmlinux --rootfs ./builds/guest.ext4 \
  -- /opt/agent-demo/start-service.sh example
```

The service listens on guest loopback port 7443. Press Ctrl+C to stop it.

The separate acceptance entry point exercises two guests and verifies their
streamed replies, isolation, and shutdown.
