# Sandbox Cargo features

A Cargo feature selects Rust code or dependencies at build time. A target condition selects code for an operating system or processor.

## Audit

The inventory at `964ab9fdc` covered library modules, binaries, tests, generated source, and the build script.
It included 62 Cargo features. Of these, 29 had empty dependency lists.
An empty list can still select code. For example, `libkrun` selects the driver implementation.

The Firecracker driver always requested all 26 generated operation groups.
Its parent module already required the driver. No workspace consumer could select one group independently.
The generator now puts these operations under the single `firecracker` feature.
Other generated providers keep their existing group selection.
The separate `firecracker_all` and `dual-container` features also had no independent effect.

The audit identified 30 conditions already guaranteed by their parent modules.
It found another 14 conditions already guaranteed within the same expression.
These included control service branches, command imports, installer driver selection, and test registration.
The shared publication timer must also compile in a guest-only build.

## Retained features

| Features | Purpose |
| --- | --- |
| `default` | Select the standard library profile and its default driver and artifact support. |
| `control`, `testing` | Provide control-plane services and opt-in simulation tools. Contract-only builds omit both. |
| `cli`, `operator-cli` | Build the command parser and select all operator capabilities. |
| `slave`, `guest-services`, `slave-cli` | Select the guest runtime, service supervision, and the standalone slave executable. |
| `artifacts`, `artifacts-remote` | Load local guest files and optionally download published artifacts. |
| `images` | Build and import guest images with their additional tools. |
| `firecracker`, `docker`, `libkrun` | Select independent driver implementations. |
| `libkrun-runner` | Build the process entry point that loads the libkrun library. |
| `installer-runtime`, `installer` | Expose installation tasks and select their operator command. |
| `provider` | Adapt sandbox services to the deployment platform provider. |
| `native-lan`, `managed-oauth`, `native-wireguard` | Add native enrollment, managed sign-in, and WireGuard connections. The client helpers need the operator CLI role (`deploy-cloudflare-cli`) or the installer role (`installer-runtime`). |
| `workload-client`, `workload-delivery` | Send a workload from a client and receive it on a host. |
| `cloudflare`, `deploy-cloudflare` | Run a Cloudflare control plane and provision it from an operator host. |
| `deploy-cloudflare-cli`, `deployment-project-task` | Select the operator deployment command and the reusable project task. |
| `deployment-registry-files`, `deployment-registry-db` | Select file or database storage for deployment records. |
| `deployment-registry-db-tests`, `deployment-registry-do-sql` | Use the test database or a Cloudflare Durable Object database. |
| `address-reporter`, `address-reporter-cloudflare`, `address-reporter-service` | Select the address reporter, its Cloudflare backend, and its service executable. |

## Consumers and verification

The agent service, sandbox Worker, and Cloudflare example select the Worker control plane.
The example separately selects native deployment support.
The linked Firecracker host selects the operator profile.
Deployment platform tests use the provider, command parser, and test helpers.

The Linux verification profiles include default, no defaults, standalone slave, operator with test helpers, and Firecracker alone.
WebAssembly checks cover the contract alone and the Cloudflare control plane.
The existing matrix keeps operating system checks and tests for unavailable runtime facilities.

## Native transport profiles

`native-lan` and `native-wireguard` add the native transport for the operator CLI.
The client helpers stay unused until an operator role compiles them.
Each helper, type, and constant is gated on `deploy-cloudflare-cli` or `installer-runtime`.
A standalone `native-lan` or `native-wireguard` library build compiles no role, so it omits the helpers and compiles without dead code (#1980).
The feature powerset checks both standalone profiles.
The `operator-cli` profile checks both features with the roles that read the helpers.
