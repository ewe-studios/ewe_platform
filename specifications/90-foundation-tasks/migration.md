# Task migration inventory

| Owner | Initial callers | Task entry |
|---|---|---|
| Native package | `scripts/ui_native/build-android.sh`, `build-ios.sh`, and native release preparation | `native:build-android`, `native:build-ios` |
| Native bindings | `generate-bindings.sh`, `sync-android.sh`, and `sync-ios.sh` | `native:bindings:generate`, `native:bindings:sync-android`, `native:bindings:sync-ios` |
| Native examples | Todo build and test scripts under `scripts/ui_native` | `native:todo:prepare-ios`, `native:todo:test-ios`, `native:todo:test-android` |
| Native release | Native release workflow, package release guide, and scripts under `scripts/ui_native/release` | `native:release:prepare`, `native:release:verify`, `native:release:publish` |
| Starter applications | Apple and Android independent application checks under `scripts/ui_native/release` | `native:release:test-ios-starter`, `native:release:test-android-starter` |
| Wire package | `scripts/ui_wire` and its repository automation callers | Wire task set |
| Toolchain | `scripts/toolchain` and mise setup and check entries | Toolchain task set |
| Continuous integration | `scripts/ci`, `ci/packages.toml`, and workflow entry points under `.github/workflows` | Build and verification task sets |

The central `platform` executable and the package's `native-task` executable register the same native task set.
The table identifies the original callers. The checks below record current paths.

## Task ownership for builds and deployments

The owner requests complete migration. The owner approves implementation, including a dedicated foundation_ci package.
A registered Rust task owns each build and deployment operation from validation through cleanup.
A task can invoke native tools or use a native shell where the platform requires one.
Starting a repository script from a task still leaves the operation outside the task.
Move shared operations into the owning Rust task library.
Implement each operation directly in Rust when possible. Invoke platform tools directly through the task process interface.
Retain a helper script only when the execution environment requires it and no supported Rust path exists. Document that requirement.
Keep required helper scripts under the owning task’s `tasks/scripts/` directory and embed them in its binary.
Select the embedded implementation for the platform that executes it. Remove the old checkout-relative invocation.
Keep workflow triggers, permissions, scheduling, and secret bindings in workflow configuration.

```mermaid
flowchart LR
    D[Developer] --> T[Registered task]
    W[Workflow job] --> T
    T --> P[Task process backend]
    P --> N[Native tool or shell]
    T --> R[Result and artifacts]
```

Developers and workflow jobs call the same task for each operation.

### Continuous integration package

Create `foundation_ci` as a Rust package with a command executable and registered tasks.
Keep its bootstrap independent of the main platform executable and the build products it tests.
Read package policy from `ci/packages.toml`. Preserve the existing matrix output for GitHub Actions.
Use the task process backend for Cargo, native tools, and required shell commands.
GitHub Actions installs the host prerequisites and starts the executable.
Local callers use the same commands. Verify the Python and Rust outputs before switching callers.

### Execution order

1. Trace every repository-owned caller from workflows, composite actions, Make, mise, package commands, containers, examples, and installation guides.
2. Record its existing arguments, environment, outputs, exit codes, platform, cleanup, and downstream consumers.
3. Establish a clean checkout bootstrap using Cargo or a verified task executable for the target host.
4. Test startup before generated bindings, images, or the products under construction exist. Break any bootstrap dependency cycle.
5. Finish native builds, bindings, archive creation, staging, signing, release verification, starter checks, and publication.
6. Migrate wire generation, web modules, generated services, and build prerequisites.
7. Migrate tool installation, image construction, virtual machines, guest provisioning, and deployment operations reachable from the build graph.
8. Migrate continuous integration planning, package selection, platform gates, packaging, publication, and release recovery.
9. Switch all callers and documentation. Remove old launchers and references from tracked source and generated templates.
10. Inspect installed commands from outside the checkout. Verify every command that promises installed use.

### Verification

