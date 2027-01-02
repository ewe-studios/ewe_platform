# How to install staged release artifacts

Use the staged operator for your execution host.

On your execution host, verify the installed package version before you start a service.

```sh
ewe_sandbox --version
```

The command prints the operator version and exits without contacting a service.

## Check local readiness with the preview operator

Use the preview package with the readiness repairs on Linux or an Apple silicon Mac.
Run these commands on the execution host.

```sh
ewe_sandbox install
ewe_sandbox doctor
```

The default installation uses Firecracker on Linux and libkrun on Apple silicon.
A zero exit status requires the default driver and its installed release files.
A working Docker driver cannot hide missing files for that driver.
A missing guest, preset disk or kernel requires another installation.
A failed jail check requires an administrator to check the account and directory permissions.

An explicit driver selection checks the runtime for custom workloads.
With several explicit drivers, one usable driver gives exit status zero.
Read the release checks before you use a named guest.
A network check failure prevents private networking. It does not prevent offline execution.
New disks need the `mkfs.ext4` formatter. Existing disks do not need that program.
The check starts no guest. Keep the installed files for later use.

On Windows, use the [remote host instructions](https://ewe-studios.github.io/ewe-sandbox/#host-setup).
Local installation exits with status 1 and points to that guide.

On Apple silicon, the preview debug operator returns status 1 with an empty profile.
The release fixture detects missing guest disks, preset disks and kernels.
The Linux jail and Windows package checks still need a run on their target systems.

## Linux execution host

Firecracker needs Kernel-based Virtual Machine (KVM) and tunnel device access, unprivileged namespaces, and an ext4 formatter.
The catalog directory must contain the catalog checksum and the guest and kernel archives named by that catalog.
Use the AMD64 Linux operator for this Firecracker check.
The public v0.0.8 release does not contain this catalog.

The packaged operator installs published guest images and kernels without a Rust toolchain.
The static GNU Linux operator uses the host's `/usr/bin/getent` for network host names.
Install the distribution package for the GNU C Library (glibc) if this tool is absent.
A network name lookup returns a typed Domain Name System (DNS) error if it cannot start the tool.
A staged package can use its verified firmware and a local catalog when the release server is unreachable.
Numeric Internet Protocol (IP) addresses resolve without the tool.
Use `--build-tools` only when you prepare an Ubuntu AMD64 host for the optional source example.

```sh
ewe_sandbox install --driver firecracker \
  --release-catalog /srv/sandbox-release/sandbox-release-catalog.json
```

Replace the example catalog path with your staged file.
The installer verifies the archives and registers `ewe/alpine:3.22.8` and `ewe/linux-kernel:6.1.155`.
The first name identifies the distribution and version. The second identifies the upstream Linux version.
A matching libkrun install uses `ewe/linux-kernel:6.12.62`.
A fresh installation keeps sandbox data under `$HOME/config/ewe_sandbox`.
For installation as root, use a home owned by root under directories that root controls.
Use the same home for the subsequent driver checks and boots.

For the public release, use the signed Linux operator from version 0.0.10 with its published catalog.

```sh
ewe_sandbox install --driver firecracker
```

On Dark Tower Linux AMD64, the command reports installed release assets and exits successfully.
On 16 December 2026, a first installation of version 0.0.10 took 462 seconds on this host.
The command downloads and extracts the agent disk before the final success message.
Wait for the command to exit with status zero. A fixed 150-second limit can stop a first installation too early.
The installed agent disk and kernel match the signed catalog archives.
A guest boot also needs the administrator’s jail configuration, including `EWE_SANDBOX_JAIL_ROOT`.
The local check stops before guest startup without this setting.
The [hosted boot](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875/job/153053413688) verifies the installed agent separately.

The public quickstart uses a root-owned package parent with mode `0755`.
It uses separate private runtime home and jail directories with mode `0700`.
The published operator passes its version and Firecracker doctor checks.
The Docker sample prints `hello`. The jailed Firecracker sample prints `Hello from the sandbox.`
[Public Linux quickstart verification](https://github.com/ewe-studios/ewe-sandbox/actions/runs/49704645862/job/153110163774)

A repeat installation keeps the verified artifacts. Retain them for later sandboxes.
To verify a boot on a Linux execution host with Firecracker, run:

```sh
ewe_sandbox run --driver firecracker --image ewe/alpine:3.22.8 \
  --kernel-name ewe/linux-kernel:6.1.155 -- /bin/sh -c 'uname -r; cat /etc/alpine-release'
```

The guest prints `6.1.155` and `3.22.8`. The one-shot command stops the guest on exit.
On 16 December 2026, the signed operator prints both versions with networking disabled on Dark Tower Linux.
For the recorded named-host workflow, use the create, execute, and stop commands in the next guide.

Use these same artifact names in the [Mac-to-Linux named two-driver guide](../hosts/how-to-run-two-drivers-from-macos.md).
The staged boot check covers AMD64 Firecracker. See the [acceptance record](../README.md#release-and-builds) for other platforms.

## Apple Silicon execution host

Use a staged macOS Arm64 archive with the operator, private libkrun firmware, and `SHA256SUMS` file.
Make sure the ext4 formatter `mkfs.ext4` is available. It formats Linux guest disks.
Run the first command from the extracted package directory:

```sh
./bin/ewe_sandbox install
```

The installer verifies and copies the runtime into `$HOME/.config/ewe_sandbox/infra`.
Keep the operator executable where you run it. You can move the extracted package after installation.
With the operator executable on your path, run:

```sh
ewe_sandbox doctor --driver libkrun
ewe_sandbox run --driver libkrun --image ewe/alpine:3.22.8 -- /bin/echo ready
```

The doctor reports a ready libkrun driver. The guest prints `ready` and stops.
Use this command to verify a repeat installation or repair a damaged private runtime:

```sh
ewe_sandbox install --driver libkrun
```

The installer keeps a verified runtime. If runtime files are missing, the installer uses its private repair copy.
The test on Apple M5 with macOS 27.2.1 verifies install, boot, and repair after the package moves.
The one-shot guest stops on exit. Keep the private runtime to run more guests.

A standalone `ewe_sandbox` from a compatible release can also fetch the signed operator archive.
Run `ewe_sandbox install` from the standalone operator.
The executable verifies the archive and copies the firmware into private storage.
The [loopback release check](../../../tests/install/private_runtime_download.py) exercises this path on Apple Silicon.

### Install the local signed version 0.0.11 package

Use an Apple Silicon Mac with OpenSSL 3.5 or later.
Work from the staged release directory. Keep the archive, manifest, signature, installer, and trusted release public key together.

```sh
profile=$(mktemp -d)
SHELL=/bin/zsh ZDOTDIR="$profile" bash ./install-release.sh \
  --tag agent_sandbox-v0.0.11 \
  --archive ./agent_sandbox-agent_sandbox-v0.0.11-aarch64-apple-darwin.tar.gz \
  --download-only --package-dir "$profile/versions" --bin-dir "$profile/bin"
"$profile/bin/ewe_sandbox" --version
```

The installer verifies the signature and archive. The operator prints `agent_sandbox 0.0.11`.
Remove the temporary profile after the check. For runtime setup, use the operator and the matching staged catalog.

On Apple M5 with macOS 27.2.1, installation passes with the production release key.
The installed operator probes its packaged libkrun firmware. A changed archive fails verification.
[Release trust and local installation](../../../../../docs/release-signing.md#install-a-local-signed-archive)

### Tagged macOS package verification

The macOS Arm64 package from the tagged run passes its archive checksums and strict signature check.
The test uses an Apple M5 with macOS 27.2.1 and a private home, configuration, and runtime.
The operator uses the verified version 3 catalog and Arm64 archives from the same-source rehearsal.
Keep those archives next to the catalog. Set its absolute path.

```sh
catalog=/path/to/staged/sandbox-release-catalog.json
./bin/ewe_sandbox install --release-catalog "$catalog"
./bin/ewe_sandbox install --driver libkrun --release-catalog "$catalog"
```

The default install selects static libkrun. Both repeats reuse the same runtime generation.
The native Linux guest executable matches the checksum embedded in the tagged operator.
After the extracted package moves, the standalone operator still passes `doctor --driver libkrun`.
The staged Alpine guest prints `ready` and exits with networking disabled.
Doctor reports the exact firmware path after the test moves the installed firmware.
The standalone install restores the verified firmware in a new private generation.
Doctor passes again. The staged Alpine guest prints `ready` after repair and exits.
The test removes its private installation and leaves the system settings unchanged.

These commands use staged guest and kernel archives. They do not verify installation from a published catalog.

[Tagged package run](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875) · [Rehearsal catalog run](https://github.com/ewe-studios/ewe_platform/actions/runs/49611141049)

### Staged macOS install with the version 6 catalog

Use the tagged Arm64 operator and the version 6 catalog from the same production run.
Keep the catalog checksum beside the catalog. Also stage both Arm64 guest archives, the libkrun kernel, and the libkrun agent preset disk.

```sh
catalog=/path/to/staged/sandbox-release-catalog.json
./bin/ewe_sandbox install --driver libkrun --release-catalog "$catalog"
./bin/ewe_sandbox doctor --driver libkrun
```

On Apple M5 with macOS 27.2.1, install succeeds from a fresh private profile and doctor reports `libkrun: ok`.
The cached catalog matches the production catalog byte for byte.
The cached Alpine and Python disks, agent preset disk, and libkrun kernel match their verified inputs.
The embedded guest executable and private firmware also match the tagged package.
The test removes the profile and staged copies after the check. [Production release run](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875)

### Install the published version 6 release on macOS

On the Apple Silicon host, use Bash, curl, Python 3 and OpenSSL 3.5 or later.

```bash
curl -fsSL https://ewe-studios.github.io/ewe-sandbox/install.sh | bash
```

Open a new terminal and check the operator and its local runtime.

```sh
ewe_sandbox --help
ewe_sandbox doctor --driver libkrun
```

The installer verifies the [published release](https://github.com/ewe-studios/ewe_platform/releases/tag/agent_sandbox-v0.0.10) and prepares libkrun with the version 6 catalog.
For an optional independent check, see [Release signing](../../../../../docs/release-signing.md#install-order).

On Apple M5 with macOS 27.2.1, the public install and a second operator install succeed in a fresh profile.
Doctor reports `libkrun: ok`.
The cached catalog and checksum match the published files byte for byte.
The cached agent preset and firmware match the files used in the staged boot check.
The test removes the disposable profile after the check.

## Windows client

Use the staged Windows x86-64 archive on the client.
Keep the extracted operator in the package directory.
Run these commands in PowerShell from that directory.

```powershell
.\bin\ewe_sandbox.exe --version
.\bin\ewe_sandbox.exe install
.\bin\ewe_sandbox.exe doctor
.\bin\ewe_sandbox.exe install --driver libkrun
.\bin\ewe_sandbox.exe doctor --driver libkrun
```

The tagged package prints version 0.0.10 on Dark Tower Windows Server 2022.
The two install commands require a configured execution host and exit with status 1.
Default doctor reports that Docker is unusable without a configured transport and exits with status 1.
Explicit libkrun doctor requires a Linux or macOS build with libkrun support and exits with status 1.
Default doctor creates empty state and records directories. The other disposable profiles stay empty.
The test removes its profiles and restores the Windows guest to its stopped state.
[Tagged release run](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875)

## Repeat the Linux artifact tests

Start with a private directory that all test profiles in the same run can access.
The Firecracker test stores the pinned root file system there after its first download.
Every later profile checks the cached size and Secure Hash Algorithm 256 (SHA-256) digest.
A damaged cache entry fails the test. Use a new private directory to fetch the file again.

```sh
mkdir -m 700 /path/to/private-cache
EWE_SANDBOX_TEST_ROOTFS_CACHE=/path/to/private-cache \
  cargo run --locked --profile uat -p foundation_ci -- run foundation_sandbox --step test
```

Replace the example path with your test directory.
A run with `EWE_SANDBOX_E2E_REQUIRED=1` downloads the pinned artifact into a fresh temporary directory.
This cache only supplies the test fixture. It is separate from the installer and its release catalog.

## Rehearse a preset release

The release workflow builds the agent Worker archive from `infrastructure/sandbox_worker`.
It uses the pinned Wrangler and worker-build versions in `ci/sandbox.toml`.
It runs `wrangler deploy --dry-run --outfile` with `wrangler.preset.toml`.
The `sandbox-worker-archive` task packages that code as `agent-rpc-worker.tar.gz`.
It writes a checksum sidecar for the archive.

The **Release binaries** workflow builds the Worker container image without registry credentials.
It saves the image as a private, short-lived workflow artifact.
An isolated job pushes the image only for an `agent_sandbox-v*` tag.
The job uses the protected `sandbox-image-push` environment.
GitHub requires owner review before that job receives its temporary registry login.
The job pushes only to the configured `agent-rpc-worker` repository.
It records the digest returned by the push command.
It does not deploy a Worker or call the Cloudflare account API.

The same workflow builds both Linux architectures and four guest disks.
The assembly job combines the image digests, disks, kernels, checksums, and Worker archive.
It writes the version 6 catalog only after every required producer succeeds.
Intermediate image and disk artifacts stay private.

Check that `sandbox-preset-archives` contains four disk archives and four checksums.
Get `agent-rpc-worker.tar.gz` and its checksum from `sandbox-worker-archive` in the same run.
The catalog job checks the commit and tag. It rebuilds all seven preset entries and compares both manifests.
A manual package run without `sandbox-preset-inputs` cannot verify the complete version 6 catalog.

On 15 December 2026, eight macOS handoff tests pass with simulated build commands and agent replies.
They cover separate Worker delivery, missing inputs, stale source records, and manifest changes.
They verify Docker digest selection and reject an index whose image digests differ from the producer digests.
The tagged run passes the protected Worker upload and the staged Linux installation. [Production release run](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875)

A stable Sandbox tag needs these repository settings:

- `SANDBOX_PRESET_DOCKER_STAGING_REPOSITORY`: a private Docker Hub repository.
- `SANDBOX_RELEASE_CLOUDFLARE_IMAGE_REPOSITORY`: `registry.cloudflare.com/<32-hex-account-id>/agent-rpc-worker`.
- `DOCKERHUB_EWESTUDIO_TOKEN`: the separate Docker Hub repository token.
- `CLOUDFLARE_REGISTRY_PUSH_CREDENTIAL`: a temporary registry login in the `sandbox-image-push` environment.

The owner requests only the `push` permission for the Cloudflare managed registry.
The owner requests a lifetime of 129600 minutes (90 days).
The helper checks the documented account and registry host fields.
It checks login at the fixed registry root over HTTPS and rejects redirects.
This check confirms login only. It does not confirm push access or provider expiry.
The helper keeps the password opaque and sets a local deadline from request time.
Only the approved release upload tests push access.
The helper streams the credential to the protected environment without writing it to a file.
It rejects another host, a failed login, or a mismatched response.
Set `CLOUDFLARE_ACCOUNT_ID` to the approved 32-character account identifier.
Run these commands on the owner's local machine before the tag release:

```sh
read -r -s -p 'Cloudflare account token: ' api_token
printf '\n'
trap 'unset api_token' EXIT
printf '%s\n' "$api_token" | python3 ci/issue_cloudflare_registry_push_credential.py \
  --account-id "$CLOUDFLARE_ACCOUNT_ID" --expiration-minutes 129600
```

The helper stores only the temporary registry login in `sandbox-image-push`.
The owner starts the tag release within the local 90-day deadline.
GitHub runs the image build on Ubuntu 24.04 and requires owner review before the push.
The owner must approve that job before the recorded local deadline.
Do not add a Cloudflare account token, deployment token, or local administrator credential.

One local staging upload completed on 14 December 2026.
The image used source `570a25b7c9dec17cfca52b58b7384f33ff431dbd` and tag `staging-2321-570a25b7c9de-20261214`.
The registry returned digest `sha256:f56dc61b86e9fc25c13c65dce3bc7e54bb6c66df95675cf6cc24c526d962f9b0`.
The protected environment holds a temporary login with a local deadline of 14 March 2027.
The local staging upload verifies only the registry push. The tagged run verifies the version 6 catalog separately.

A manual branch run can build and inspect packages without registry credentials.
It does not push an image or create a version 6 catalog.
The tagged job stops if the repository path is wrong, the credential is missing, its local deadline elapsed, or the push gives no digest.
The workflow keeps the Worker code archive separate from the container image.

The draft release stays private until an owner approves publication.
Do not install or publish an asset from a draft release.

### Verify the installed agent preset

On an AMD64 Linux execution host, use the installed preview operator and the complete staged version 6 catalog.
Keep the verified Firecracker preset disk and the guest and kernel archives beside the catalog.
From the source revision that produced the release, run these commands with the same operator home:

```sh
ewe_sandbox install --driver firecracker \
  --release-catalog /srv/sandbox-release/sandbox-release-catalog.json
ewe_sandbox run --driver firecracker --image ewe/agent-rpc:0.0.5 --read-only -- \
  /bin/bash -c "$(cat ci/check_sandbox_preset_agent.sh)" release-agent-probe \
  /usr/local/bin/ai_agentrpc 7443
```

Use the exact agent image name from the catalog if its version differs.
The guest sends a capabilities request to the packaged agent on guest loopback.
It prints `Installed agent returned release-probe-model.` and stops the service and guest.
The command uses a simulated model credential. It does not contact a provider.
The release workflow also checks the same request in each source container before it exports the preset disk.
On Apple Silicon with macOS 27.2.1, the request passes against a native agent executable.
On 16 December 2026 at 01:25:12 UTC, the installed AMD64 Firecracker guest returns `release-probe-model` over guest loopback.
The job compares the cached catalog with the staged production version 6 catalog and confirms an exact match. [Linux release verification](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875/job/153053413688)

On Apple Silicon, use the [staged version 6 libkrun installation](#staged-macos-install-with-the-version-6-catalog).
From the source of the tagged release, run these commands with the same private profile:

```sh
ewe_sandbox doctor --driver libkrun
ewe_sandbox run --driver libkrun --image ewe/agent-rpc:0.0.5 --network none --read-only -- \
  /bin/bash -c "$(cat ci/check_sandbox_preset_agent.sh)" release-agent-probe \
  /usr/local/bin/ai_agentrpc 7443
```

On Apple M5 with macOS 27.2.1, doctor reports `libkrun: ok`.
The tagged operator boots the verified Arm64 preset with networking disabled.
The agent answers the capabilities request on guest loopback and the probe prints `Installed agent returned release-probe-model.`
The service and guest stop after the check. [Production release run](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875)

### Install the signed preview package

On the Linux execution host, use the installer, package, manifest, signature, and public key from the same preview.
For the manual release workflow, use its preview tag and the package for the host architecture.
Run these commands from the directory that contains the files:

```sh
bash ./install-release.sh --tag agent_sandbox-v0.0.0 \
  --archive ./agent_sandbox-agent_sandbox-v0.0.0-x86_64-unknown-linux-gnu.tar.gz \
  --manifest ./operator-release.json --signature ./operator-release.json.sig \
  --public-key ./release-key.pub --download-only
ewe_sandbox --help
```

The installer reports the installed command path and selects the verified preview package.
Use the [release installer options](../../../../../docs/release-signing.md) to select a separate installation directory.
Dark Tower verifies this command with the AMD64 archive from workflow run 49004728114 and a disposable signing key.
Dark Tower also verifies the signed static GNU candidate on Arch Linux with GNU C Library (glibc) 2.44.
The installed candidate resolves the release server, installs the staged catalog, and boots a libkrun guest.

To check an assembled candidate directory locally, run the offline release task:

```sh
cargo run --locked --profile uat -p foundation_ci -- attach-binaries \
  --verify-sandbox --tag agent_sandbox-v0.0.0 --dir dist
```

The version command test passes on Apple Silicon. It runs the installed operator entry point without starting the sandbox service.

### Version 0.0.10 preview verification

On Apple Silicon, the release signing script signs and verifies all 38 preview files from source `a69e6e61e`.
It uses a disposable key. The production public key rejects the preview signature.
On Dark Tower Linux AMD64, the offline installer verifies the archive with the preview key and reports `agent_sandbox 0.0.10`.
The operator installs the Firecracker runtime and both AMD64 guest images from the staged version 3 catalog.
The cached catalog matches the staged file byte for byte.

The preview privileged installer rejected the root-owned mode 0555 filesystem root on Dark Tower.
The [installer fix](https://github.com/ewe-studios/ewe_platform/issues/2532) accepts this mode for the Linux filesystem root ancestor.
Controlled installation directories and all other ancestors still require root ownership and mode 0755.
The 40 isolated installer checks pass on Dark Tower Linux AMD64. The verification keeps host permissions unchanged.
A separate diagnostic starts a jailed guest with a verified copy of the operator. It reports kernel `6.1.155` and Alpine `3.22.8`.
The tagged Linux job passes the privileged installation with a disposable signing key and boots the installed version 6 agent preset. [Linux release verification](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875/job/153053413688)

## Check jail input permissions

Use the preview operator with the fix for #2617 on the Linux execution host.
Use the signed version 0.0.10 guest assets and the Firecracker setup in this guide.
Run the boot check from a shell with your usual file creation mask. The operator sets the required permissions on each new jail input.
Dark Tower verifies Linux 6.1.155 and Alpine 3.22.8 with masks 077 and 022. The private jail directory keeps mode 0700.
