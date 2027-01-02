# Sandbox operator guides

Use these guides to repeat a sandbox workflow from a terminal. The operator
downloads, driver requirements, and supported platforms are in the
[operator reference](../../../../docs/sandbox.md).

## Named Linux hosts

| Guide | Verification |
| --- | --- |
| [Run Docker and Firecracker from one Mac](hosts/how-to-run-two-drivers-from-macos.md) | A Mac enrolled once and ran both drivers on the same Linux host. The staged Firecracker guest reported Linux 6.1.155. Both named sandboxes stopped. |
| [Enroll a Linux host](hosts/how-to-enroll-a-linux-host.md) | The same Mac enrollment accepted a signed invitation. [Enrollment tests](../../tests/serve/enrollment.rs) cover reuse, expiration, and invalid signatures. |
| [Provision a bare-metal Linux host](hosts/how-to-provision-a-baremetal-host.md) | [Bare-metal CLI tests](../../tests/baremetal_cli_tests.rs) verify `baremetal verify`, `baremetal provision`, and CLI help with a mock SSH backend. Live Ubuntu 24.04 GCP Spot VM provisioning passed dual-port SSH migration (`22` to `5600`), UFW (`51820/udp`, `5600/tcp`), `/dev/kvm`, `/dev/net/tun`, and Docker `29.1.3`. |
| [Deploy a native Linux systemd service](hosts/how-to-deploy-a-systemd-service.md) | [Systemd deploy tests](../../tests/systemd_deploy_tests.rs) verify deterministic packaging, archive unpack, path-traversal rejection, `ewe-<name>.service` rendering with a fake `CommandRunner`, and `ewe_sandbox deploy systemd --help`. Live Ubuntu 24.04 host deployment remains pending. |
| [Run GitHub Actions runners on bare-metal Linux](hosts/how-to-run-github-actions-runners-on-baremetal.md) | A live Ubuntu 24.04 GCP Spot VM ran two `systemd` runner slots (`linux-runner-1` and `kvm-runner-1`) in `online` / `idle` state with `ensure-runner` auto-start and `ubuntu-latest` fallback wired into CI workflows. |
| [Connect to a host over WireGuard](hosts/how-to-connect-over-wireguard.md) | Linux commands on a Mac enrolled and reconnected to the same native Dark Tower service. Docker create, execute, stop, and device revocation passed. |
| [Register a Linux host with a bearer token](hosts/how-to-register-a-host-with-a-bearer-token.md) | A fresh Mac registration used an explicit certificate and token to run and stop a named Docker sandbox on Linux. [Server tests](../../tests/serve/mod.rs) check certificate trust and token rejection. |
| [Register an existing named host slave](hosts/how-to-register-a-named-host-slave.md) | A hosted Linux run used private Unix sockets for two named slaves. Duplicate names, a credential mismatch, a control-plane restart, and cleanup passed. [Named slave tests](../../tests/named_slaves/) cover these cases. |
| [Forward a private control socket](hosts/how-to-forward-a-private-control-socket.md) | A Mac client used a private Secure Shell (SSH) forward to run and stop a Docker sandbox on Linux. |
| [Deploy a workload to a named host](hosts/how-to-deploy-a-remote-workload.md) | Separate virtual filesystem roots check staged file digests. A physical Firecracker check used independent client and host directories on Linux. |
| [Deploy the versioned agent preset](hosts/how-to-deploy-agent-rpc-preset.md) | Staged Docker and Firecracker images stream three model events through the authenticated service route. Both selectors and failed startup credential checks preserve the named service. A Cloudflare project task applies the catalog modules and pinned image through the project authority. |
| [Deploy decision models with ewe_sandbox](how-to-deploy-decision-models.md) | [Decision deployment acceptance tests](../../tests/decision_deployment_acceptance.rs) and [agent-rpc decision plan tests](../../../foundation_ai_agentrpc/tests/decision_deploy_plan_tests.rs) verify `PresetStartup`, `ServeManifest`, and Cloudflare `Binding::Ai` plans across Linux, macOS, Windows, and Cloudflare targets. Live hosted rollout remains pending. |
| [Report a changing router address](hosts/how-to-report-a-router-address.md) | The native Linux adapter queried Dark Tower’s gateway and validated the result against a controlled destination. |

## Local operations