- Compare old and new build outputs on identical inputs. Check executable names, archives, generated sources, and dependency locks.
- Test Linux, macOS, and Windows operations on their platforms. Preserve affected-package selection and concurrency limits.
- Exercise cancellation, child cleanup, bounded streaming output, failure status, and private input through the existing process backend.
- Test publication against temporary local registries. Check signature validation, checksums, receipts, retries, and recovery after interruption.
- Test clean startup, installation, and execution with retired scripts absent.
- Add a regression check for first-party build or deployment entry points that bypass the task system.
- Keep third-party tool internals under their upstream owner's control. Call test programs directly where tasks own their build and execution.
- Record evidence for each migrated caller. Mark unfinished paths explicitly until all callers pass.

### Reusable JavaScript build

[Feature 1](features/01-shared-javascript-build/feature.md) specifies the shared library, Cargo caller, and runtime task.

### Approved build groups in package policy

A build group selects checks that span independent Cargo projects. The owner approves this design for implementation.
Declare each group in a separate `[groups.<name>]` table in `ci/packages.toml`.

| Group | Owned directory | Recipe | Cargo members built by the recipe |
|---|---|---|---|
| `examples` | `examples` | `example-applications` | `answerme-agent` |
| `wasm-tests` | `backends/foundation_core/integration/wasm_tests` | `wasm-runtime-tests` | None |

Each table declares `directory`, `recipe`, and `build-members`. The recipe selects a typed Rust operation.
Cargo metadata supplies the names, directories, dependencies, and tool requirements of actual workspace packages.
Each group inherits tool requirements from its listed Cargo members.
The directory assigns changed files to the deepest matching package or group.
An inherited tool requirement does not add an affected-package dependency.
The existing `[packages.<name>]` tables continue to control platform runs, time limits, and opt-outs.

Reject duplicate package or directory ownership, unknown recipes, missing Cargo members, absolute directories, and directories outside the checkout.
Compare both group plans and affected-file reasons with the current planner.
Test renamed groups, empty member lists, invalid references, platform opt-outs, and nested Cargo package ownership.

### Verified caller changes on 2026-11-24

| Owner | Registered command or package | Verified callers and results |
|---|---|---|
| Cloudflare | Account commands, D1 and R2 operations, local service control, and six integration test commands | Tests verify credentials, pagination, worker ownership, and cleanup. The real local service passed 29 storage and file system tests. |
| Linux host setup | `toolchain:install-testbed`, `toolchain:install-quickemu`, and `images:download-macos` | Seven mise commands call these tasks. Local command fixtures check package selection, arguments, and failure status. |
| Build hooks | `build:install-hook` | An independent Cargo package installs each provider. A repeat check preserves its files. |
| Application assets | `foundation_codegen`, `foundation_resources`, and `foundation_wasm_ui` | Todo and an external application build in both profiles. Chromium loads one script from the moved Todo release. |
| Native applications | `native-task` and the native task set | The release workflow calls Rust. Local tests check archives, tag conflicts, staging, and signing. |
| Wire generation | `wire-generate`, `wire-check`, and `wire-bundle` | The workflow and mise use the same generator. Four language outputs and the browser file match. |
| Host tools | `toolchain-check`, `toolchain-wire`, and Android and Apple proof tasks | A real Android package and a Swift library build. The test fixtures check repeat runs and failures. |
| Workspace verification | `foundation-ci` | GitHub Actions, Make, and mise use the planner. It checks package archives, lockfiles, package selection, and release retries. |
| Virtual machine host | `images:vm-up` and `images:vm-down` | Nushell forwards host options. A Docker fixture verifies both commands, storage, and loopback ports. |
| Guest readiness | `images:vm-wait` | An isolated SSH service verified login, a missing marker, and a completed marker. Fixtures check replacement and failed provisioning. |
| Guest transfer | `images:vm-push` and `images:vm-pull` | OpenSSH transferred binary data in both directions. Tests check exclusions, retry errors, and existing local files. |
| Guest provisioning | `images:vm-provision` | A loopback guest installed the selected image layer. Installer failure returned status 37 and kept its log. |
| Guest diagnostics | `images:vm-logs` | A real loopback service returned a log. Disconnection preserved the previous file and returned status 255. |
| Guest runner status | `images:vm-runner-alive` and `images:vm-wait-runner` | Both tasks preserve connection failures. Tests check running, finished, and timeout cases. |
| Guest command execution | `images:vm-exec` | The task writes the prologue and script to the guest and streams both output streams. Fixtures check the exit status and a write failure. |
| Guest runner startup | `images:vm-runner` | The task starts the just-in-time runner and checks it after a wait. Fixtures check an empty config, a runner that exits at once, and an SSH failure. |
| Container execution | `linux`, `link-submodules`, and virtual machine host checks | Local Linux containers exercise command failure, cleanup, and console access. Git fixtures verify baked source selection. |
| Image planning | `image-prepare`, `image-settings`, `image-exists`, and `image-promote` | Seven plans match the previous hashes. A local Docker substitute checks missing images, retry, failure, and tags. |

