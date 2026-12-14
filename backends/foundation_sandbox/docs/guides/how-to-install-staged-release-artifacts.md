# How to install staged release artifacts

Use the staged operator for your execution host.

On your execution host, verify the installed package version before you start a service.

```sh
ewe_sandbox --version
```

The command prints the operator version and exits without contacting a service.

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

A repeat installation keeps the verified artifacts. Retain them for later sandboxes.
To verify a boot on a Linux execution host with Firecracker, run:

```sh
ewe_sandbox run --driver firecracker --image ewe/alpine:3.22.8 \
  --kernel-name ewe/linux-kernel:6.1.155 -- /bin/sh -c 'uname -r; cat /etc/alpine-release'
```

The guest prints `6.1.155` and `3.22.8`. The one-shot command stops the guest on exit.
For the recorded named-host workflow, use the create, execute, and stop commands in the next guide.

Use these same artifact names in the [Mac-to-Linux named two-driver guide](how-to-run-two-drivers-from-macos.md).
The staged boot check covers AMD64 Firecracker. See the [acceptance record](README.md#release-and-builds) for other platforms.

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
The [loopback release check](../../tests/install/private_runtime_download.py) exercises this path on Apple Silicon.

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
It uses the Wrangler and worker-build versions in `ci/sandbox.toml`.
It runs `wrangler deploy --dry-run` with `wrangler.preset.toml`.
The `sandbox-worker-archive` task packages the result as `agent-rpc-worker.tar.gz`.
The same task writes the stable checksum sidecar.

The **Release binaries** workflow creates `sandbox-preset-inputs` from its own jobs.
It builds the agent disk for both supported Linux architectures.
It builds the Docker and Worker images in private staging repositories.
It records their image digests and packages the Worker archive.
The assembly job adds the release kernels and writes the version 6 catalog.
The workflow keeps intermediate images and disk archives private.

A stable Sandbox tag needs these repository variables and secrets:

- `SANDBOX_PRESET_DOCKER_STAGING_REPOSITORY`: a private Docker Hub repository.
- `SANDBOX_PRESET_CLOUDFLARE_STAGING_REPOSITORY`: a Cloudflare managed registry path.
- `DOCKERHUB_EWESTUDIO_TOKEN`: a token for the private Docker Hub repository.
- `CLOUDFLARE_API_TOKEN`: a scoped token for the Cloudflare registry.

Start the **Release binaries** workflow manually to build a private candidate.
Select `sandbox_only` and use a branch or commit that contains the producer.
The run creates the packages and disk artifacts without a release tag.
It creates a version 6 catalog only when both staging repositories and tokens are set.
The workflow needs no producer run identifier or manually entered image digest.
The catalog task checks every archive and image reference before it writes the catalog.
The proof verifies a signed copy of the complete inventory.
It compares the catalog in the clean installation cache with the release asset.
The tagged operator uses the catalog for its own release tag during runtime setup.
The release also includes `sandbox-named-host-slave-examples.tar.gz`.
The archive has the verified registration and local creation guides.

The draft release stays private until an owner approves publication.
Do not install or publish an asset from a draft release.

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
Use the [release installer options](../../../../docs/release-signing.md) to select a separate installation directory.
Dark Tower verifies this command with the AMD64 archive from workflow run 49004728114 and a disposable signing key.
Dark Tower also verifies the signed static GNU candidate on Arch Linux with GNU C Library (glibc) 2.44.
The installed candidate resolves the release server, installs the staged catalog, and boots a libkrun guest.

To check an assembled candidate directory locally, run the offline release task:

```sh
cargo run --locked --profile uat -p foundation_ci -- attach-binaries \
  --verify-sandbox --tag agent_sandbox-v0.0.0 --dir dist
```

The version command test passes on Apple Silicon. It runs the installed operator entry point without starting the sandbox service.
