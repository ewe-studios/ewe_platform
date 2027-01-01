# Run the linked Firecracker host

The linked Linux package runs Firecracker in a separate process of the installed
`ewe_sandbox` executable. The package uses Firecracker 1.18.0, revision
`eaf83bb718a559d324613d566eaf776b31a62340`. The version and source digests are in
[the release pin](../../../specs/firecracker-release.toml).

## Run the operator

The static Linux package uses the pinned upstream jailer by default.
The administrator provisions Kernel-based Virtual Machine (KVM) access and a Linux control group (cgroup) version 2 subtree.
The subtree must supply the memory, processor and process-count controllers.

| Host variable | Required value |
|---|---|
| `EWE_SANDBOX_JAIL_ROOT` | Protected absolute directory on a filesystem that permits devices. |
| `EWE_SANDBOX_JAIL_CGROUP` | Path relative to `/sys/fs/cgroup`. |
| `EWE_SANDBOX_JAIL_FIRST_ID` | First reserved user and group identifier. |
| `EWE_SANDBOX_JAIL_ID_COUNT` | Number of reserved identifiers. |
| `EWE_SANDBOX_JAIL_MEMORY_OVERHEAD_MIB` | Monitor memory allowance in mebibytes. |
| `EWE_SANDBOX_JAIL_TASKS_MAX` | Maximum tasks per guest. |
| `EWE_SANDBOX_ALLOW_UNJAILED` | Set to `1` only if the host administrator permits direct launch. |

Use a short jail root so that guest socket paths fit the Linux limit.
Start the control plane with `ewe_sandbox serve --driver-order firecracker`.

```sh
ewe_sandbox install --driver firecracker --release-catalog /path/to/sandbox-release-catalog.json
ewe_sandbox install --driver firecracker --check
ewe_sandbox doctor --driver firecracker
ewe_sandbox run --driver firecracker --image ewe/alpine:3.22.8 \
  --kernel-name ewe/linux-kernel:6.1.155 -- /bin/uname -r
```

The installer verifies the matching jailer at `cache/tools/jailer` under the configuration root.
The default launch fails if the jailer or its configuration is unavailable.
The server logs failures to `logs/server.log`. A running guest has console and network logs in its runtime directory.

Use `--unjailed` with `create`, `run`, `image build`, or a Firecracker guest deployment to request direct launch.
The host grants direct launch only when its administrator enables it.
Direct mode keeps the selected guest image, kernel and syscall filters.

A user installation supports clients and host-authorized direct launch.
Privileged jailed launch uses an administrator-installed package and the configured jail policy.

## Recover a surviving guest

Use a Linux preview build that includes the recovery change for issue #1580.
Use unjailed direct launch when the host policy allows it.
A per-guest child keeps the monitor and published listeners alive after the operator exits.
The replacement operator checks the child, monitor, and socket identities before reattaching.
The jailed launch path does not use this recovery flow.

On the Linux host, use the original account, state directory and launch policy.
Assume the surviving guest has the name `builder` and includes `/bin/hostname`.
Start the replacement operator after the old operator exits.

```sh
ewe_sandbox serve --driver firecracker
```

In a second terminal on the same host, check the saved identifier and run a command.

```sh
ewe_sandbox list
ewe_sandbox exec --name builder -- /bin/hostname
```

The list must show the original identifier. The command must print the same host name as before the restart.
The operator checks the owner of each socket and the running monitor identity.
It skips a guest if the checks fail. It does not start a replacement.

When you finish with the test guest, remove only that guest on the Linux host.

```sh
ewe_sandbox stop --name builder
ewe_sandbox list
```