The standalone command registers the workspace build, check, format, audit, documentation, and publication tasks.
Make and mise dispatch those operations to the same task set.

### Remaining caller changes

| Gate | Current evidence | Remaining work |
| --- | --- | --- |
| Linux release archives | The published default image builds seven packages and installs eight executables from one verified archive on a clean hosted runner. | Complete. [Hosted verification](https://github.com/ewe-studios/ewe_platform/actions/runs/46291237381/job/141435096098) |
| Graphics processor archive | The release workflow has an optional CUDA selection. The owner defers its hosted dispatch and uploads. | Keep hardware execution and publication deferred. |
| Guest first stage | The workflow installs the pinned task runner on the host. A fresh local install exposes both guest command entries. Local fixtures cover guest commands and runner startup. | Verify a clean guest without Cargo or a checkout. Confirm whether the first-stage tool belongs on the host or in the guest image. |
| Native guest execution | The last selected macOS job waits 24 hours and cancels without a runner or job steps. The repository and organization runner lists are empty. The current Windows guest reaches Boot Manager and never answers SSH. | Run the macOS guest commands and just-in-time runner on the configured Apple hardware host. [macOS guest job](https://github.com/ewe-studios/ewe_platform/actions/runs/42348938551/job/128335944571) · [Specification 96](../96-windows-task-verification/requirements.md#fresh-guest-checks) |
| Legacy WebAssembly fixtures | The old aliases keep their names and point to current build or test commands. The checked-in demo remains available through `assets:wat`. | Complete. All six Make and four mise entries report the migration command. |
| Manual Cargo publishing | Make and mise forward the explicit package list to the typed task. The task validates all supplied packages before it starts Cargo. | Complete. Both wrappers forward names and dry-run arguments. The typed validation test passes. |
| Google Cloud generation | The converter preserves nested Google Discovery methods and response schema references. The generator registers the output modules and package features. | Complete. The real dry run covers 303 inputs. An independent consumer passes an encoded path and reads typed response bytes. |

[Historical release job](https://github.com/ewe-studios/ewe_platform/actions/runs/45747262239/job/139671154700) · [Legacy fixtures #792](https://github.com/ewe-studios/ewe_platform/issues/792) · [Publication inputs #793](https://github.com/ewe-studios/ewe_platform/issues/793) · [Google Cloud inputs #794](https://github.com/ewe-studios/ewe_platform/issues/794)

#### Nonwriting checks

Run the Foundation Tasks and continuous integration packages with the shared User Acceptance Testing (UAT) target directory.

```sh
CARGO_TARGET_DIR=/Volumes/Outside/cargo-target cargo test --locked --profile uat -p foundation_ci -p foundation_tasks --tests
CARGO_TARGET_DIR=/Volumes/Outside/cargo-target cargo test --locked --profile uat -p foundation_ci -p foundation_tasks --doc
```

The macOS run passes 42 continuous integration tests and 20 task tests.
The separate Rustdoc run passes. The first combined run fails in Rustdoc with missing dependency metadata. [Issue 1394](https://github.com/ewe-studios/ewe_platform/issues/1394)

- Install the host runner into an empty directory with `cargo install --locked --offline --profile uat --path backends/foundation_ci --root <directory>`.
  Run `foundation-ci --help` and both guest task help commands from that directory.
- Run `cargo metadata --locked --offline --no-deps --format-version 1`. Check the default and CUDA package selections from `.github/workflows/release.yaml`.
- Run `cargo metadata --offline --no-deps --format-version 1 --manifest-path examples/intro/Cargo.toml`. Cargo rejects the old example workspace path.
- Run `foundation-ci task run workspace:publish foundations_ext --dry-run`. The task reports an invalid package selection and exits with status 1.
- Run `bash -n scripts/gen_gcp_apis.sh` and `bash -n scripts/gen_all_gcp.sh`. The shell accepts both wrappers.
- Run `genapi generate gcp --features --dry-run`. The command analyzes all 303 inputs without writing output.
- Run `genapi generate gcp --spec abusiveexperiencereport --output-dir <consumer>/src/providers --features`.
  Build the consumer with `--features gcp`. Verify that its client keeps the encoded path and reads the response into `SiteSummaryResponse`.

Public browser package installation and both public Native UI starter jobs pass.
The generic binary installation has separate hosted evidence below.
[Hosted starter verification](https://github.com/ewe-studios/ewe_platform/actions/runs/46265566561)

Specification 91 owns native Windows resource staging.

#### Archive verification and remaining guest checks

1. Add a verification-only selection to the generic release workflow. Use a pinned, published default image by digest.
2. Build the seven default packages on a clean hosted runner. Use the same archive task as a release.
3. Extract every archive into a fresh directory. Verify its checksum and run each executable through its public entry point.
4. Disable image publication, CUDA jobs, artifact upload, and release attachment for that selection. Keep publication behavior for the existing release events.
5. Decide where the first-stage tool runs. The current host task can run an explicit command through the guest's preinstalled shell.
6. Check readiness and run that command in the guest's temporary directory before the host transfers a checkout. The guest needs no Cargo.
7. If the tool must run in the guest, add a pinned executable through the existing image provisioner. Verify its provenance and checksum.
8. On a configured macOS guest, verify command exit status and just-in-time runner startup, exit, and cleanup in separate runs.

The verification job at `b3a463db4` uses the approved published image digest.
The checksum passes. The job runs six help commands, a protocol compiler probe, and a Keychain configuration request.
All five image, distribution, and release attachment jobs are skipped. The run lists zero uploaded artifacts.
[Verification job](https://github.com/ewe-studios/ewe_platform/actions/runs/46291237381/job/141435096098)
The guest tool placement remains an owner decision.
[Current hosted guest run](https://github.com/ewe-studios/ewe_platform/actions/runs/46263493070)

The legacy WebAssembly commands select old artifacts. The current test and build tasks have separate contracts.
A diagnostic can point to `foundation-ci run wasm-tests` and `workspace:build-wasm-matrix`.
Restoring the old outputs requires an isolated fixture manifest and the supported JavaScript runtime.

The manual publication wrappers can forward an explicit selection to `workspace:publish`.
The owner chooses explicit input. The typed task validates the complete list before it starts publication.

### Proposed shared Cargo target for application builds

Reuse the caller's Cargo configuration for local builds. Keep generated files and package staging in their current output directories.
A staging directory contains files for the final package. It is not a Cargo target directory.
When the caller has no target override, Cargo selects its normal configured directory.

| Entry | Current call and target selection |
| --- | --- |
| Todo server and generated browser application | Each host build script calls `ResourceBundler::web().with_browser(...).build()`. The browser producer compiles the application and its companion packages in `OUT_DIR/browser-target`. This is a separate Cargo target root even when the parent directory is in the shared target. |
| Generated Android and Apple applications | Native project preparation calls `project::libraries::{android,apple}`. Host bindings and every cross-compile force the library crate's `target` directory. |
| Framework Android package | `native:build-android` and native release preparation call `android::build_at`. It clears Cargo's environment and forces a new temporary target directory for each library. |
| WebAssembly testbed | Browser, WebAssembly System Interface (WASI), and binding test commands call `wasm::build`. It guesses a workspace or crate directory and forces its `target` subdirectory. |

The generated direct native scripts already accept `CARGO_TARGET_DIR`. Make their artifact lookup use Cargo's reported paths too.
Check the Android and Apple resource preparation paths separately. Their Cargo commands already inherit the caller's target setting.

#### Browser preparation

```mermaid
sequenceDiagram
    participant Task as Application task
    participant Cargo
    participant Script as Host build script
    Task->>Cargo: Build browser variants
    Cargo-->>Task: Report current artifacts
    Note over Task: Bundle and write receipt
    Task->>Cargo: Build host with receipt
    Cargo->>Script: Stage resources
    Script-->>Cargo: Report staged output
```

The application task finishes all browser compilation before Cargo starts the host build script.

1. Run browser preparation before the server Cargo command. A top-level application task owns both steps in order.
2. Compile the application and companion variants with their current features and WebAssembly target. Use the caller's Cargo configuration.
3. Collect each Cargo artifact before building another variant of that package. Generate bindings and collect dependency inputs.
4. Finish the browser bundle in a temporary stage. Verify its files before publishing the receipt atomically.
5. Give the host build script a receipt for the package and profile. Check inputs, tool versions, target, features, and output digests.
6. Import the verified bundle through the existing resource stage. Keep the release embed and development file behavior.
7. Keep the public resource bundler APIs. Add a preparation entry and a receipt input. Define the direct Cargo behavior before changing existing calls.

An outer Cargo build waits for its build script. A child Cargo command can wait for a lock that the outer invocation owns.
Cargo also uses different lock scopes for different invocations. A passing build with two profiles does not establish that every supported profile can share the same root.
The build script must do no Cargo compilation after this change. A profile change or lock-file removal is unsafe as a general solution.

Existing Todo documentation starts the server with plain `cargo run`. Fresh direct Cargo currently prepares browser code from source.
The task can preserve the resulting server and browser outputs. A direct Cargo invocation can consume a valid receipt.
Without a receipt, a supported direct invocation must report the exact preparation command to run first.
This changes the fresh direct Cargo entry. Existing projects pinned to the earlier resource release keep their current build hook.
Retain direct resource-only and WebAssembly cross-compile behavior. Check third-party public resource bundler callers before finalizing compatibility.

#### Native and testbed artifact selection

- Remove the forced target paths. Pass the target override explicitly through commands that clear their environment.
- Use Cargo's reported package, target, and artifact filenames. Require the expected library or executable for each requested architecture and profile.
- Use the existing Cargo NDK output staging option for Android. This copies shared objects without selecting a separate Cargo target.
- Stage each reported artifact before the next build can replace the same output name. Check concurrent builds with the same library name and different inputs.
- Keep Gradle, Xcode, and the generated scripts as supported entry points. Keep generated native output paths and resource receipt behavior.
- Verify entry points launched by `cargo run` when the caller and the invoked build use the same profile.
- Scope the WebAssembly fallback to files that the requested compilation can prove it produced. A shared dependency directory can contain stale artifacts.
- Preserve the testbed's missing-artifact and multiple-test-target errors. Check the browser, bindings, and WASI commands with distinct build outputs.

#### Acceptance checks

- Run all product commands with the configured shared target. Trace each child Cargo command and its reported output directory.
- Run Todo and a newly generated browser project from an empty preparation directory. Check fresh and repeated builds, changed inputs, and receipt rejection.
- Compare development bundle files and release embedded bytes with the current output. Verify the application and companion modules each load.
- Build native debug and release variants through both framework commands and the direct Gradle or Xcode commands. Compare the staged native and resource files.
- Run WebAssembly browser and WASI tests with unrelated artifacts present in the shared directory. Test two outputs so ambiguity remains an error.
- Verify that failed preparation leaves the last complete output usable and reports the failure to the caller.

The owner approves this design. Todo uses the prepared receipt for a direct Cargo server build.
The browser testbed and WebAssembly System Interface (WASI) smoke test use the shared target.
The native task suite passes on macOS. The standalone scripts stage artifact paths that contain spaces.
The generated browser project passes debug and release builds using the local registry.
The resource change uses the next compatibility series, `foundation_resources-v0.2.0`.
The generated project uses `foundation_ui_project-v0.1.1`.
Published native starters keep their Native UI 0.1.5 runtime and context 0.0.4.
The new resource crate remains a build dependency in their shared application package.
The older Native UI crate uses the 0.1 resource series for its runtime.

The future `ewe_ui-v0.1.1` release also needs the updated native task crate.
Its Rust packages must use one context version where they exchange typed values.
Check the native runtime, graphics, Connect transport, and WebAssembly package graph before that release.
Verify the complete graph in a local registry first. Existing public releases remain immutable.
The public command release needs a separate approval.
