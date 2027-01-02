# Run an agent in a Firecracker guest

See the [operator how-to](../../docs/guides/local/how-to-run-guests-with-a-selected-kernel.md) for direct commands and expected results.

Build a Docker base, an ext4 guest image, and a Linux kernel. The agent uses a
local fixture that returns a predictable reply without a provider account.

Use a native Linux AMD64 host with Docker, Firecracker access to `/dev/kvm`, the
Linux kernel build tools, and `mkfs.ext4`. The image build needs administrator
access to create a temporary Firecracker jail and a delegated control group.
From this directory, run:

```sh
./build.sh
```

The Dockerfile installs Python and builds the agent service and client.
`Kernelfile` builds the kernel. `Sandboxfile` adds the fixture and manifest
to the Docker base and exports `builds/guest.ext4`.

The script builds the linked host operator on Linux. Docker builds the agent
service and the separate Linux guest executable from the committed workspace.
For a host with a matching operator, set `AGENT_SANDBOX` to its absolute path
before building.

Use the default jailer. Ask the Linux administrator for the protected paths
and control group in the [linked Firecracker guide](../../docs/guides/release/how-to-run-linked-firecracker.md).
Install the built operator in the protected location and set `AGENT_SANDBOX` to that path.
Use the configured jail settings from the account that launches the guest.

Boot the AMD64 guest and start the service in the foreground:

```sh
export EWE_SANDBOX_SLAVE="$PWD/builds/tools/ewe_sandbox_slave"
"$AGENT_SANDBOX" run --driver firecracker \
  --kernel ./builds/amd64/vmlinux --rootfs ./builds/guest.ext4 \
  -- /opt/agent-demo/start-service.sh example
```

The service listens on guest loopback port 7443. Press Ctrl+C to stop it.

The separate acceptance entry point exercises two guests and verifies their
streamed replies, isolation, and shutdown.
