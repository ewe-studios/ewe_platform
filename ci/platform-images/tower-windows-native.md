# Run the Windows sandbox checks on Dark Tower

Dark Tower runs Linux. The platform image starts a Windows guest through Quick Emulator (QEMU).
The guest uses the Kernel-based Virtual Machine (KVM) device.

## Prepare the source

1. Select the exact consolidated Git commit used for the test.
2. Run `git archive --format=tar.gz --prefix=source/ COMMIT > source.tar.gz`.
3. Record the archive SHA-256 digest.

The trial commit is `adf09b85ea0446bcce6ae5f9b4f6d18c9309dc78`.
The trial source archive SHA-256 is `00ffec2bac67ee1d3a275d4521f212337b8ac8037290bb9bbd206a031c146489`.

## Start an isolated guest

Run these commands on Tower after connecting through its existing Secure Shell (SSH) entry point.

```bash
set -euo pipefail
proof=$(mktemp -d "$HOME/.local/share/ewe-sandbox-control/builds/windows-native-ci.XXXXXXXX")
chmod 700 "$proof"
mkdir "$proof/storage"
name=ewe-ci-$(basename "$proof" | tr '[:upper:]' '[:lower:]')
ssh-keygen -q -t ed25519 -N '' -f "$proof/key"
export PI_SSH_AUTHORIZED_KEY
PI_SSH_AUTHORIZED_KEY=$(cat "$proof/key.pub")
image=ewestudios/ewe-platform-ci-windows@sha256:1530b43300538eb400742162ac86bbcb07446f5ef5c2bde9f7c2ae9f307af528
docker run --pull never --detach --name "$name" \
  --device /dev/kvm --device /dev/net/tun --cap-add NET_ADMIN \
  --stop-timeout 90 --publish 127.0.0.1::22 --publish 127.0.0.1::8006 \
  --volume "$proof/storage:/storage" --env PI_SSH_AUTHORIZED_KEY \
  --env CPU_CORES=4 --env RAM_SIZE=12G --env DISK_SIZE=128G "$image"
docker port "$name"
```

The image downloads a Microsoft Windows Server 2022 evaluation image into the new storage directory.
Use the published loopback SSH port and the trial key to connect as `Docker`.
Keep that key and its `known_hosts` file inside the private trial directory.
Check `C:/OEM/status/provisioned.ok` before building.
If `C:/OEM/status/provision.failed` exists, inspect the end of `C:/OEM/status/provision.log`.

## Run the tests

Transfer the archive with the Secure File Transfer Protocol (SFTP) to the guest user's home.
Verify its SHA-256 inside the guest before extraction.
Extract into `C:/work/ewe-ci-native` with the native `tar.exe`.
Exclude `source/specifications/83-agent-rpc-serving-system/LEARNINGS.md` and
`source/infrastructure/llama-bindings/llama.cpp` from this narrow test extraction.
The first archive path collides with the lowercase record on a default Windows volume.
The selected build does not use the second path, a link to the llama.cpp submodule.
See [issue #1891](https://github.com/ewe-studios/ewe_platform/issues/1891) for the case collision.
Run from the extracted `source` directory.

A full provision on a new image also installs Java, pnpm, and other tools.
If that step fails, retain its log and check the required native prerequisites independently.
For this guest, the installed toolchain and Protocol Buffers compiler are available at these paths.

```powershell
$env:CARGO_HOME = 'C:/rust/cargo'
$env:RUSTUP_HOME = 'C:/rust/rustup'
$env:Path = "C:/rust/cargo/bin;" + [Environment]::GetEnvironmentVariable("Path","Machine") + ";" + $env:Path
$env:PROTOC = 'C:/platform-images/mise-data/installs/protoc/36.2/bin/protoc.exe'
```

This setup affects one guest process. Keep the full provisioning result separate.

```powershell
rustc +nightly-2026-09-20 -vV
cargo +nightly-2026-09-20 build --locked --profile uat -p foundation_sandbox --features operator-cli,testing --bin ewe_sandbox
$cases = @(
    'cli::entry::unified_image_list_runs_with_native_context',
    'cli::entry::windows_operator_discovers_its_private_pipe_and_preserves_network_auth',
    'windows_local_pipe::windows_named_pipe_releases_pending_operations',
    'windows_local_pipe::shared_manager::windows_pipe_and_https_share_the_manager'
)
foreach ($case in $cases) {
    cargo +nightly-2026-09-20 test --locked --profile uat -p foundation_sandbox --features operator-cli,testing --test mod -- $case --exact --nocapture
    if ($LASTEXITCODE) { throw "Windows test failed ($case)" }
}
```

Check that Rust reports `x86_64-pc-windows-msvc` and that each selected test runs.
The trial runs representative cases from the hosted Windows profile.
The hosted cross-account test uses its separate account provisioning fixture.

## Clean up

Keep the archive digest and test log as the receipt.
Stop the container by its trial-specific name. Check that its storage mount points to the trial directory.
Remove only that container and the trial files after verification.

## Trial result

Windows Server 2022 reports build `10.0.20348.587`.
The native Rust toolchain reports `x86_64-pc-windows-msvc`.
The operator build succeeds in 3 minutes and 13 seconds.
Four native test cases pass.

| Test | Result |
|---|---|
| Image list returns the Windows platform diagnostic | Pass |
| The copied operator discovers its private pipe and preserves network authentication | Pass |
| The named pipe releases pending operations | Pass |
| The named pipe and Hypertext Transfer Protocol Secure (HTTPS) share one manager | Pass |

The repository-wide mise step reports GitHub API limits and temporary download errors for unrelated tools.
The scoped sandbox trial uses the verified native tools already installed in the guest.
The trial removed its container, disk, and SSH key.
The preexisting Windows container stayed stopped.

## Verify Cloudflare publication cleanup

Run this command in the Windows guest from the repository root.

```powershell
cargo test --locked --profile uat -p foundation_sandbox --features operator-cli,testing --test mod -- deploy::workload_authority::project_publisher_enables_the_scoped_workers_dev_route --exact
```

The fixture starts a local publication service. It uses a synthetic credential and a simulated provider.
It publishes the program, checks the wrong project receives permission denied, then removes the program through the same service.

To check slow and stalled program sources, run the timing test in the same guest.

```powershell
cargo test --locked --profile uat -p foundation_sandbox --features operator-cli,testing --test mod -- deploy::workload_authority::worker_publication_distinguishes_idle_from_total_time --exact
```

The test sends six chunks over more than five seconds, then checks a stalled source and a total deadline.

### Build the Windows Vulkan examples

Open PowerShell in the checkout. Use the installed Ninja build tool.
Keep one shared Cargo target near the drive root for these guest builds.
The shader compiler creates nested paths for its debug files.

```powershell
$env:CARGO_TARGET_DIR = Join-Path ([IO.Path]::GetPathRoot($env:SystemRoot)) 'ewe-ci'
$env:CMAKE_GENERATOR = 'Ninja'
cargo build --profile uat -p infrastructure_llama_cpp --features vulkan --examples
```

The hosted workflow copies its checkout into a short directory first.
Use a short checkout parent when following these steps elsewhere.
