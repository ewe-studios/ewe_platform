# Operate sandbox hosts and clients

Use `ewe_sandbox` to run a command in an isolated Linux environment. The control
plane creates the sandbox through a driver. Inside the sandbox,
`agent_sandbox slave` serves commands and files. A microVM starts the slave as
process identifier 1.

## Choose an execution host

| Where the control plane runs | Local drivers | What the host needs |
| --- | --- | --- |
| Linux x86-64 or Arm64 | Firecracker, libkrun, Docker | Firecracker and libkrun need Kernel-based Virtual Machine (KVM) access. Docker uses a reachable Linux Docker Engine. |
| Apple Silicon macOS | libkrun | Apple Hypervisor Framework, libkrun, a signed Arm64 host command, and a static Arm64 Linux guest command. |
| macOS with Docker Desktop | Docker through the Linux Engine | Use a native control plane with the Docker driver compiled in. Its slave link uses Transmission Control Protocol (TCP). Use `--network host` for that link. |
| Cloudflare Workers | Cloudflare Containers or Durable Object operations | Deploy the Worker with its configured bindings and container image. The native command connects as a client. |
| Windows x86-64 release | Remote client | Connect to a separate sandbox service. The Windows release has no local execution driver. |

The native release packages cover Linux x86-64 and Arm64, Apple Silicon macOS,
and Windows x86-64. Intel macOS is outside this release matrix. Match the guest
command and the Linux kernel and image to the execution host architecture.
Use `agent_sandbox doctor` to see the drivers built into the command and the
checks for each. Install a driver or prepare its prerequisites on the machine
that runs it.

## Install the host command

On Linux, Apple Silicon macOS, or Windows with Git Bash, use Bash, curl, and Python 3.
Run the installer from the repository checkout or a release download.

```bash
bash scripts/sandbox/install-release.sh --download-only
ewe_sandbox install
```

