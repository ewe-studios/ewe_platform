# Ewe Platform

When I started Ewe Platform, I wanted a framework that reflected how I like to build applications. I tried to keep my own way of putting an application together separate from the pieces someone else could reuse. I had no plans to build an event execution engine from scratch or an artificial intelligence (AI) framework.

[Valtron](backends/foundation_core/README.md) and my [AI framework](backends/foundation_ai/README.md) grew out of what I learned while building the platform. My approach to asynchronous work spread into the standalone crates as I reused them. I want those crates to work with async Rust and with ordinary synchronous code where each fits.

I worked through many of the original designs by hand. Later, AI helped me revisit those designs, find bugs in them, and work through changes. I still make the design decisions and take responsibility for what ships.

One alpha label for the whole platform feels wrong to me. Many crates are stable and useful on their own. Other parts are still changing. Check the crate you plan to use for its current interface and supported targets.

## Native mobile libraries

Applications use the [Swift package](mobile/ios/README.md) or [Kotlin library](mobile/android/README.md) to render controls and deliver events to Rust.
Each platform has a [Todo Server and Todo On Device example](examples/ui_todo/README.md#native-screens).
Todo On Device runs its first render and every action inside the app process.

## Cargo packages

This directory covers the Cargo packages under `backends/` and `infrastructure/`. Each link opens the package manifest. Open the parent directory for its readme when one is available. The generated clients and verification fixtures have separate lists below.

For an application, start with the [Ewe UI command guide](bin/ewe_ui/README.md) and its [build](bin/ewe_ui/docs/operations/building.md) and [run](bin/ewe_ui/docs/operations/running.md) instructions.
For the shared rendering stack, start with the [browser runtime readme](backends/foundation_wasm_ui/README.md) or the [native runtime readme](backends/foundation_ui_native/README.md).

### Runtime and Rust foundations

- [`foundation_core`](backends/foundation_core/Cargo.toml) — Valtron executor, task and stream primitives, and shared runtime utilities.
- [`foundation_compact`](backends/foundation_compact/Cargo.toml) — Cross-platform clocks, entropy, random values, and identifiers.
- [`foundation_conditional`](backends/foundation_conditional/Cargo.toml) — Macros that select blocks of Rust code by feature.
- [`foundation_config`](backends/foundation_config/Cargo.toml) — Load typed configuration from TOML files.
- [`foundation_context`](backends/foundation_context/Cargo.toml) — Typed context for application services such as clocks and randomness.
- [`foundation_errstacks`](backends/foundation_errstacks/Cargo.toml) — Error traces that carry context and work without the standard library.
- [`foundation_logging`](backends/foundation_logging/Cargo.toml) — Structured tracing with configurable filters and output formats.
- [`foundation_macros`](backends/foundation_macros/Cargo.toml) — Procedural macros for runtime, schema, test, and user interface code.
- [`foundation_nostd`](backends/foundation_nostd/Cargo.toml) — Shared primitives for Rust code with or without the standard library.
- [`foundation_signals`](backends/foundation_signals/Cargo.toml) — Reactive signals and computed values without a renderer dependency.

### Networking and services

- [`foundation_boringtun`](backends/foundation_boringtun/Cargo.toml) — Userspace WireGuard implementation with a WebAssembly clock backend.
- [`foundation_connectrpc`](backends/foundation_connectrpc/Cargo.toml) — Connect, gRPC, and gRPC-Web clients and services.
- [`foundation_connectrpc_auth`](backends/foundation_connectrpc_auth/Cargo.toml) — Authentication interceptors and client credentials for ConnectRPC.
- [`foundation_connectrpc_codegen`](backends/foundation_connectrpc_codegen/Cargo.toml) — Protocol Buffers compiler plugin and build helpers for ConnectRPC.
- [`foundation_event_stream`](backends/foundation_event_stream/Cargo.toml) — Durable Streams subscriptions, webhook delivery, and pull-based wakeups.
- [`foundation_http`](backends/foundation_http/Cargo.toml) — Hypertext Transfer Protocol (HTTP) server and route framework.
- [`foundation_iogate`](backends/foundation_iogate/Cargo.toml) — Connects network transports to native input and output facilities.
- [`foundation_nativeapis`](backends/foundation_nativeapis/Cargo.toml) — Native readiness polling, file watching, and interprocess messaging.
- [`foundation_netio`](backends/foundation_netio/Cargo.toml) — Network clients, encrypted transport, compression, and host adapters.
- [`foundation_proxy`](backends/foundation_proxy/Cargo.toml) — Reverse proxy with encrypted transport termination and health-based routing.
- [`foundation_reactor`](backends/foundation_reactor/Cargo.toml) — Common readiness layer for native event notification systems.
- [`foundation_registrar`](backends/foundation_registrar/Cargo.toml) — Discovers applications and reports their health and metrics to the proxy registrar.
- [`foundation_sshkit`](backends/foundation_sshkit/Cargo.toml) — Secure Shell (SSH) connections, remote commands, and runner orchestration.
- [`foundation_wireguard`](backends/foundation_wireguard/Cargo.toml) — Userspace WireGuard mesh with peer discovery and tunnel routing.

### Data, authentication, and policy

- [`foundation_arrow`](backends/foundation_arrow/Cargo.toml) — Serialize Rust data with Apache Arrow on native and WebAssembly targets.
- [`foundation_auth`](backends/foundation_auth/Cargo.toml) — Authentication flows, token validation, password hashing, and sessions.
- [`foundation_cedar`](backends/foundation_cedar/Cargo.toml) — Cedar policy evaluation and optional stored policies.
- [`foundation_cronjobs`](backends/foundation_cronjobs/Cargo.toml) — Schedule jobs with Valtron and persist their state.
- [`foundation_db`](backends/foundation_db/Cargo.toml) — Storage adapters for Turso, SQLite, Cloudflare D1 and R2, and memory.
- [`foundation_gcp_kms`](backends/foundation_gcp_kms/Cargo.toml) — Google Cloud key management client and envelope encryption backend.
- [`foundation_jsonschema`](backends/foundation_jsonschema/Cargo.toml) — Validate data against JSON Schema.
- [`foundation_keychain`](backends/foundation_keychain/Cargo.toml) — Bitwarden-compatible vault and SSH key provisioning.
- [`foundation_vectors`](backends/foundation_vectors/Cargo.toml) — Vector distances, nearest-match search, and a vector store interface.
- [`foundation_vfs`](backends/foundation_vfs/Cargo.toml) — Shared virtual file system (VFS) types and access traits.

### User interfaces and application hosts

- [`foundation_auth_ui`](backends/foundation_auth_ui/Cargo.toml) — User interface components for sign-in, registration, and account management.
- [`foundation_browser`](backends/foundation_browser/Cargo.toml) — Rust browser test driver for the Chrome DevTools Protocol.
- [`foundation_html`](backends/foundation_html/Cargo.toml) — Generate markup for web and other consumers.
- [`foundation_platform`](backends/foundation_platform/Cargo.toml) — Application hosts with sessions, route policy, and WebView integration.
- [`foundation_resources`](backends/foundation_resources/Cargo.toml) — Stage application assets and read them through the host context.
- [`foundation_runtimes`](backends/foundation_runtimes/Cargo.toml) — Embed runtime assets for use by other packages.
- [`foundation_theme`](backends/foundation_theme/Cargo.toml) — Generate browser styles and native theme data from design tokens.
- [`foundation_ui_components`](backends/foundation_ui_components/Cargo.toml) — Composable controls with behavior and accessibility metadata.
- [`foundation_ui_connectrpc`](backends/foundation_ui_connectrpc/Cargo.toml) — Transport user interface frames through a generated Connect service.
- [`foundation_ui_gpu`](backends/foundation_ui_gpu/Cargo.toml) — Run local graphics work on a host-owned execution queue.
- [`foundation_ui_http`](backends/foundation_ui_http/Cargo.toml) — Serve views, actions, and updates over HTTP.
- [`foundation_ui_native`](backends/foundation_ui_native/Cargo.toml) — Native user interface core for actions, frames, and mobile commands.
- [`foundation_ui_project`](backends/foundation_ui_project/Cargo.toml) — Generate applications from embedded starter templates.
- [`foundation_ui_runtime`](backends/foundation_ui_runtime/Cargo.toml) — Register actions, verify state, and compile view updates.
- [`foundation_ui_traits`](backends/foundation_ui_traits/Cargo.toml) — Shared types and conversions for markup trees and reactive parts.
- [`foundation_ui_wire`](backends/foundation_ui_wire/Cargo.toml) — Verify and write FlatBuffers user interface messages.
- [`foundation_wasm`](backends/foundation_wasm/Cargo.toml) — Connect WebAssembly guests to native or JavaScript host interfaces.
- [`foundation_wasm_ui`](backends/foundation_wasm_ui/Cargo.toml) — Mount reactive Rust views and apply their updates in a browser.
- [`foundation_wasmtime`](backends/foundation_wasmtime/Cargo.toml) — Run WebAssembly modules in process with Wasmtime.

### Inference and agents

- [`foundation_ai`](backends/foundation_ai/Cargo.toml) — Shared model interface for remote and local inference, with agent sessions.
- [`foundation_agent_rpc`](backends/foundation_agent_rpc/Cargo.toml) — Serve named agent instances and shared models over remote procedure calls (RPCs).
- [`infrastructure_llama_bindings`](infrastructure/llama-bindings/Cargo.toml) — Low-level Rust bindings for llama.cpp.
- [`infrastructure_llama_cpp`](infrastructure/llama-cpp/Cargo.toml) — Rust interfaces for running models through llama.cpp.

### Cloud providers, deployment, and sandboxing

- [`foundation_api_common`](backends/foundation_api_common/Cargo.toml) — Request, error, and streamed body types for generated clients.
- [`foundation_cloudflare_types`](backends/foundation_cloudflare_types/Cargo.toml) — Shared Cloudflare D1 and R2 data types.
- [`foundation_deployment`](backends/foundation_deployment/Cargo.toml) — Common provider interfaces for deployments in multiple clouds.
- [`foundation_deployment_cloudflare`](backends/foundation_deployment_cloudflare/Cargo.toml) — Cloudflare client for Domain Name System (DNS) records, zones, and certificates.
- [`foundation_deployment_digitalocean`](backends/foundation_deployment_digitalocean/Cargo.toml) — DigitalOcean client for droplets and SSH keys.
- [`foundation_deployment_docker`](backends/foundation_deployment_docker/Cargo.toml) — Docker Engine client built on the Foundation network stack.
- [`foundation_deployment_hetzner`](backends/foundation_deployment_hetzner/Cargo.toml) — Hetzner Cloud client for server provisioning and SSH keys.
- [`foundation_deployment_huggingface`](backends/foundation_deployment_huggingface/Cargo.toml) — Hugging Face Hub client for repositories, models, datasets, and files.
- [`foundation_deployment_platform`](backends/foundation_deployment_platform/Cargo.toml) — Orchestrate virtual machines, containers, and guest infrastructure.
- [`foundation_installer`](backends/foundation_installer/Cargo.toml) — Install manifest entries through source and deployment adapters.
- [`foundation_sandbox`](backends/foundation_sandbox/Cargo.toml) — Start isolated environments and execute commands through a common service contract.
- [`infrastructure_docker`](infrastructure/docker/Cargo.toml) — Docker images and configuration for the workspace.
- [`sandbox_worker`](infrastructure/sandbox_worker/Cargo.toml) — Cloudflare Worker host for Foundation sandbox services.

### Development and verification tools

- [`foundation_buildtools`](backends/foundation_buildtools/Cargo.toml) — Detect targets and configure cross-platform Rust builds.
- [`foundation_ci`](backends/foundation_ci/Cargo.toml) — Plan and run workspace continuous integration checks.
- [`foundation_codegen`](backends/foundation_codegen/Cargo.toml) — Discover annotated Rust items for build-time code generation.
- [`foundation_codegentools`](backends/foundation_codegentools/Cargo.toml) — Generate WebAssembly entries, schemas, and build outputs.
- [`foundation_openapi`](backends/foundation_openapi/Cargo.toml) — Read and normalize OpenAPI descriptions for code generation.
- [`foundation_packager`](backends/foundation_packager/Cargo.toml) — Generate project files from embedded templates.
- [`foundation_repl`](backends/foundation_repl/Cargo.toml) — Build interactive terminal sessions.
- [`foundation_shell`](backends/foundation_shell/Cargo.toml) — Embed Nushell in another Rust application.
- [`foundation_tasks`](backends/foundation_tasks/Cargo.toml) — Register and run application or repository tasks.
- [`foundation_testbed`](backends/foundation_testbed/Cargo.toml) — Run virtual machine and WebAssembly test environments.
- [`foundation_testing`](backends/foundation_testing/Cargo.toml) — Stress-test Foundation synchronization primitives.
- [`foundation_toolings`](backends/foundation_toolings/Cargo.toml) — Run development tooling with hot reload, file watching, and a reverse proxy.

<details>
<summary>Generated Cloudflare clients</summary>

Each package contains generated client code for one group of Cloudflare application programming interface (API) endpoints.

- [`foundation_cloudflare_access`](backends/foundation_cloudflare_access/Cargo.toml) — Access endpoints.
- [`foundation_cloudflare_accounts`](backends/foundation_cloudflare_accounts/Cargo.toml) — Accounts endpoints.
- [`foundation_cloudflare_ai`](backends/foundation_cloudflare_ai/Cargo.toml) — AI endpoints.
- [`foundation_cloudflare_analytics`](backends/foundation_cloudflare_analytics/Cargo.toml) — Analytics endpoints.
- [`foundation_cloudflare_apps`](backends/foundation_cloudflare_apps/Cargo.toml) — Apps endpoints.
- [`foundation_cloudflare_billing`](backends/foundation_cloudflare_billing/Cargo.toml) — Billing endpoints.
- [`foundation_cloudflare_cache`](backends/foundation_cloudflare_cache/Cargo.toml) — Cache endpoints.
- [`foundation_cloudflare_certificates`](backends/foundation_cloudflare_certificates/Cargo.toml) — Certificates endpoints.
- [`foundation_cloudflare_data`](backends/foundation_cloudflare_data/Cargo.toml) — Data endpoints.
- [`foundation_cloudflare_devices`](backends/foundation_cloudflare_devices/Cargo.toml) — Devices endpoints.
- [`foundation_cloudflare_dns`](backends/foundation_cloudflare_dns/Cargo.toml) — DNS endpoints.
- [`foundation_cloudflare_domains`](backends/foundation_cloudflare_domains/Cargo.toml) — Domains endpoints.
- [`foundation_cloudflare_email`](backends/foundation_cloudflare_email/Cargo.toml) — Email endpoints.
- [`foundation_cloudflare_entitlements`](backends/foundation_cloudflare_entitlements/Cargo.toml) — Entitlements endpoints.
- [`foundation_cloudflare_events`](backends/foundation_cloudflare_events/Cargo.toml) — Events endpoints.
- [`foundation_cloudflare_ips`](backends/foundation_cloudflare_ips/Cargo.toml) — IP addresses endpoints.
- [`foundation_cloudflare_load_balancers`](backends/foundation_cloudflare_load_balancers/Cargo.toml) — Load balancers endpoints.
- [`foundation_cloudflare_logs`](backends/foundation_cloudflare_logs/Cargo.toml) — Logs endpoints.
- [`foundation_cloudflare_magic_wan`](backends/foundation_cloudflare_magic_wan/Cargo.toml) — Magic WAN endpoints.
- [`foundation_cloudflare_media`](backends/foundation_cloudflare_media/Cargo.toml) — Media endpoints.
- [`foundation_cloudflare_migration`](backends/foundation_cloudflare_migration/Cargo.toml) — Migration endpoints.
- [`foundation_cloudflare_network`](backends/foundation_cloudflare_network/Cargo.toml) — Network endpoints.
- [`foundation_cloudflare_profile`](backends/foundation_cloudflare_profile/Cargo.toml) — Profile endpoints.
- [`foundation_cloudflare_queues`](backends/foundation_cloudflare_queues/Cargo.toml) — Queues endpoints.
- [`foundation_cloudflare_radar`](backends/foundation_cloudflare_radar/Cargo.toml) — Radar endpoints.
- [`foundation_cloudflare_reports`](backends/foundation_cloudflare_reports/Cargo.toml) — Reports endpoints.
- [`foundation_cloudflare_resources`](backends/foundation_cloudflare_resources/Cargo.toml) — Resources endpoints.
- [`foundation_cloudflare_routes`](backends/foundation_cloudflare_routes/Cargo.toml) — Routes endpoints.
- [`foundation_cloudflare_rules`](backends/foundation_cloudflare_rules/Cargo.toml) — Rules endpoints.
- [`foundation_cloudflare_secrets`](backends/foundation_cloudflare_secrets/Cargo.toml) — Secrets endpoints.
- [`foundation_cloudflare_security`](backends/foundation_cloudflare_security/Cargo.toml) — Security endpoints.
- [`foundation_cloudflare_security_center`](backends/foundation_cloudflare_security_center/Cargo.toml) — Security center endpoints.
- [`foundation_cloudflare_shares`](backends/foundation_cloudflare_shares/Cargo.toml) — Shares endpoints.
- [`foundation_cloudflare_storage`](backends/foundation_cloudflare_storage/Cargo.toml) — Storage endpoints.
- [`foundation_cloudflare_stream`](backends/foundation_cloudflare_stream/Cargo.toml) — Stream endpoints.
- [`foundation_cloudflare_targets`](backends/foundation_cloudflare_targets/Cargo.toml) — Targets endpoints.
- [`foundation_cloudflare_tasks`](backends/foundation_cloudflare_tasks/Cargo.toml) — Tasks endpoints.
- [`foundation_cloudflare_tenants`](backends/foundation_cloudflare_tenants/Cargo.toml) — Tenants endpoints.
- [`foundation_cloudflare_tokens`](backends/foundation_cloudflare_tokens/Cargo.toml) — Tokens endpoints.
- [`foundation_cloudflare_tracer`](backends/foundation_cloudflare_tracer/Cargo.toml) — Tracer endpoints.
- [`foundation_cloudflare_waiting_rooms`](backends/foundation_cloudflare_waiting_rooms/Cargo.toml) — Waiting rooms endpoints.
- [`foundation_cloudflare_workers`](backends/foundation_cloudflare_workers/Cargo.toml) — Workers endpoints.
- [`foundation_cloudflare_zones`](backends/foundation_cloudflare_zones/Cargo.toml) — Zones endpoints.

</details>

<details>
<summary>Integration, simulation, and fuzz fixtures</summary>

These packages support the repository's tests and examples.

- [`foundation_agent_rpc_dst`](backends/foundation_agent_rpc_dst/Cargo.toml) — Deterministic simulation tests for the agent server.
- [`foundation_agent_rpc_wasm_tests`](backends/foundation_agent_rpc/integration/wasm/Cargo.toml) — WebAssembly checks for the agent service.
- [`test_schema_crate`](backends/foundation_codegentools/tests/fixtures/schema_crate/Cargo.toml) — Sample schemas for the code generation tests.
- [`foundation_connectrpc_wasm_tests`](backends/foundation_connectrpc/integration/wasm/Cargo.toml) — WebAssembly tests for the ConnectRPC client and transport.
- [`foundation_connectrpc_wasm_owned_tests`](backends/foundation_connectrpc/integration/wasm_owned/Cargo.toml) — ConnectRPC tests on the Foundation WebAssembly runner.
- [`foundation_core_wasm_tests`](backends/foundation_core/integration/wasm_tests/Cargo.toml) — WebAssembly tests for core runtime primitives.
- [`foundation_db_browser_tests`](backends/foundation_db/integration/browser/Cargo.toml) — Browser storage tests for the database adapters.
- [`foundation_do_sql_worker`](backends/foundation_db/integration/do_sql/Cargo.toml) — Cloudflare Durable Object fixture for database tests.
- [`foundation_db_wasm_cf_tests`](backends/foundation_db/integration/wasm_cf/Cargo.toml) — Database adapter tests for the Cloudflare WebAssembly host.
- [`foundation_http_wasm_tests`](backends/foundation_http/integration/wasm/Cargo.toml) — WebAssembly tests for the HTTP package.
- [`foundation_http_wasm_owned_tests`](backends/foundation_http/integration/wasm_owned/Cargo.toml) — HTTP tests on the Foundation WebAssembly runner.
- [`foundation_jsonschema-fuzz`](backends/foundation_jsonschema/fuzz/Cargo.toml) — Fuzz targets for the JSON Schema validator.
- [`foundation_nativeapis_r2_blocks_worker`](backends/foundation_nativeapis/integration/r2_blocks/Cargo.toml) — Cloudflare Worker fixture for R2 block storage.
- [`foundation_netio_wasm_cf_tests`](backends/foundation_netio/integration/wasm_cf/Cargo.toml) — Network client tests for the Cloudflare WebAssembly host.
- [`foundation_testbed_bindgen_failing_case`](backends/foundation_testbed/integration/bindgen_failing_case/Cargo.toml) — WebAssembly test runner fixture with a deliberate failure.
- [`fwt_sample`](backends/foundation_testbed/integration/module/Cargo.toml) — Sample WebAssembly module for the testbed.
- [`renamed_action_consumer`](backends/foundation_ui_runtime/tests/fixtures/renamed_action/Cargo.toml) — Consumer fixture for renamed action declarations.
- [`browser_probe`](backends/foundation_ui_runtime/tests/fixtures/renamed_action/browser_probe/Cargo.toml) — Browser action feature probe for the renamed action fixture.
- [`mobile_probe`](backends/foundation_ui_runtime/tests/fixtures/renamed_action/mobile_probe/Cargo.toml) — Mobile action feature probe for the renamed action fixture.
- [`server_probe`](backends/foundation_ui_runtime/tests/fixtures/renamed_action/server_probe/Cargo.toml) — Server action feature probe for the renamed action fixture.
- [`foundation_wasm_e2e`](backends/foundation_wasm/integration/module/Cargo.toml) — WebAssembly guest fixture for JavaScript host interoperability.
- [`test_rlib_crate`](backends/foundation_wasm/tests/fixtures/rlib_crate/Cargo.toml) — Rust library fixture for binary entry generation.
- [`test_wasm_crate`](backends/foundation_wasm/tests/fixtures/wasm_crate/Cargo.toml) — WebAssembly crate fixture for binary entry generation.
- [`foundation_wasm_ui_e2e`](backends/foundation_wasm_ui/integration/module/Cargo.toml) — Compiled browser counter and frame delivery fixture.
- [`renamed_reactive_consumer`](backends/foundation_wasm_ui/tests/fixtures/renamed_reactive/Cargo.toml) — Consumer fixture for a renamed reactive template dependency.

</details>

## Contributions

For now, I take contributions through [GitHub issues](https://github.com/ewe-studios/ewe_platform/issues). I welcome bug reports and ideas, and I handle the implementation with AI assistance. The [contribution guide](CONTRIBUTION.md) explains what to include.

## Thanks

Thanks to [Tokio](https://tokio.rs/), [smol](https://github.com/smol-rs/smol), [Tauri](https://tauri.app/), and [Turso](https://turso.tech/). I appreciate the work behind these projects and what I have learned from them.

## License

Licensed under either of

- [Apache License, Version 2.0](LICENSE_APACHE) ([license text](https://www.apache.org/licenses/LICENSE-2.0))
- [MIT license](LICENSE_MIT) ([license text](https://opensource.org/licenses/MIT))