| Guide | Verification |
| --- | --- |
| [Recover an interrupted sandbox task](local/how-to-recover-a-sandbox-task.md) | The [task history tests](../../tests/task_history/) check saved intent, owner scope, and synchronized events. The [provider tests](../../tests/deploy/workload_provider.rs) check Worker module readback. |
| [Check a background command after a request deadline](local/how-to-check-background-command-deadlines.md) | The owner reads the original output and exit status after a request deadline or disconnect. |
| [Run local sandboxes](local/how-to-run-local-sandboxes.md) | A fresh Linux home ran a named Docker create, execute, and stop. [Native host tests](../../tests/native_host/) and [named lifecycle tests](../../tests/named_slaves/) cover local driver and routing behavior. |
| [Bind existing native sandbox storage](local/how-to-migrate-native-storage.md) | The CLI tests on Apple Silicon macOS display resolved paths, reject mismatched confirmation, and reopen preserved files. |
| [Import and verify a sandbox image](local/how-to-import-a-sandbox-image.md) | Apple Silicon libkrun and Dark Tower Firecracker guest proofs pass. The CLI test checks build exports for relative and absolute contexts. The guide covers import, observer disconnects, list, and run with a local Docker image. Windows output comparison remains pending. |
| [Build an image on a sandbox host](local/how-to-build-images-on-a-sandbox-host.md) | Submit an accepted build and recover it by its original receipt. |
| [Create a named host slave](local/how-to-create-a-named-host-slave.md) | A hosted Linux run created, executed in, and stopped an owned host process. Duplicate names, a failed launch with no stale reservation, and cleanup passed. [Named slave tests](../../tests/named_slaves/) cover these cases. |
| [Boot a disk built from archive layers](local/how-to-boot-a-composed-disk.md) | The preview builds an unmounted disk and checks a fixture file after a real guest boot. |
| [Run guests with a selected kernel](local/how-to-run-guests-with-a-selected-kernel.md) | The [Firecracker demo](../../examples/firecracker-sandbox-demo/README.md) checks two guests, guest identity, published services, and clean stop. The [agent demo](../../examples/sandbox-agent-demo/README.md) checks two-guest workloads on Firecracker and libkrun. [libkrun tests](../../tests/libkrun/e2e.rs) cover the runtime directly. An Apple M5 [builds local image metadata](local/how-to-run-guests-with-a-selected-kernel.md#record-a-kernel-name-for-a-local-image) with no registered driver. |

## Release and builds

| Guide | Verification |
| --- | --- |
| [Run the linked Firecracker host](release/how-to-run-linked-firecracker.md) | Build a staged Linux package and check the linked monitor and production filters. [Recover a surviving guest](release/how-to-run-linked-firecracker.md#recover-a-surviving-guest). [Recover published services](release/how-to-run-linked-firecracker.md#recover-published-services). |
| [Check local readiness](release/how-to-install-staged-release-artifacts.md#check-local-readiness-with-the-preview-operator) | The preview operator checks the default driver, release files and optional capabilities. |
| [Install staged release artifacts](release/how-to-install-staged-release-artifacts.md) | The AMD64 guest and Firecracker kernel installed into a clean Linux home. A named guest using both versioned references reported Linux 6.1.155 and Alpine 3.22.8. [The agent preset request](release/how-to-install-staged-release-artifacts.md#verify-the-installed-agent-preset) passes in the installed Firecracker guest on Linux and the libkrun guest on macOS. [Install tests](../../tests/install/) cover catalog acceptance and verification failures. |
| [Install private libkrun](release/how-to-install-private-libkrun.md) | Signed package installation, runtime diagnosis, guest boot, and repair on Linux or Apple Silicon macOS. The [signed runtime fixture](../../tests/install/private_runtime_download.py) also checks private shared dependencies. |
| [Install private libkrun on Apple Silicon](release/how-to-install-staged-release-artifacts.md#apple-silicon-execution-host) | The Apple M5 checks verify package and standalone installation, reuse, boot, and repair. |

## Cloudflare

Use the [Cloudflare container guide](cloudflare/how-to-run-a-cloudflare-sandbox.md) to [reopen a personal deployment](cloudflare/how-to-run-a-cloudflare-sandbox.md#reopen-a-personal-deployment).
The [container example](../../examples/cf-sandbox-demo/README.md) and
[project example](../../examples/cf-sandbox-project/README.md) cover related
workflows. [Worker tests](../../tests/e2e_cloudflare/) and
[product tests](../../tests/e2e_cf_product/) exercise the corresponding paths.
Use the [product image isolation guide](cloudflare/how-to-run-a-cloudflare-sandbox.md#check-isolation-in-a-cloudflare-sandbox-product-image) to check two sandboxes from one product image.
The [paired personal agent guide](cloudflare/how-to-verify-paired-personal-agent-workers.md) checks independent owner routes and model state.
A local Worker test and a hosted Cloudflare container run are separate checks.
The [local Create stream check](../../tests/e2e_cloudflare/mod.rs) uses a real container.
It checks acceptance, a heartbeat during preparation, one ready result, and stop.
A hosted check for the same progress sequence remains open.

## Usage checks

| Check | Guide and scope |
| --- | --- |
| [Docker integration tests](../../tests/docker/) | [Local Docker](local/how-to-run-local-sandboxes.md#docker-on-linux). The tests exercise container execution and [current state inspection](local/how-to-run-local-sandboxes.md#read-a-docker-containers-current-state). |
| [Firecracker integration tests](../../tests/firecracker/) | [Local Firecracker](local/how-to-run-local-sandboxes.md#firecracker-on-amd64-linux). Live microVM checks require Linux with KVM. |
| [Signed private firmware test](../../tests/install/private_runtime_download.py) | [Local libkrun](local/how-to-run-local-sandboxes.md#libkrun-on-linux-and-apple-silicon-macos). The test covers first install, version selection, reuse, repair, and guest boot. |
| [Local package installation test](../../tests/install/private_runtime.rs) | [Local libkrun](local/how-to-run-local-sandboxes.md#libkrun-on-linux-and-apple-silicon-macos). The test covers package relocation, firmware repair, and guest boot. |
| [Guest image tests](../../tests/e2e_images/) | [Selected kernels](local/how-to-run-guests-with-a-selected-kernel.md). The tests exercise the image build path. |
| [Release guest tests](../../tests/slave/release.rs) | [Staged installation](release/how-to-install-staged-release-artifacts.md). The tests exercise the release guest path. |
| [Host client tests](../../tests/host_client/) | [Managed enrollment](hosts/how-to-enroll-a-linux-host.md). The tests cover saved host records and credentials. |
| [Control image example](../../../../infrastructure/sandbox_control_image/README.md) | [Managed enrollment](hosts/how-to-enroll-a-linux-host.md). The image example documents its own deployment and storage setup. |
| [Worker example](../../../../infrastructure/sandbox_worker/README.md) | [Cloudflare container](cloudflare/how-to-run-a-cloudflare-sandbox.md). Account provisioning and Worker deployment also need the example's setup. |

## Evidence gaps

- The staged proof covers AMD64. Real Arm64 Firecracker boot and the public
  release catalog download remain pending.
- The saved WireGuard credentials have [integration coverage](../../tests/serve/wireguard.rs).
  A manual network switch with the same enrolled host remains pending.
- Windows remote operation and Intel Mac runtime packaging have no matching
  operator proof in this index. The deployment guide records its tested clients.
- The [Cloud Run agent example](../../../foundation_ai_agentrpc/examples/cloud-run-agent/README.md)
  runs an agent on Cloud Run. It uses a separate mechanism.

## Record a usage check

Give each sandbox demo, check, or manual usage test a linked how-to. Reuse a
guide when the commands exercise the same workflow. Link the proof from this
index or the guide. Include the machines, prerequisites, direct commands,
expected output, and cleanup. State which commands ran and which configuration
they used. Identify staged assets, simulated checks, and pending live evidence.

[Deploy a Worker to a Cloudflare project](cloudflare/how-to-deploy-worker-to-project.md). The hosted route receipt records the initial provider error and the application response.
This preview covers the prepared Worker format and the project publication authority.
Hosted named publication still needs its acceptance checks.

[Deploy durable promise workers on Cloudflare](cloudflare/how-to-deploy-promise-workers-cloudflare.md). The [cf-promise example](../../../foundation_durables/examples/cf-promise/README.md) builds for `wasm32-unknown-unknown`, and [workload build tests](../../tests/deploy/workload_build.rs) verify Durable Object bindings and `new_sqlite_classes` migration forwarding. Hosted Cloudflare deployment remains pending.

[Deploy Artificial Intelligence JavaScript providers on Cloudflare](cloudflare/how-to-deploy-ai-js-providers-cloudflare.md). The [Cloudflare Worker example](../../../foundation_ai_js_providers/examples/cloudflare_worker/README.md) passes local Cloudflare `workerd` tests ([worker.test.mjs](../../../foundation_ai_js_providers/examples/cloudflare_worker/test/worker.test.mjs)) and `wrangler deploy --dry-run` on Apple Silicon macOS. Live Cloudflare deployment remains pending.

[Deploy a secrets vault Worker on Cloudflare](cloudflare/how-to-deploy-secrets-vault-cloudflare.md). Local Miniflare tests verify Durable Object and Service-Binding isolation in [test_service_binding.mjs](../../../foundation_secrets/examples/cf-private-secrets-worker/test_service_binding.mjs). Live `ewe_sandbox` Cloudflare Edge deployment runs in Wave 7 and operator verification.

[Provision and verify two personal agent Workers](cloudflare/how-to-provision-a-personal-cloudflare-worker.md#verify-two-personal-agent-workers).
This check uses two approved identities and verifies cross-owner denial before the model call.