If your current shell cannot find the command, open a new shell.
You can also use `~/.local/bin/ewe_sandbox install` in the current shell.
Pass `--tag RELEASE_TAG` or `--bin-dir DIRECTORY` to select a release or installation directory.
The published installer follows the command names and options of the [project site](https://ewe-studios.github.io/agent-sandbox/).

The installer downloads `operator-release.json` and its signature first.
It verifies the ML-DSA-65 signature with the public key beside the installer.
The release attaches `release-key.pub` and `release-key.pub.sha256` in the same
directory as `install-release.sh`. Keep the key beside the installer.
The installer stops before any download when the key is absent or is not
ML-DSA-65.
It then verifies the archive SHA-256 and every archive member.
It stops when a check fails. It needs OpenSSL 3.5 or later.
It adds the binary directory to the Bash, Zsh, or Fish search path.
It makes the same verified executable available as `ewe_sandbox` and `agent_sandbox`.
Without `--download-only`, it also runs local runtime setup on Linux and Apple Silicon macOS.
On Windows, run the download command locally. Run the install command on the remote execution host.
If no stable release has the required assets, use the source build or continuous integration artifact path below.

On Linux, the installer keeps each version in a separate directory.
It records `install.json` in each version. It moves one `current` link with an
atomic replace. Use `--rollback` to return to the previous verified version.
Use `--prune --keep N` to remove old versions.
See [Release signing](release-signing.md#install-order) for the check order and
the limit options.


Get the archive and its `.sha256` file from the same trusted
[release](https://github.com/ewe-studios/ewe_platform/releases) or
[release workflow run](../.github/workflows/release.yaml). Choose the target that matches the machine.

| Host | Archive target |
| --- | --- |
| Linux x86-64 | `x86_64-unknown-linux-gnu` |
| Linux Arm64 | `aarch64-unknown-linux-gnu` |
| Apple Silicon macOS | `aarch64-apple-darwin` |
| Windows x86-64 | `x86_64-pc-windows-msvc` |

The release job also uploads the archive as a workflow artifact.
The archive name without `.tar.gz` is the name of its top-level directory.

On Linux or macOS, run from the directory that holds the two downloaded files.
Replace the example archive name with the one you downloaded. On macOS choose
the `aarch64-apple-darwin` archive.

```bash
set -e
archive=agent_sandbox-vX.Y.Z-x86_64-unknown-linux-gnu.tar.gz
if [ "$(uname -s)" = Darwin ]; then
  shasum -a 256 -c "$archive.sha256"
else
  sha256sum -c "$archive.sha256"
fi
stage=$(mktemp -d)
tar -xzf "$archive" -C "$stage"
host="$stage/${archive%.tar.gz}/agent_sandbox"
if [ "$(uname -s)" = Darwin ]; then
  codesign --verify --strict "$host"
fi
install -d "$HOME/.local/bin"
install -m 0755 "$host" "$HOME/.local/bin/agent_sandbox"
export PATH="$HOME/.local/bin:$PATH"
agent_sandbox --help
```

Add the local bin directory to your login PATH if needed.
On macOS, the verified signature carries the hypervisor entitlement.

To build the Linux host command from a clean checkout, install Rust through
rustup. The repository selects its toolchain. Install the Protocol Buffers
compiler at the pin in [mise.lock](../mise.lock) and add it to PATH. The
[demo build](../backends/foundation_sandbox/examples/firecracker-sandbox-demo/README.md#build-the-host-and-guest-programs)
shows the checked compiler download for x86-64 Linux. With the repository's
mise setup, `mise exec protoc --` selects it for the command.

```bash
rustup component add rustfmt
mise exec protoc -- cargo build --locked -p foundation_sandbox --profile uat \
  --no-default-features --features installer,firecracker,slave,images,libkrun-runner \
  --bin agent_sandbox
cargo_target=$(cargo metadata --locked --no-deps --format-version 1 | \
  python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')
install -d "$HOME/.local/bin"
install -m 0755 "$cargo_target/uat/agent_sandbox" "$HOME/.local/bin/agent_sandbox"
export PATH="$HOME/.local/bin:$PATH"
agent_sandbox --help
```

Build the matching Linux guest separately on the source path. The release build embeds it.

On Windows, use PowerShell and the `x86_64-pc-windows-msvc` archive. Run from
the directory with the downloaded archive and checksum. Replace the example
release name.

```powershell
$archive = 'agent_sandbox-vX.Y.Z-x86_64-pc-windows-msvc.tar.gz'
$expected = (Get-Content -LiteralPath "$archive.sha256" -TotalCount 1).Split()[0]
$actual = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash
if ($actual -ne $expected) { throw 'Sandbox archive checksum mismatch' }
$stage = Join-Path $env:TEMP ("sandbox-" + [guid]::NewGuid())
New-Item -Type Directory -Path $stage | Out-Null
tar.exe -xzf $archive -C $stage
if ($LASTEXITCODE -ne 0) { throw 'Sandbox archive extraction failed' }
$package = $archive -replace '\.tar\.gz$', ''
$bin = Join-Path $env:LOCALAPPDATA 'ewe-sandbox\bin'
New-Item -Type Directory -Force -Path $bin | Out-Null
Copy-Item -LiteralPath (Join-Path $stage "$package\agent_sandbox.exe") -Destination $bin
$env:Path = "$bin;$env:Path"
agent_sandbox.exe --help
```

This PATH change applies to the current PowerShell session. For future
sessions, add that directory to your user PATH.

## Prepare a Linux KVM host

A bare-metal machine can use KVM directly. A virtual private server (VPS) must
expose nested virtualization and give the execution user access to `/dev/kvm`.
Ask the provider for that capability if the device is absent. Container mode or
a privileged shell cannot supply hardware support that the provider withholds.

For the Firecracker network, give that same user access to `/dev/net/tun` and
allow unprivileged user and network namespaces. Use the distribution's device
groups or an access control list for the execution user. If you change group
membership, start a new login and check again. Keep the control plane and
Firecracker under a dedicated account with access only to its required files.

Run these on the execution host as that account.

```bash
test -r /dev/kvm && test -w /dev/kvm
test -r /dev/net/tun && test -w /dev/net/tun
unshare -Urn true
agent_sandbox install --driver firecracker
agent_sandbox install --driver firecracker --check
agent_sandbox doctor
agent_sandbox fc_net --probe
```

The installer downloads and verifies the pinned Firecracker release. A release
package also contains the static Linux guest and installs it into the cache.
On a source build without that embedded guest, build the guest as shown below.
The installer checks the network setup with the same helper the runtime uses.
On AMD64 Ubuntu, run `agent_sandbox install --driver firecracker --build-tools`
to install the tools for building a Firecracker kernel and guest file system.

If Linux libkrun is your target, install libkrun and its firmware through your
distribution. Run `agent_sandbox install --driver krun --check` to check the
existing setup. The [Fedora host proof](../.github/workflows/sandbox-e2e.yaml) shows
the package and KVM device setup used in continuous integration (CI).

## Build or supply the Linux guest command

Skip this build if `agent_sandbox install` already installs the guest from the
release package. For a source build, run from the repository root. Use the
pinned Rust toolchain and Protocol Buffers compiler.

```bash
arch=x86_64 # Use aarch64 for an Arm64 execution host.
target="$arch-unknown-linux-musl"
rustup target add "$target"
RUSTFLAGS="-C linker=rust-lld -C link-self-contained=yes" \
  cargo build --locked -p foundation_sandbox --profile agent \
  --target "$target" --no-default-features --features cli,slave --bin agent_sandbox
cargo_target=$(cargo metadata --locked --no-deps --format-version 1 | \
  python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')
guest_dir="$PWD/target/sandbox"
mkdir -p "$guest_dir"
install -m 0755 "$cargo_target/$target/agent/agent_sandbox" "$guest_dir/agent_sandbox-$arch"
python3 ci/verify_sandbox_guest.py "$arch" "$guest_dir/agent_sandbox-$arch"
export EWE_SANDBOX_SLAVE="$guest_dir/agent_sandbox-$arch"
```

The execution host discovers a guest beside the host command as
`agent_sandbox-<arch>`, in the managed cache, or through the explicit path
in `EWE_SANDBOX_SLAVE`. Transfer the verified static guest to that host if you
build it elsewhere. Set the environment variable in the control plane service
environment, including after a restart. The driver places and starts the guest
command. For the Firecracker example it adds it as `/init slave` through the
initial memory file system.

## Run a command locally

Without `--connect` or `EWE_SANDBOX_CONNECT`, `run` creates a local control
plane for one command. It stops the sandbox when the command ends. The pinned
default kernel and root image are available to local Linux Firecracker builds
that include artifact downloads.

```bash
unset EWE_SANDBOX_CONNECT
agent_sandbox run --driver firecracker -- /bin/echo hello
```

For an image and kernel you already built, name both files.

```bash
agent_sandbox run --driver firecracker --rootfs /srv/sandbox/rootfs.ext4 \
  --kernel /srv/sandbox/vmlinux -- /usr/bin/python3 --version
```

The path, command and architecture must match the image. For macOS, install the
signed package and use an Arm64 Linux root directory with `/bin/sh`. For
example, verify and extract a trusted Alpine Arm64 root archive before this run.
The native libkrun path supplies its own kernel.

```bash
agent_sandbox install --driver krun
agent_sandbox install --driver krun --check
agent_sandbox run --driver libkrun --rootfs "$HOME/sandbox/alpine-arm64" \
  -- /bin/sh -c 'uname -sm; printf "%s\n" "guest is ready"'
```

The installer uses Homebrew for missing libkrun on macOS. Use
`EWE_LIBKRUN=/path/to/libkrun.1.dylib` for a compatible library you manage.
When you build the host yourself, sign it as shown in the
[`sandbox:krun` task](../mise.toml). Keep the static guest a Linux executable.

## Run a trusted Linux slave directly

The host can call a standalone slave through a private Unix domain socket.
The slave provides the guest remote procedure call service.
The management service started by `agent_sandbox serve` has no standalone attach option.
The example starts the slave, prepares its work directory, runs a program, and stops the process.
[Same-host slave example](https://ewe-studios.github.io/agent-sandbox/local.html#same-host)

A plain root uses the host file system. It does not isolate programs from the host.
Unix socket access permits commands with the slave user's privileges.
Keep the socket in a private directory and run the slave as an unprivileged user.
The standalone slave does not enforce the management bearer token.

## Use Docker

For a native Linux control plane, start the Docker Engine and check that the
execution user can reach it. Ensure the guest command is present and use a
Linux image that contains the command you run. The packaged Linux control plane
can select the Docker driver.

```bash
docker info
docker pull alpine:3.22
agent_sandbox doctor
agent_sandbox run --driver docker --image alpine:3.22 -- /bin/echo hello
```

On macOS, a Unix domain socket inside a bind mount does not pass through Docker
Desktop file sharing. For a native macOS command built with Docker support,
add `--network host` to the Docker request so the driver's TCP slave link works.
Use the [containerized control plane](../infrastructure/sandbox_control_image/README.md)
on a Linux Docker host. From the repository root, after its documented build
and run-directory setup, start and stop its Compose stack with these commands.

```bash
compose=infrastructure/sandbox_control_image/compose.yaml
docker compose -f "$compose" up --build -d
agent_sandbox run --connect tcp:127.0.0.1:7070 \
  --token-file infrastructure/sandbox_control_image/sandbox_token \
  --driver docker --image alpine:3.22 -- /bin/echo hello
docker compose -f "$compose" down
```

That stack reads its token from the Compose secret `sandbox_token`. It publishes
only on host loopback. Its Docker socket access grants full control of the
Engine and can grant host access. Keep the control plane trusted and use a
dedicated Engine for workloads that need stronger isolation.

The [Docker control example](https://ewe-studios.github.io/agent-sandbox/local.html#docker) starts a private control plane, runs a guest command, and cleans up.

## Serve a control plane and keep a sandbox

Run the following on the execution host, using its installed driver. Keep the
listening command in the foreground. Its Unix domain socket has mode `0600`.
Use a private directory because any process that can open the socket can issue
control requests.

```bash
umask 077
mkdir -p "$HOME/.ewe-sandbox-control"
agent_sandbox serve --listen "unix:$HOME/.ewe-sandbox-control/control.sock" \
  --driver-order firecracker
```

In a second shell on the same host, use the kernel and root image paths that
the control plane can read.

```bash
address="unix:$HOME/.ewe-sandbox-control/control.sock"
id=$(agent_sandbox create --connect "$address" --driver firecracker \
  --rootfs /srv/sandbox/rootfs.ext4 --kernel /srv/sandbox/vmlinux)
printf '%s\n' "$id"
agent_sandbox exec --connect "$address" "$id" -- /usr/bin/python3 --version </dev/null
agent_sandbox list --connect "$address"
agent_sandbox stop --connect "$address" --require-clean "$id"
agent_sandbox list --connect "$address"
```

The target form selects the same driver explicitly. The connection options
still select the control plane and its credentials. Put the options after
the target.

```bash
agent_sandbox create firecracker --connect "$address" \
  --rootfs /srv/sandbox/rootfs.ext4 --kernel /srv/sandbox/vmlinux
```

Other forms are `create libkrun`, `create docker`, and
`create cloudflare container`. A request for a missing driver fails without
starting a substitute.
The existing `create --driver ...` form continues to work.

Save the returned identifier so you can stop the sandbox after a failed
command. Use `kill` if a sandbox will not stop normally. Stop your live
sandboxes before you terminate the control plane. `--require-clean` makes
an unclean substrate exit fail the check. `run` and `exec` return the
program's exit code on normal exit. The command uses 64 for a usage error
and 125 for a sandbox failure.

### Keep a Linux service running

On a Linux host with systemd, the execution user can create
`~/.config/systemd/user/ewe-sandbox.service`. Install the command in
`~/.local/bin` and make the private control directory before starting it.
Run this user service in place of the foreground command.

```ini
[Unit]
Description=Ewe sandbox control plane

[Service]
ExecStart=%h/.local/bin/agent_sandbox serve --listen unix:%h/.ewe-sandbox-control/control.sock --driver-order firecracker
UMask=0077
Restart=on-failure

[Install]
WantedBy=default.target
```

```bash
systemctl --user daemon-reload
systemctl --user enable --now ewe-sandbox.service
systemctl --user status ewe-sandbox.service
```

For a source build with a separate guest, set `EWE_SANDBOX_SLAVE` in the unit
with its absolute path. Run `systemctl --user stop ewe-sandbox.service` after
stopping its sandboxes. Ask the machine operator to enable lingering for this
user if the service must run after logout.

## Connect from another machine

### Register a native HTTPS host on the local network

#### Enroll with one invitation

Use a matching operator build with native host enrollment on the Linux server and the client.
The stable v0.0.8 release uses the [published release guide](https://ewe-studios.github.io/agent-sandbox/release-v0.0.8.html).

On a fresh installation, `$HOME/config/ewe_sandbox` contains the state, cache, and registry.
The installer selects the guest for the execution host.
The native network listener defaults to mutual Transport Layer Security (mTLS).
Each side uses its own private key.

On the Linux execution host, install the Docker runtime support and start the service.
Replace the example listen address with the address assigned to the host.
Use an execution account that can reach Docker Engine.

```bash
ewe_sandbox install --driver docker
ewe_sandbox serve --listen tcp:192.0.2.24:7070 --driver-order docker
```

Limit firewall access to your client and the selected port.
For Firecracker, use a Linux host with Kernel-based Virtual Machine (KVM) access.
Install its runtime with `ewe_sandbox install --driver firecracker`.

On the client, use an authenticated Secure Shell (SSH) connection to the execution account.
Replace the example SSH destination and HTTPS origin.

```bash
ssh -T operator@linux-host.example '"$HOME/.local/bin/ewe_sandbox" invite --endpoint https://192.0.2.24:7070' |
  ewe_sandbox hosts add linux-host
```

When the listen address differs from the client address, set the listener's `--endpoint` to the client HTTPS origin.
Use that same origin in the invitation.
The invitation expires after ten minutes and permits one enrollment.
The client reads it from standard input and saves the credentials for later commands.
Keep the invitation out of arguments, logs, and messages.

If the execution host has Docker Engine, use it for this named sandbox example.

```bash
ewe_sandbox create --host linux-host --name lan-demo --driver docker --image alpine:3.22
ewe_sandbox exec --host linux-host --name lan-demo -- /bin/hostname
ewe_sandbox stop --host linux-host --name lan-demo --require-clean
```

In a new client terminal, use `ewe_sandbox list --host linux-host` to reconnect with the saved registration.

#### Supply a server certificate and bearer token

Use an operator build that includes native local area network (LAN) support.
The host listens on its LAN address. Transport Layer Security (TLS) verifies
the host certificate and protects the bearer credential.

On the execution host, keep the token and private key in private files.
Use a server certificate whose subject alternative name matches the IP address
or Domain Name System (DNS) name that the client uses. The example uses a
private certificate authority (CA). Substitute your host address and files.

```bash
control="$HOME/.config/ewe-sandbox-control"
ewe_sandbox serve --listen tcp:192.168.50.24:7070 --driver-order docker \
  --token-file "$control/token" \
  --tls-cert "$control/server.pem" --tls-key "$control/server-key.pem"
```

To run in the background, use this command in the [Linux user service](#keep-a-linux-service-running).
Keep its state and host registry in stable user-owned directories across restarts.
Inspect the host firewall. If it blocks the connection, allow only the client
address and the selected port.

Transfer the CA certificate and token to the client over an existing
authenticated administration connection. Use a certificate-only PEM file for
the CA. Keep the token file private. The server private key stays on the host.

```bash
trust="$HOME/.config/ewe-sandbox-trust"
ewe_sandbox hosts add https linux-host --endpoint https://192.168.50.24:7070 \
  --ca-file "$trust/ca.pem" --token-file "$trust/token"

ewe_sandbox create --host linux-host --name lan-demo \
  --driver docker --image alpine:3.22
ewe_sandbox exec --host linux-host --name lan-demo -- \
  /bin/sh -c "printf '%s\n' 'Hello from the execution host.'"
ewe_sandbox stop --host linux-host --name lan-demo --require-clean
```

The registry saves the host address, verified identity, and CA certificate.
It stores the token separately in a private file. Later commands use the saved
name and verify the same host identity. Registration leaves no host entry if
the certificate or token fails verification.

Use Secure Shell (SSH) to connect to a private control plane.
Choose [a private Unix socket](#forward-a-private-unix-socket-over-ssh) when both ends support Unix socket forwarding.
Use [a loopback TCP listener](#forward-a-loopback-tcp-listener-over-ssh) for a Windows client.

### Forward a private Unix socket over SSH

OpenSSH forwards the client Unix socket to the socket on the execution host.
The SSH session authenticates the execution account and encrypts the connection.
Access to either socket grants control of the sandboxes on that listener.
Keep both socket directories private. This path needs no sandbox bearer token.

#### Start the control plane on the execution host

Use a Linux execution host with an installed sandbox command and an available driver.
For the Docker example below, follow [Use Docker](#use-docker) on the execution host first.

```bash
umask 077
control_dir=$(mktemp -d /tmp/ewe-sandbox-host.XXXXXX)
remote_socket="$control_dir/control.sock"
export EWE_SANDBOX_STATE_DIR="$control_dir/state"
printf 'Remote socket: %s\n' "$remote_socket"
agent_sandbox serve --listen "unix:$remote_socket"
```

Keep the control plane in this terminal. Copy its printed socket path for the next step.

#### Open the forward on the client

Use OpenSSH on macOS or Linux. Use an SSH account that can open the remote socket.
Replace the example path and SSH destination with the printed path and your host.

```bash
umask 077
client_dir=$(mktemp -d /tmp/ewe-sandbox-client.XXXXXX)
local_socket="$client_dir/control.sock"
remote_socket=/tmp/ewe-sandbox-host.ABC123/control.sock
printf 'Local socket: %s\n' "$local_socket"
ssh -N -o ExitOnForwardFailure=yes -o StreamLocalBindMask=0177 \
  -L "$local_socket:$remote_socket" operator@linux-host.example
```

Keep the forward in this terminal. Your SSH server must permit Unix socket forwarding.

If you use an interactive zsh SSH helper, you can keep its usual account selection and sign-in prompts.
This example assumes the configured helper is `dark-tower-ssh` and calls `ssh` by name.
Use it in place of the direct `ssh -N` command above.

```zsh
EWE_SOCKET_FORWARD="$local_socket:$remote_socket" zsh -lic '
  function ssh() {
    command ssh -o ExitOnForwardFailure=yes -o StreamLocalBindMask=0177 \
      -L "$EWE_SOCKET_FORWARD" "$@"
  }
  dark-tower-ssh
'
```

The function applies inside this zsh session. Keep the remote shell open while you use the forward.

#### Run a sandbox through the forward

Use another client terminal. Replace the example path with the printed local socket path.

```bash
local_socket=/tmp/ewe-sandbox-client.ABC123/control.sock
address="unix:$local_socket"
agent_sandbox list --connect "$address"
id=$(agent_sandbox create --connect "$address" --driver docker --image alpine:3.22)
printf 'Sandbox identifier: %s\n' "$id"
agent_sandbox exec --connect "$address" "$id" -- /bin/echo 'Hello from the execution host.' </dev/null
agent_sandbox stop --connect "$address" --require-clean "$id"
agent_sandbox list --connect "$address"
```

The command prints `Hello from the execution host.` The last list omits the stopped sandbox.
Save the sandbox identifier until stop succeeds. Stop your sandbox before closing the SSH connection.
Use `kill` with the same connection and identifier if the sandbox does not stop normally.

Press Ctrl-C in the direct SSH terminal, or enter `exit` in the helper's remote shell.
In the terminal that opened the forward, remove its socket and private directory.

```bash
rm -f -- "${local_socket:?}"
rmdir -- "${client_dir:?}"
```

On the execution host, press Ctrl-C in the control plane terminal.
After the control plane exits, remove the temporary directory from that same shell.

```bash
rm -r -- "${control_dir:?}"
```

Keep SSH keys and sign-in codes in your usual SSH setup. Do not put them in these commands or in logs.

### Forward a loopback TCP listener over SSH

A native TCP listener requires one shared bearer token. It reads the first
line of `--token-file`, or uses `EWE_SANDBOX_TOKEN` when no file is supplied.
The client uses the same options. The token grants control of all sandboxes
on that listener. A caller can name files on the execution host, within the
control plane account's permissions. Paths in `--rootfs` and `--kernel`
therefore refer to that host. Use `.ext4` or `.squashfs` image paths for a
remote request. The command checks directory paths on the client when it
parses a request. Use a dedicated execution account and limit its files.

A native TCP listener without TLS sends plain traffic. Bind it to loopback and carry
traffic through an authenticated SSH tunnel. Never configure
a public listener for this recipe.

On the execution host, create a private token file and start the service.

```bash
umask 077
mkdir -p "$HOME/.ewe-sandbox-control"
openssl rand -hex 32 > "$HOME/.ewe-sandbox-control/token"
chmod 600 "$HOME/.ewe-sandbox-control/token"
agent_sandbox serve --listen tcp:127.0.0.1:7777 \
  --token-file "$HOME/.ewe-sandbox-control/token" --driver-order firecracker
```

On the client, use the execution host's SSH account. Replace the example host.
Copy its token over SSH, then keep the tunnel running in its own terminal.

```bash
umask 077
mkdir -p "$HOME/.ewe-sandbox-client"
scp operator@kvm-host.example:.ewe-sandbox-control/token "$HOME/.ewe-sandbox-client/token"
chmod 600 "$HOME/.ewe-sandbox-client/token"
ssh -N -o ExitOnForwardFailure=yes -L 127.0.0.1:17777:127.0.0.1:7777 operator@kvm-host.example
```

In another client terminal, run a one-off command, or use `create`, `exec`,
`list` and `stop` with these same connection options. Windows clients can use
the same loopback address with their local token path and SSH client.

```bash
token="$HOME/.ewe-sandbox-client/token"
agent_sandbox list --connect tcp:127.0.0.1:17777 --token-file "$token"
agent_sandbox run --connect tcp:127.0.0.1:17777 --token-file "$token" \
  --driver firecracker --rootfs /srv/sandbox/rootfs.ext4 \
  --kernel /srv/sandbox/vmlinux -- /usr/bin/python3 --version
```

For a Windows client, first restrict a local token directory. Use a new
directory for the initial setup. Copy the token over SSH, then start the tunnel.

```powershell
$client = Join-Path $env:LOCALAPPDATA 'ewe-sandbox\client'
New-Item -Type Directory -Force -Path $client | Out-Null
$identity = [Security.Principal.WindowsIdentity]::GetCurrent().Name
icacls $client /inheritance:r /grant:r ("${identity}:(OI)(CI)F")
if ($LASTEXITCODE -ne 0) { throw 'Cannot restrict the client token directory' }
$token = Join-Path $client 'token'
scp.exe operator@kvm-host.example:.ewe-sandbox-control/token $token
if ($LASTEXITCODE -ne 0) { throw 'Cannot copy the sandbox token' }
ssh.exe -N -o ExitOnForwardFailure=yes -L 127.0.0.1:17777:127.0.0.1:7777 operator@kvm-host.example
```

In a second PowerShell window, use the installed executable.

```powershell
$cli = Join-Path $env:LOCALAPPDATA 'ewe-sandbox\bin\agent_sandbox.exe'
$token = Join-Path $env:LOCALAPPDATA 'ewe-sandbox\client\token'
& $cli list --connect tcp:127.0.0.1:17777 --token-file $token
```

Keep tokens out of shell arguments, logs, build contexts, and source control.
For rotation, stop the native listener, replace its token file, distribute the
new token through a protected channel, and restart. End the SSH tunnel and
remove the client token copy when you finish a disposable test.

## Deploy a Cloudflare control plane

Use the [Cloudflare model guide](https://ewe-studios.github.io/agent-sandbox/cloudflare.html)
to deploy the private interactive demo and send a turn to a selected llama.cpp container.
Its caller uses Cloudflare Access. The standalone command service below uses `SANDBOX_TOKEN`.
The selected Durable Object generates its own guest service credential.
The deployment credential stays in the deployment shell.

Use a Linux or macOS `agent_sandbox` package with the `deploy-cloudflare-cli` build feature.
Check that `agent_sandbox deploy cloudflare --help` works.
To build this command from source, first install the Protocol Buffers compiler described in [host installation](#install-the-host-command).

```bash
cargo install --locked --path backends/foundation_sandbox --no-default-features \
  --features deploy-cloudflare-cli --bin agent_sandbox
```

Enable Workers and Containers in the account and configure its `workers.dev` subdomain.
Set `CLOUDFLARE_ACCOUNT_ID` and supply `CLOUDFLARE_API_TOKEN` through your secret manager.
Give the credential Workers Scripts edit access and Containers write access for that account.
Keep the deployment credential on the deployment host.

The command takes a prebuilt Worker entry with its adjacent import files.
It also takes a local Linux AMD64 guest image from Docker Engine. Use a trusted Engine because it receives temporary registry access.
Build these inputs from the same revision as the host command.
Use the [sandbox Worker build instructions](../infrastructure/sandbox_worker/README.md).
The host release archive contains the command. Provide the Worker bundle and Docker image separately.

Generate a caller secret on the deployment host.

```bash
umask 077
mkdir -p "$HOME/.ewe-sandbox-client"
token="$HOME/.ewe-sandbox-client/worker-token"
openssl rand -hex 32 > "$token"
agent_sandbox deploy cloudflare --name ewe-sandbox \
  --worker-main infrastructure/sandbox_worker/build/index.js \
  --guest-image ewe-sandbox-worker:local --token-file "$token"
```

Keep the token file private and share it only with authorized callers.
The command publishes it as `SANDBOX_TOKEN` and verifies an authenticated list.
Use the reported address and create command. The Worker selects its deployed guest image with `--image sandbox`.
Repeat the command with the same name to update the service.
If deployment creates resources but the service check fails, inspect the reported deployment identifier and address.

## Register project deployments

Use `agent_sandbox deploy project` from a build with the Cloudflare deployment capability.
Prepare a Worker bundle and Linux AMD64 guest image with the preceding instructions.
Create the project directory and run these commands from it.
Set `CLOUDFLARE_ACCOUNT_ID` to the account that receives the deployments.

```sh
agent_sandbox deploy project setup --project example --platform-root /path/to/ewe_platform
agent_sandbox deploy project register preview --project example --account-id "$CLOUDFLARE_ACCOUNT_ID"
agent_sandbox deploy project register production --project example --account-id "$CLOUDFLARE_ACCOUNT_ID"
agent_sandbox deploy project list --project example
```

Setup creates a native task launcher and a plan in `src/tasks/deploy.rs`.
Use `--platform-root` to build against a checkout of the platform.
The task owns the Worker bindings, migrations, and container choices.
Setup preserves existing project files on a second run.
An existing task runner can register the generated module's `task_set()`.

The two definitions are visible in `deploy/cf/sandboxes/preview/deployment.toml` and `deploy/cf/sandboxes/production/deployment.toml`.
Add those files to Git before you deploy.
Registration needs the account identifier only.
The generated names are `example-preview` and `example-production`.
Use `--worker` and `--container` to select your own distinct names.

Set `CLOUDFLARE_API_TOKEN` in the shell that runs the task.
Keep a different private sandbox token file for each deployment.
Use the paths of the prepared artifacts.

```sh
cargo run -- tasks deploy preview --worker-main build/index.js \
  --guest-image ewe-sandbox-guest:local --token-file /path/to/preview.token
cargo run -- tasks deploy production --worker-main build/index.js \
  --guest-image ewe-sandbox-guest:local --token-file /path/to/production.token

preview_url="$(agent_sandbox deploy project address preview --project example)"
agent_sandbox list --connect "$preview_url" --token-file /path/to/preview.token
agent_sandbox deploy project show production --project example
```

A named Cloudflare preset supplies its own Worker modules and pinned image.
Select the preset with `--preset` and give the digest-verified modules archive.
Use `--preset-form container` for a container preset.
The task reads the installed release catalog unless `--preset-catalog` names another file.

```sh
cargo run -- tasks deploy preview --preset agent_rpc --preset-form worker \
  --preset-modules /path/to/agent-rpc-worker.tar.gz \
  --token-file /path/to/preview.token
```

The task verifies the archive digest before any upload.
Keep each model credential in the plan as a Worker secret reference.
The task reads its value from the matching environment variable.
The native workload archive is not part of the Cloudflare preset path.

The task writes `state.toml` after it verifies the selected control plane.
The file holds the address and provider identifiers.
The task reads secret values at execution.
Keep the token files outside your versioned project.
Run the selected task again to reconcile its resources.
A failed update keeps the previous confirmed address.
Review a record with `show` before changing its plan reference with `update --revision`.

Library callers use `foundation_sandbox::project_deploy` with their own provider and credentials.
`FileRegistry` uses a project-scoped asynchronous virtual filesystem (VFS).
A Cloudflare Durable Object can share a `DatabaseRegistry` made with its SQLite storage.
Enable `deployment-registry-do-sql` for that adapter.

## Deploy two generic Cloudflare workloads

Use the [two-workload example](../backends/foundation_sandbox/examples/cf-sandbox-project/README.md) with matching preview commands.
It uses a Sandboxfile per workload and builds one ext4 disk per program.
The example verifies each disk checksum and extracts the executable into a Docker build context.
The project task deploys two named container images through the Rust provider.
Each named deployment has its own sandbox token and runs its own program.
The disposable check verifies both outputs and removes its cloud resources.

## Connect to Cloudflare

Deploy with the steps above or the [Wrangler path](../infrastructure/sandbox_worker/README.md#deploy).
The deploy operator uses `CLOUDFLARE_ACCOUNT_ID` and an appropriately scoped
`CLOUDFLARE_API_TOKEN`, or an authenticated Wrangler session. Store the
sandbox service bearer token as the Worker secret `SANDBOX_TOKEN`. A Cloudflare
deployment credential is separate from this caller credential.
`EWE_SANDBOX_WORKER_TOKEN` is the test harness input for the same bearer token.
The native command accepts it through `--token-file` or `EWE_SANDBOX_TOKEN`.
The optional OpenRouter demo uses its own secret, `OPENROUTER_API_KEY`.

For a Wrangler deployment, set its caller secret. Use the
Wrangler version pinned in [ci/sandbox.toml](../ci/sandbox.toml). Run from the
repository root with the same Wrangler configuration that deployed the Worker.
Generate the token once, then share the file with authorized callers only.

```bash
umask 077
mkdir -p "$HOME/.ewe-sandbox-client"
token="$HOME/.ewe-sandbox-client/worker-token"
openssl rand -hex 32 > "$token"
chmod 600 "$token"
wrangler secret put SANDBOX_TOKEN --config infrastructure/sandbox_worker/wrangler.toml < "$token"
```

Use the Worker HTTPS address and the configured container image name. Supply
the bearer token in a protected local file. The Worker selects the image from
its deployment, so a request cannot use a path from your client machine.

```bash
worker_url=https://your-sandbox.example.workers.dev
worker_image=sandbox
token="$HOME/.ewe-sandbox-client/worker-token"
id=$(agent_sandbox create cloudflare container --connect "$worker_url" \
  --token-file "$token" --image "$worker_image")
agent_sandbox exec --connect "$worker_url" --token-file "$token" "$id" -- /bin/echo hello
agent_sandbox stop --connect "$worker_url" --token-file "$token" "$id"
```

A Durable Object manages this container. The Linux process runs inside the
container. Agent calls in a Durable Object or Worker isolate use the separate
agent service. The deployed sandbox service offers the container execution
target.

The [Cloudflare Sandbox product guide](sandbox-cloudflare-product.md) covers
the alternate product image and service API. Use the deployed Worker for
checks that need more than one container or the real stream deadline.
Local Wrangler skips some runtime cases. See [#1526](https://github.com/ewe-studios/ewe_platform/issues/1526)
and [#1528](https://github.com/ewe-studios/ewe_platform/issues/1528). Stop test sandboxes and remove
disposable deployments, container applications, and registry images after
testing.

## Prepare an Alpine root for Firecracker

Use an x86-64 Linux Firecracker host with Docker Engine and the installed sandbox guest.
This procedure works with the Agent Sandbox v0.0.8 release.
Start in an empty directory. Export a Linux AMD64 Alpine container without starting it.

```bash
mkdir rootfs context
container=$(docker create --platform linux/amd64 alpine:3.22)
docker export "$container" | tar -xf - -C rootfs
docker rm "$container"
agent_sandbox image create --from-dir rootfs --size-mib 512 --tag guide-base
cat > context/Sandboxfile <<'SANDBOXFILE'
FROM image:guide-base
CMD ["/bin/sh"]
SANDBOXFILE
agent_sandbox image build --tag guide-alpine context
agent_sandbox run --driver firecracker --image guide-alpine -- /bin/sh -c 'uname -m'
```

The guest prints `x86_64`. The base contains mode-0755 BusyBox and a `/bin/sh` symbolic link.
Use matching source host and guest programs for the custom `ADD` example below.
[Released guest upload limitation](https://github.com/ewe-studios/ewe_platform/issues/1666)

### Use a direct Alpine base with matching preview binaries

Use the source version that includes the direct image import fixes.
The Alpine source uses the checksum-pinned archive in the artifact manifest.
Start in an empty directory on an x86-64 Linux Firecracker host.

```bash
cat > Sandboxfile <<'SANDBOXFILE'
FROM alpine:3.22
KERNEL firecracker-kernel-x86_64
CMD ["/bin/sh"]
SANDBOXFILE
agent_sandbox image build --tag guide-alpine .
(cd builds && sha256sum -c guest.sha256)
agent_sandbox run --driver firecracker --image guide-alpine -- /bin/sh -c 'uname -m'
```

The matching preview also accepts `FROM docker:alpine:3.22` after `docker pull alpine:3.22`.
Use `FROM oci:docker.io/library/alpine:3.22` for a direct public registry pull.
The prepared directory recipe above is the verified v0.0.8 path.

## Build and transfer the two-service Firecracker example

The [kernel and image guide](https://ewe-studios.github.io/agent-sandbox/build.html)
shows the two portable Kernelfile builds and a custom program in an ext4 guest.
It marks the kernel commands that require the source preview.
Use matching preview host and guest binaries for the Sandboxfile ADD example.
The v0.0.8 package creates the ext4 base. Its guest rejects that ADD request.
[Released ADD limitation](https://github.com/ewe-studios/ewe_platform/issues/1666)


Use the [complete x86-64 walkthrough](../backends/foundation_sandbox/examples/firecracker-sandbox-demo/README.md)
for the Linux build, the two guest services, and cleanup. It builds a kernel
from checked source with the [pinned Firecracker configuration](../backends/foundation_sandbox/examples/firecracker-sandbox-demo/kernel/README.md).
It prepares an empty Ubuntu root tree with Python and public certificates.
`agent_sandbox image create --from-dir` converts that tree to an ext4 image
without a Sandboxfile. The build records kernel provenance and a checksum
manifest for the image, kernel, host command, and static guest command.

The walkthrough shows both artifact upload and download in CI and transfer
to a different KVM host. Verify `SHA256SUMS` on the execution host before
installing or running the files. Obtain the manifest from the trusted build
or transfer channel. The scripts use a fresh state directory and clean up
on failure.

Each guest listens on port 8080. Firecracker maps it to a distinct host
loopback port. The example verifies replies on both ports, stops the first
guest and checks the second still responds, then stops the second and checks
that both listeners and sandbox directories are gone. Firecracker starts
without a network by default. The opt-in `--network host` path proves public
Internet Protocol version 4 (IPv4) TCP egress and name lookup through an
explicit resolver. The proof covers HTTPS to a public endpoint. The port
mapping only accepts IPv4 loopback addresses for host listeners.
