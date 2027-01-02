# CI

CI runs **one job per workspace package** instead of one job for the whole
workspace, so a failure points at the crate that broke and an unrelated crate
can't hold up your PR.

## How a run works

1. **Plan.** `foundation-ci plan` reads `cargo metadata` and picks the
   packages to test:
   - **Pull requests:** the packages whose files changed, plus every
     workspace package that depends on them. Markdown-only changes select
     nothing. A change to a workspace-wide file (`Cargo.toml`, `Cargo.lock`,
     `rust-toolchain.toml`, `.cargo/`, `ci/`, `scripts/ci/`, the workflow
     itself) selects everything.
   - **Push to `master`:** the affected packages. The nightly schedule checks every package.
   - **Manual run** (Actions → Audit: Checks & Tests → Run workflow): `all`, or the packages
     you name.
2. **Package jobs.** Each selected package runs `rustfmt`, `cargo build`
   (all targets), `clippy` and `cargo test` as separate steps, so the Actions
   page shows whether a crate failed to build or failed its tests. They use
   the `uat` profile (`dev` on LLVM, which is what the test docs use). Cargo
   builds nested inside tests (trybuild compile tests) use `dev`, which is
   LLVM too: Cranelift is only switched on by mise's env for local
   development, never in the manifests (see docs/releasing.md).
   Every package job runs **inside the CI image** (`container:`), which
   already has the pinned toolchain, the system libraries (GTK/WebKit,
   Vulkan, Mesa, ...), the tools and the submodules, so jobs install
   nothing. The submodules are linked into the checkout from the copies
   baked into the image (`ci/platform-images/actions/link-submodules`).
   Before the package jobs, the `image` job makes sure the image for this
   commit's inputs exists, and builds and pushes it if not. See
   [`ewe-platform-image/README.md`](ewe-platform-image/README.md) and
   [`platform-images/README.md`](platform-images/README.md).
3. **Checks passed.** One summary job that is green when every selected package
   passed (or none needed testing). Make this the required status check in
   branch protection: it stays the same name however many packages run.

`master` pushes and the nightly run also do a macOS build and a
`cargo publish --dry-run`.

See [Continuous Integration Workflow Runs](../docs/ci-workflow-runs.md) for steps to start, watch, and cancel manual runs.

## Per-package settings

The native runner builds, lints and tests each package with `--all-features`.
A new package needs no entry in `ci/packages.toml`.
List only features that must run alone. For example, use this entry when the
`model` feature replaces the normal synchronization code.

```toml
[packages.example]
separate-features = ["model"]
```

Suppose `example` has `model`, `network` and `default = ["model"]`.
Each step uses these two sets of Cargo flags.

```text
--no-default-features --features network
--no-default-features --features model
```

The runner omits `default` from the first run because it enables `model`.
The same rule covers indirect aliases. An empty list selects `--all-features`.
The planner rejects unknown names, duplicate names and separate features that enable each other.
It skips an empty combined group. A package with only isolated features runs each one once.

The macOS and Windows test jobs also omit Linux features and their aliases.
Desktop targets, WebAssembly checks and hosts that need special tools or runtime roles
keep explicit profiles. Use `runs` and `clippy-runs` only for these exceptions or a
required test without default features. Do not mix these profiles with `separate-features`.

A package can set timeouts and set checks to `enforce`, `report` or `off`.
A package that skips all checks must state a reason.

A package can also set environment variables for its cargo commands with an
`env` table, e.g. `env = { CARGO_BUILD_JOBS = "1" }` for a crate whose rustc
needs most of the runner's 16 GB (`foundation_deployment_cloudflare`: its lib
and the lib's unit-test build would otherwise compile at the same time and get
OOM-killed). `env` merges key by key over `[defaults.env]`, applies to every
step, and a variable already set in your environment wins, so you can override
it locally (`CARGO_BUILD_JOBS=4 make ci-package PACKAGE=...`).

## Running it locally

```sh
make ci-list                          # every package and its settings
make ci-plan                          # what your branch affects (BASE=origin/master)
make ci-package PACKAGE=foundation_ai # fmt + build + clippy + tests, as CI runs them
make ci-package PACKAGE=foundation_ai STEP=test
```

The toolchain is pinned in `rust-toolchain.toml`. Bump it deliberately, and
run the affected packages when you do.

A doc-test runs `rustdoc --test` after the build phase, when Cargo has released
its build locks. Cargo takes the build-directory lock exclusively for a build,
so a second worktree can replace the `--extern` files that rustdoc reads. For
the test step, the runner sets `RUSTDOC` to itself. The wrapper holds a shared
lock on the build directory and an exclusive lock on each build unit while
rustdoc runs. A concurrent build in the shared target then waits instead of
replacing the inputs. The wait is bounded by `rustdoc-lock-timeout-seconds` in
`[defaults]` (600 seconds). See `foundation_ci::rustdoc_lock`.

To run exactly what CI runs, in the same environment, use the image:

```sh
docker run --rm -it -v "$PWD:/w" -w /w ewestudios/ewe-platform-ci:latest bash
cargo run --locked --profile uat -p foundation_ci -- link-submodules   # inside the container
cargo run --locked --profile uat -p foundation_ci -- run foundation_ai
```

## Other workflows

- **Platform images (publish)** (`platform-images-publish.yaml`): builds and
  smoke-tests both image flavors (default and CUDA), tags `latest`, and
  rebuilds weekly for security updates.
- **Release binaries** (`release.yaml`): on `v*` tags (and by hand), builds
  release binaries inside the image and attaches them to the release.
- **Windows and macOS (VMs)** (`platform-vms.yaml`): nightly and manual runs
  in the Windows/macOS VM images (dockurr, QEMU/KVM). Windows runs on
  `ubuntu-latest`, either over SSH or as an ephemeral just-in-time runner.
  macOS runs only on a self-hosted Linux host that is Apple hardware. See
  [`platform-images/README.md`](platform-images/README.md#windows-and-macos-vm-images).