The other guests must keep their original identifiers.
The [driver checks](../../../tests/firecracker/driver.rs) cover recovery and rejection.
On 14 December 2026, Linux Arm64 passes the simulated restart and real socket ownership checks.
The [live restart check](../../../tests/firecracker/e2e.rs) runs in the existing Sandbox E2E workflow.
It uses two direct guests without host networking.
The check confirms that both original guests answer after restart and that stopping one leaves the other running.
The test passes on Linux AMD64 in continuous integration and on Dark Tower.
Both runs use source revision `ea2d46d9b`.
[Hosted result](https://github.com/ewe-studios/ewe_platform/actions/runs/49331097441/job/151800186990)

The [native storage fixture fix](https://github.com/ewe-studios/ewe_platform/issues/2553) passes on Dark Tower Linux AMD64.
The command boot and both recovery checks pass with Firecracker 1.18.0 and verified storage pairs.
Each recovery check gives both operators the same private state, cache, and registry paths.

### Recover published services

This check needs a Linux AMD64 host with Kernel-based Virtual Machine (KVM), `/dev/net/tun`, and unprivileged user and network namespaces.
Use a Linux preview `ewe_sandbox` build that includes the recovery change for issue #1580.
The host must allow unjailed Firecracker launch.
Set `EWE_SANDBOX_ALLOW_UNJAILED=1` only when the host administrator permits direct launch.
Build the `firecracker-python` image and named kernel with the [Firecracker demo recipe](../../../examples/firecracker-sandbox-demo/README.md).
The guest image must contain `/opt/firecracker-demo/server.py` and Python 3.
Run the operator and all commands on the same Linux host.
Reserve loopback ports 18081 and 18082 for this check.

Set a private state directory and socket in the Linux host terminal.
Use the same socket and state directory after the operator restarts.
Pass the socket address with `--connect` on each control command.

```sh
export EWE_SANDBOX_STATE_DIR="$PWD/recovery-state"
export EWE_SANDBOX_CACHE_DIR="$PWD/recovery-cache"
mkdir -p "$EWE_SANDBOX_STATE_DIR" "$EWE_SANDBOX_CACHE_DIR"
operator_socket="$EWE_SANDBOX_STATE_DIR/operator.sock"
operator_endpoint="unix:$operator_socket"
export EWE_SANDBOX_ALLOW_UNJAILED=1
ewe_sandbox install --driver firecracker
ewe_sandbox serve --socket "$operator_socket" --driver firecracker > operator.log 2>&1 &
operator_pid=$!
ready=0
for attempt in $(seq 1 30); do
  if ewe_sandbox list --connect "$operator_endpoint" >/dev/null 2>&1; then
    ready=1
    break
  fi
  sleep 1
done
test "$ready" -eq 1
```

Create two direct guests with separate host ports.
Start the Python service inside each guest.

```sh
first=$(ewe_sandbox create --connect "$operator_endpoint" --driver firecracker --unjailed --image firecracker-python \
  --kernel-name firecracker-kernel-x86_64 --network host --publish 127.0.0.1:18081:8080)
second=$(ewe_sandbox create --connect "$operator_endpoint" --driver firecracker --unjailed --image firecracker-python \
  --kernel-name firecracker-kernel-x86_64 --network host --publish 127.0.0.1:18082:8080)
ewe_sandbox exec --connect "$operator_endpoint" "$first" -- /bin/sh -ec \
  'nohup /usr/bin/python3 /opt/firecracker-demo/server.py first 8080 >/tmp/service.log 2>&1 </dev/null &'
ewe_sandbox exec --connect "$operator_endpoint" "$second" -- /bin/sh -ec \
  'nohup /usr/bin/python3 /opt/firecracker-demo/server.py second 8080 >/tmp/service.log 2>&1 </dev/null &'
ready=0
for attempt in $(seq 1 30); do
  first_reply=$(curl --noproxy '*' -fsS --max-time 2 http://127.0.0.1:18081/identity 2>/dev/null || true)
  second_reply=$(curl --noproxy '*' -fsS --max-time 2 http://127.0.0.1:18082/identity 2>/dev/null || true)
  if [ "$first_reply" = first ] && [ "$second_reply" = second ]; then
    ready=1
    break
  fi
  sleep 1
done
test "$ready" -eq 1
printf '%s\n%s\n' "$first_reply" "$second_reply"
```

The replies must be `first` and `second`.
The automated [published-service check](../../../tests/firecracker/e2e.rs) also checks guest DNS.
One guest uses a configured DNS server. The other uses an explicit UDP forward on port 53.
Both guests must name the private link address in `/etc/resolv.conf` before and after recovery.
Stop the operator with a hard kill, then start it again with the same address and state directory.

```sh
kill -KILL "$operator_pid"
wait "$operator_pid" || true
ewe_sandbox serve --socket "$operator_socket" --driver firecracker >> operator.log 2>&1 &
operator_pid=$!
ready=0
for attempt in $(seq 1 30); do
  if ewe_sandbox list --connect "$operator_endpoint" >/dev/null 2>&1; then
    ready=1
    break
  fi
  sleep 1
done
test "$ready" -eq 1
ewe_sandbox list --connect "$operator_endpoint"
recovered=0
for attempt in $(seq 1 30); do
  first_reply=$(curl --noproxy '*' -fsS --max-time 2 http://127.0.0.1:18081/identity 2>/dev/null || true)
  second_reply=$(curl --noproxy '*' -fsS --max-time 2 http://127.0.0.1:18082/identity 2>/dev/null || true)
  if [ "$first_reply" = first ] && [ "$second_reply" = second ]; then
    recovered=1
    break
  fi
  sleep 1
done
test "$recovered" -eq 1
printf '%s\n%s\n' "$first_reply" "$second_reply"
```

The list must show both original identifiers.
The service replies must remain `first` and `second`.
Stop the first guest and check that the second service still responds.

```sh
ewe_sandbox stop --connect "$operator_endpoint" "$first"
for attempt in $(seq 1 30); do
  if ! curl --noproxy '*' -fsS --max-time 2 http://127.0.0.1:18081/identity; then
    break
  fi
  sleep 1
done
! curl --noproxy '*' -fsS --max-time 2 http://127.0.0.1:18081/identity
curl --noproxy '*' -fsS --max-time 2 http://127.0.0.1:18082/identity
python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1", 18081)); s.close()'
ewe_sandbox stop --connect "$operator_endpoint" "$second"
kill -TERM "$operator_pid"
wait "$operator_pid" || true
```

After stopping the first guest, port 18081 must accept a new listener.
The second guest must keep its identifier and reply until you stop it.
Run the [live two-service recovery test](../../../tests/firecracker/e2e.rs) on a Linux KVM host with `EWE_SANDBOX_E2E_REQUIRED=1`.

### Automated verification on 15 December 2026

The hosted Sandbox E2E job tests source revision `dc27cde5182d2467da1f211872ab5bf4d7ffb612`.
The named recovery test passes in [run 49425286217](https://github.com/ewe-studios/ewe_platform/actions/runs/49425286217/job/152136094757).
The log shows the operator exit, reattachment to both guest identifiers, and the first guest stop.
The full sandbox test step reports 469 passed and 0 failed.
This automated test passed on GitHub-hosted Linux AMD64 with required end-to-end tests enabled.
On Dark Tower Linux AMD64, `list` reaches the same private socket before and after operator restart.
The socket fixture checks `create` address selection and receives missing-sandbox replies for `exec` and `stop`.
The fixture uses source revision `c0d9b7abc` and starts no guests.
The full manual two-service sequence remains unverified.

## Verify the full linked package

The versioned package puts the static operator beside its private GNU libkrun runner.
The installed layout keeps `bin/ewe_sandbox`, `bin/agent-sandbox-krun`, and
`lib/ewe-sandbox/` under one version directory.
Install each version before moving the command link to it.
Keep older versions while their operators or guests are active.
The libkrun runner uses the libraries from its own version directory.
Debian 13 with GNU C library version 2.41 is the verified baseline for libkrun.

The downloader verifies the ML-DSA-65 release signature first.
It uses `release-key.pub` beside the installer. Download the installer, the key,
and their `.sha256` files from one release into one directory.
It then checks the archive digest and every member against its manifest.
An ordinary user can install into the default command and package directories.
The administrator can install a protected version.
Each parent of the prefix must be owned by root with mode `0755`.

```sh
sudo bash ./install-release.sh --tag RELEASE_TAG \
  --package-dir /opt/ewe-sandbox/versions --bin-dir /usr/local/bin --download-only
```

For an unpublished package, supply `--archive /path/to/archive.tar.gz`,
`--manifest operator-release.json`, and `--signature operator-release.json.sig`.
Use the host setup from the preceding section.
Keep the verified Firecracker jailer and the guest assets in their normal cache.

```sh
ewe_sandbox install --driver firecracker --release-catalog /path/to/sandbox-release-catalog.json
ewe_sandbox install --driver firecracker --check
ewe_sandbox install --driver libkrun --check
ewe_sandbox serve --driver-order firecracker,libkrun
```

Run ordinary commands in a second terminal. Use a verified guest disk and the
matching Firecracker kernel.

```sh
jailed_id=$(ewe_sandbox create --name jailed-test --driver firecracker \
  --rootfs /path/to/guest-python.ext4 --kernel /path/to/vmlinux \
  --memory-mib 256 --workdir /tmp)

krun_id=$(ewe_sandbox create --name krun-test --driver libkrun \
  --rootfs /path/to/guest-python.ext4 --memory-mib 384 --workdir /tmp)

ewe_sandbox exec "$jailed_id" -- /usr/local/bin/python3 --version
ewe_sandbox exec "$krun_id" -- /usr/local/bin/python3 --version
ewe_sandbox stop --require-clean "$jailed_id"
ewe_sandbox stop --require-clean "$krun_id"
ewe_sandbox list
```

The operator starts Firecracker under the jailer and starts itself in libkrun mode.
The fixture uses the verified private firmware and the default operator path.
The standalone `ewe_sandbox_slave` is a separate Linux release asset.

## Build the linked Linux package

Run these build steps on a supported Linux host with Git, a C linker, curl,
patch, the pinned Rust toolchain, and the Protocol Buffers compiler. Install
the libseccomp development package to compile the production policy. Source
preparation checks the pinned commit, interface, dependency lockfile, and
production syscall filters. It applies three ordered patches without changing
the submodule.

```sh
cargo run --locked --profile uat -p foundation_ci -- sandbox-prepare-firecracker
cargo run --locked --profile uat -p foundation_ci -- check-lockfiles
EWE_SANDBOX_FULL_LINUX_PACKAGE=1 bash ci/package_sandbox.sh local-linked-test
```

Install a musl C toolchain and Docker for the full Linux package.
The command builds the static operator and GNU runner. It verifies the embedded Linux guest and creates
the archive in `dist/`. The guest has its own static executable and excludes the
monitor. The linked product has a separate workspace lockfile. If Cargo reports that
`source/firecracker/src/firecracker/Cargo.toml` or
`source/vmm-sys-util-0.15.0/Cargo.toml` is missing, run the source preparation task.

For a test on an Apple silicon Mac, see the [nested Arm64 Linux host guide](../../../../../ci/sandbox-agent-demo/nested-arm64.md).
That guide prepares the Linux test host. Run the ordinary operator commands above
inside the prepared Linux host.

## Check two guests

Use the staged package, matching Linux release catalog, and a verified Python
guest disk. The check creates a private runtime directory. It checks both
published responses, each monitor's filters, and cleanup after each stop.

```sh
bash ci/sandbox-agent-demo/check-linked-host.sh \
  /path/to/ewe_sandbox /path/to/sandbox-release-catalog.json \
  /path/to/python-guest.ext4 DISK_SHA256
```
