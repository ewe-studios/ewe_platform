# Local macOS CI full run

Branch `fix/local-full-green`, from master `206d2b294`.
Host: macOS (aarch64), Docker 29.8.2 (OrbStack), central target `/Volumes/Outside/cargo-target`.

On macOS, `foundation-ci run` executes the test step for the standard packages.
The fmt, build, clippy and wasm steps belong to the Linux jobs. Three groups use
their own recipe on macOS: the `foundation_ai_agentrpc_dst` cargo-directory group
runs fmt, build, clippy and test; `wasm-tests` runs the wasm suite;
`manifest-contract` runs its Python checks.

Command for each entry:

```sh
foundation-ci run <package>
```

The sweep used the shell environment (`CARGO_TARGET_DIR=/Volumes/Outside/cargo-target`,
`CARGO_HOME=/Volumes/Outside/cargo-home`). The owner later asked to add
`CARGO_PROFILE_UAT_DEBUG=0` and `CARGO_INCREMENTAL=0`, as the GitHub jobs do.
Every later run sets both, to keep new artifacts small. The sweep did not
report `ENOSPC`.

## Result table

| Package | Steps that ran | Result |
|---|---|---|
| answerme-agent | test | pass (166s) |
| durable-conformance | other, test | pass (264s) |
| durable-valtron | test | pass (24s) |
| durable_core_no_valtron | test | pass (15s) |
| durable_transport_matrix | test | pass (17s) |
| ewe_platform | test | pass (302s) |
| ewe_platform_benches | test | pass (1s) |
| ewe_platform_tests | test | pass (46s) |
| ewe_ui | test | pass (219s) |
| examples | (none) | skipped: no macOS runs |
| foundation_ai_agentrpc | test | pass (776s) |
| foundation_ai_agentrpc_dst | fmt, build, clippy, test | pass (160s) |
| foundation_ai | (none) | skipped: no macOS runs |
| foundation_api_common | test | pass (68s) |
| foundation_arrow | test | pass (12s) |
| foundation_auth | test | pass (896s) |
| foundation_auth_ui | test | pass (39s) |
| foundation_boringtun | test | pass (26s) |
| foundation_browser | test | pass (47s) |
| foundation_buildtools | test | pass (6s) |
| foundation_cedar | test | pass (186s) |
| foundation_ci | test | pass (132s) |
| foundation_cloudflare_access | test | pass (158s) |
| foundation_cloudflare_accounts | test | pass (7s) |
| foundation_cloudflare_ai | test | pass (11s) |
| foundation_cloudflare_analytics | test | pass (3s) |
| foundation_cloudflare_apps | test | pass (3s) |
| foundation_cloudflare_billing | test | pass (4s) |
| foundation_cloudflare_cache | test | pass (3s) |
| foundation_cloudflare_certificates | test | pass (3s) |
| foundation_cloudflare_data | test | pass (5s) |
| foundation_cloudflare_devices | test | pass (8s) |
| foundation_cloudflare_dns | test | pass (4s) |
| foundation_cloudflare_domains | test | pass (5s) |
| foundation_cloudflare_email | test | pass (5s) |
| foundation_cloudflare_entitlements | test | pass (3s) |
| foundation_cloudflare_events | test | pass (4s) |
| foundation_cloudflare_ips | test | pass (3s) |
| foundation_cloudflare_load_balancers | test | pass (4s) |
| foundation_cloudflare_logs | test | pass (4s) |
| foundation_cloudflare_magic_wan | test | pass (7s) |
| foundation_cloudflare_media | test | pass (8s) |
| foundation_cloudflare_migration | test | pass (3s) |
| foundation_cloudflare_network | test | pass (8s) |
| foundation_cloudflare_profile | test | pass (3s) |
| foundation_cloudflare_queues | test | pass (4s) |
| foundation_cloudflare_radar | test | pass (9s) |
| foundation_cloudflare_reports | test | pass (3s) |
| foundation_cloudflare_resources | test | pass (2s) |
| foundation_cloudflare_routes | test | pass (2s) |
| foundation_cloudflare_rules | test | pass (5s) |
| foundation_cloudflare_secrets | test | pass (3s) |
| foundation_cloudflare_security | test | pass (12s) |
| foundation_cloudflare_security_center | test | pass (3s) |
| foundation_cloudflare_shares | test | pass (3s) |
| foundation_cloudflare_storage | test | pass (4s) |
| foundation_cloudflare_stream | test | pass (4s) |
| foundation_cloudflare_targets | test | pass (3s) |
| foundation_cloudflare_tasks | test | pass (3s) |
| foundation_cloudflare_tenants | test | pass (4s) |
| foundation_cloudflare_tokens | test | pass (3s) |
| foundation_cloudflare_tracer | test | pass (3s) |
| foundation_cloudflare_types | test | pass (19s) |
| foundation_cloudflare_waiting_rooms | test | pass (5s) |
| foundation_cloudflare_workers | test | pass (11s) |
| foundation_cloudflare_zones | test | pass (16s) |
| foundation_codegen | test | pass (72s) |
| foundation_codegentools | test | pass (40s) |
| foundation_compact | test | pass (20s) |
| foundation_conditional | test | pass (3s) |
| foundation_config | test | pass (8s) |
| foundation_connectrpc | (none) | skipped: no macOS runs |
| foundation_connectrpc_auth | test | pass (50s) |
| foundation_connectrpc_codegen | test | pass (24s) |
| foundation_context | test | pass (12s) |
| foundation_core | (none) | skipped: no macOS runs |
| foundation_cronjobs | test | pass (72s) |
| foundation_db | test | pass (804s) |
| foundation_deployment | test | pass (56s) |
| foundation_deployment_cloudflare | test | pass (401s) |
| foundation_deployment_digitalocean | test | pass (422s) |
| foundation_deployment_docker | test | pass (1027s) |
| foundation_deployment_hetzner | test | pass (55s) |
| foundation_deployment_huggingface | test | pass (165s) |
| foundation_deployment_platform | test | pass (289s) |
| foundation_errstacks | test | pass (7s) |
| foundation_event_stream | test | pass (101s) |
| foundation_gcp_kms | test | pass (94s) |
| foundation_html | test | pass (80s) |
| foundation_http | test | pass (363s) |
| foundation_installer | test | pass (306s) |
| foundation_iogate | test | pass (15s) |
| foundation_jsonschema | test | pass (61s) |
| foundation_keychain | test | pass (634s) |
| foundation_logging | test | pass (7s) |
| foundation_macros | test | pass (405s) |
| foundation_nativeapis | test | pass (246s) |
| foundation_netio | (none) | skipped: no macOS runs |
| foundation_nostd | test | pass (61s) |
| foundation_openapi | test | pass (62s) |
| foundation_packager | test | pass (89s) |
| foundation_platform | test | pass (420s) |
| foundation_proxy | (none) | skipped: no macOS runs |
| foundation_reactor | test | pass (42s) |
| foundation_registrar | (none) | skipped: no macOS runs |
| foundation_repl | test | pass (33s) |
| foundation_resources | test | pass (111s) |
| foundation_runtimes | test | pass (22s) |
| foundation_sandbox | test | pass (533s) |
| foundation_shell | test | pass (52s) |
| foundation_signals | test | pass (43s) |
| foundation_sshkit | test | pass (37s) |
| foundation_tasks | test | pass (99s) |
| foundation_testbed | test | pass (97s) |
| foundation_testing | test | pass (33s) |
| foundation_theme | test | pass (10s) |
| foundation_toolings | test | pass (51s) |
| foundation_ui_components | test | pass (23s) |
| foundation_ui_connectrpc | test | pass (37s) |
| foundation_ui_gpu | test | pass (38s) |
| foundation_ui_http | test | pass (26s) |
| foundation_ui_native | test | pass (197s) |
| foundation_ui_project | test | pass (22s) |
| foundation_ui_runtime | test | pass (91s) |
| foundation_ui_traits | test | pass (8s) |
| foundation_ui_wire | test | pass (20s) |
| foundation_vectors | test | pass (377s) |
| foundation_vfs | test | pass (15s) |
| foundation_wasm | test | pass (34s) |
| foundation_wasm_ui | test | pass (116s) |
| foundation_wasmtime | test | pass (70s) |
| foundation_wireguard | test | pass (55s) |
| infrastructure_llama_bindings | test | pass (160s) |
| infrastructure_llama_cpp | test | pass (82s) |
| manifest-contract | manifest-contract | pass (3s) |
| platform_demo | test | pass (192s) |
| sandbox_worker | (none) | skipped: no macOS runs |
| tests_js_invoke_function_and_return_dom | test | pass (4s) |
| ui_todo | other, test | pass (841s) |
| ui_todo_tasks | test | pass (149s) |
| wasm-tests | wasm-test | pass (331s) |

The five transient doctest failures (`foundation_auth`,
`foundation_deployment_cloudflare`, `foundation_reactor`, `foundation_repl`,
`foundation_resources`) failed only in the `Doc-tests` step with `E0463`.
Each passed a rerun with the shared target free (issue #1452). The durations
above are from those reruns.

## Packages with no macOS runs

| Package | Reason |
|---|---|
| examples | The wasm32 example workspaces need the wasm32-unknown-unknown target and wrangler. Only the Linux CI image has them. |
| foundation_ai | The Apple vendor code is the Candle Metal and llama.cpp Metal backends. They need an Apple GPU and model downloads. |
| foundation_connectrpc | #466: the blackhole dial test needs a full listen backlog to hang a connect, and macOS accepts it. |
| foundation_core | #522: timing tests fail on the slower runner; waits return early or late. |
| foundation_netio | #485: the blackhole connect test needs a full listen backlog, and macOS accepts it. #530: a quic poll parks after reading datagrams. |
| foundation_proxy | #523: the h3 CPU test reads /proc/self/task, which macOS does not have. |
| foundation_registrar | Docker discovery, systemd discovery and cgroup metrics need Linux tools: /var/run/docker.sock, systemctl and /sys/fs/cgroup. |
| sandbox_worker | The sandbox Worker is a wasm32-only workspace. Its checks run on the Linux Cloudflare job. |

## Findings from this run

- #1451 (`severity: high`, fixed): `foundation_deployment_platform`
  `docker_macro_tests` connected before the Docker-published port was ready.
  The declarations now wait for the port. The package passes on rerun (289 s).
- #1452 (`severity: medium`, fixed): transient doctest `E0463` in the shared
  target. The runner now starts rustdoc through a wrapper that holds the Cargo
  build-directory and build-unit locks, so a concurrent build waits.
- #1454 (`severity: low`, fixed): the Docker provider test ran only when
  ignored. It now runs with Docker and prints a skip when Docker is absent.
