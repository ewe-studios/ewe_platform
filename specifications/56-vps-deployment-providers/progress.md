# Progress — Spec 56: VPS Deployment Providers

**Last updated:** 2026-07-17
**Status:** Draft — **all decisions resolved**, no implementation started

## Where this came from

Spec-53 is **done**: its scope (Docker runtime, platform consolidation, proxy
capabilities) is implemented and verified end-to-end against real daemons. Its
final completeness review (2026-07-17) left four things pending that were never in
its feature set. They move here rather than hold that spec open:

| Pending item | Landed as |
|---|---|
| Cloud deployment — spec-53 decision 06, "Resolved" 2026-07-10, never built | [feature 04](features/04-cloud-init-and-ssh-bootstrap/feature.md) + the three provider crates |
| TLS termination wired but never exercised (no test makes a TLS connection through the proxy) | [feature 07](features/07-tls-termination-and-cloudflare/feature.md) |
| `SslProvider::Cloudflare` not implemented (errors out; decision 18 wants ACME DNS-01 via the Cloudflare API) | [feature 07](features/07-tls-termination-and-cloudflare/feature.md) |
| Cloudflare DNS ops untested; `find_zone` ignores its `domain` argument | [feature 07](features/07-tls-termination-and-cloudflare/feature.md) |

Plus the owner's new requirement (2026-07-17): **three VPS provider crates** —
DigitalOcean, Hetzner, Linode — with credentials from the environment and
`Deployable`s that deploy, set up and harden the instances.

## Where it stands (2026-07-17)

**Feature 00 delivered its promise, measured on a real provider:** Hetzner's crate
generates **6 endpoints out of 151 paths**, every response a named type, in 1636
lines. Feature 01 is code-complete and mock-verified.

### The one thing the owner needs to decide

**Feature 00 §8 — regenerating the existing providers.** Routing `genapi` through
`Pipeline` means every provider now gets canonicalised, which the old path never
did. For Cloudflare that is a real trade: the generated code gets **better and
still compiles** (6214 → 9945 structs, **1349 → 2241 typed responses**), but it
breaks **9 hand-written call sites** in `dns_ops.rs`/`provider_client.rs` that were
built against the untyped API. Recommendation: take it — the typed-response gain
is exactly what feature 00 was written for, and the 9 sites are a morning's work.
It just should not ride along inside a commit about selection.

Until then, `genapi generate cloudflare --check` reports the drift, which is how
anyone finds out.

### Five bugs found, all by running against something real

None of these was caught by a fixture; every one was found by pointing the code at
a real vendor spec or a real socket. It is the same lesson spec-53's audit taught
("code present with no consumer = it doesn't work"), one level down.

| Where | Bug |
|---|---|
| `foundation_openapi` | hoisted names could contain `/` — a component name is a **JSON-pointer segment**, so 61 `$ref`s became unresolvable |
| `foundation_openapi` | `sanitize_identifier` was a **blocklist** of 14 punctuation marks; vendors use `*`, `$metadata`, `+gt`, `1.1.1.1`, `pg_partman_bgw.interval` |
| `foundation_openapi` | hoisting could take a name the **vendor already owns** — presents as `error[E0072] recursive type has infinite size`, is really two schemas fighting over one name |
| `foundation_openapi` | `resolve_schema_key` guessed at the inverse of pascal-casing (not invertible) — **52 of Hetzner's 100 types silently became untyped blobs**, including the one holding the IP |
| `foundation_openapi` | generated clients emitted `ApiError::HttpStatus { body: None }` **unconditionally** — every vendor's error detail discarded on every endpoint (Cloudflare: 2442) |
| `foundation_testing` | `TestHttpServer::with_response` never answered `Expect: 100-continue`, which our own client sends by default — **every request body arrived empty, silently** |

The last two are the ones to remember: both **lost data without erroring**, so
every test that asserted on a response passed anyway.

## Features

| # | Feature | Phase | Status |
|---|---------|-------|--------|
| 00 | [Selective codegen](features/00-selective-codegen/feature.md) | 0 | **done** (2026-07-17) — except §8, which needs the owner |
| 01 | [`foundation_deployment_hetzner`](features/01-hetzner/feature.md) | 1 | **code-complete, mock-verified** (2026-07-17) — live path unrun |
| 02 | [`foundation_deployment_digitalocean`](features/02-digitalocean/feature.md) | 1 | not started |
| 03 | [`foundation_deployment_linode`](features/03-linode/feature.md) | 1 | not started — spec found (owner-supplied, validated) |
| 04 | [Cloud-init + SSH bootstrap](features/04-cloud-init-and-ssh-bootstrap/feature.md) | 2 | not started |
| 05 | [VPS hardening](features/05-vps-hardening/feature.md) | 2 | not started |
| 06 | [Composed deployables (VPS + hardening + bootstrap)](features/06-composed-deployables/feature.md) | 2 | not started |
| 07 | [TLS termination proof + Cloudflare provider](features/07-tls-termination-and-cloudflare/feature.md) | 4 | not started |
| 08 | [`ContainerConfig` restart policy](features/08-container-restart-policy/feature.md) | 2 | not started — **blocks 05** (decision 04 auto-reboot needs it) |

## Decisions

**All five are resolved** (2026-07-17). Implementation has started on feature 00:
selection and the transform move + validation are done.

Decision 04's auto-reboot surfaced one prerequisite, now
**[feature 08](features/08-container-restart-policy/feature.md)**: container
restart policies. Spec-53's `ContainerConfig` has none (the Docker client's
`HostConfig.RestartPolicy` exists; nothing wires it), so a 03:00 security reboot
would bring the box back with every service down. It is spec-53 code, owned here
because a spec-56 decision requires it — spec-53 is closed and verified.

| # | Decision | The question |
|---|---|---|
| 01 | [Provider clients](decisions/01-provider-clients.md) | ✅ **Resolved** — codegen for all three via selective generation ([feature 00](features/00-selective-codegen/feature.md)); output stays a checked-in `src/generated/` per crate with hand-written code outside it; API version pinned + spec revision validated; RPC (if ever needed) goes through `foundation_connectrpc`. |
| 02 | [Credentials from the environment](decisions/02-credentials-from-environment.md) | ✅ **Resolved** — a provider declares its vendor spelling(s); the override is `EWE_` + that name (derived, not invented), all `EWE_*` before all vendor-native; `from_env()` errors naming every name tried; 401 gets its own variant; token never in `Debug`/logs/errors; `new(token)`/`with_client` stay. |
| 03 | [The Deployable model](decisions/03-deployable-vps-model.md) | ✅ **Resolved** — separate Deployables composed with plain Rust (fields carry inputs); per-vendor server + provider-agnostic `SshHardening`/`DockerBootstrap`; create-or-find (recreate + log if gone); destroy-by-default on partial failure (`keep_on_failure` to opt out); vendor SSH keys removed only if we uploaded them (per-deployment key). |
| 05 | [Spec normalization pipeline](decisions/05-spec-normalization-pipeline.md) | ✅ **Resolved** — `genapi normalize <provider>` is file→file over a committed `artefacts/cloud_providers/raw/<provider>.json`; registry maps provider → normalizer → raw; transforms moved to `foundation_openapi::transform` (**done**); `validate_canonical` fails loudly on non-canonical output (**done**). |
| 04 | [Hardening policy](decisions/04-hardening-policy.md) | ✅ **Resolved** — root hardens then a docker-group user (passwordless sudo; root pathway still offered); cloud-init applies best-effort **and** SSH re-applies + verifies (one `HardeningPolicy` renders both); provider **and** host firewall + `DOCKER-USER`; sshd on 2222; unattended upgrades **with** auto-reboot; fail2ban. |

## What already exists (verified, spec-53's review)

The expensive half is done — this spec is the missing link, not a rebuild:

| Piece | Evidence |
|---|---|
| Bootstrap over SSH (execute/upload/download/auth) | `foundation_sshkit` — `ssh_backend_tests`, 5 e2e vs a real container |
| Drive Docker on a remote box | `DockerClient::connect_ssh` + `docker system dial-stdio` — `ssh_transport_tests` (info + container round-trip) vs docker-in-docker + sshd |
| Front services + terminate TLS + ACME | `foundation_proxy` — 9/9 reverse-proxy e2e, ACME vs a mock CA (with feature 07's caveats) |
| Build images on the remote daemon | `DockerFileConfig` + `BuildBackend::Classic` (spec-53 F04) |
| Provider/`Deployable` model + split-out provider crates | spec-11; `foundation_deployment_cloudflare` is the crate-shape model, `ContainerDeployment` the `Deployable` model |

## Verification stance

**No cloud accounts here.** Spec-53's audit found F02/F03/F04 all marked "code
present" with no consumer and no test — none of them worked. The lesson is
recorded in this spec's rule:

- everything except the vendor call is verified **locally** — cloud-init emission
  is a string; hardening and bootstrap run against the docker-in-docker + sshd
  fixture;
- the vendor call is verified against a **mock HTTP server** for shape;
- **no provider is marked complete for the live path** until someone has run it
  with real credentials. Mock-verified means mock-verified.

## Probes (2026-07-17)

| Spec source | Result |
|---|---|
| `https://docs.hetzner.cloud/cloud.spec.json` | **HTTP 200** |
| `https://api-engineering.nyc3.digitaloceanspaces.com/spec-ci/DigitalOcean-public.v2.yaml` | **HTTP 200**, ~3 MB |
| Linode — 4 public candidate URLs | all **404** (docs moved to Akamai TechDocs) |
| Linode — `linode/linode-api-openapi`, owner-supplied local clone | **validated**: OpenAPI 3.0.1, "Akamai: Linode API" v4.229.1, **9.3 MB, 334 paths**, all needed endpoints present |

## ACME DNS wait test on master (2026-12-04)

The macOS check failed `acme_challenge_wait_does_not_block_the_executor` in
`foundation_proxy`. The test asserted that the whole provision took less than
3 s. The mock CA HTTP flow took about 1.4 s on the runner. The 2 s DNS wait is
async and correct.

The test now measures the 2 s heartbeat itself. On the macOS runner that
heartbeat took 3.3 s to 3.9 s under load, which overlaps the blocking case.
The DNS wait is now 10 s. A yielding wait leaves the heartbeat near 2 s. A
blocking wait makes it about 12 s. The check fails the heartbeat at 6 s. The
HTTP flow time does not affect the check. See #1545 and pull request #1546.

## Generated-code formatting without rustfmt (2026-12-12)

The Publish dry-run failed in `package-workspace`. The job builds `foundation_ci`,
which depends on `foundation_deployment_cloudflare`. The release toolchain installs
with `--profile minimal`, so it has no `rustfmt` binary. The build script of
`foundation_deployment_cloudflare` calls `check()`, and `check()` formatted the
generated code with `rustfmt`. The missing binary made `check()` return an error, and
the build script panicked at `build.rs:80`.

`format_files` now uses `rustfmt` when it is available. When the toolchain has no
`rustfmt`, it formats the generated code in process with `prettyplease`. The in-process
output differs from `rustfmt`'s output. `check()` skips the byte comparison in that mode
and prints a `cargo:warning`. The normal developer build still uses `rustfmt`, so the
committed generated files do not change.

Evidence:

| Step | Command | Result |
|---|---|---|
| Red | `RUSTUP_TOOLCHAIN=1.98.0 cargo check --locked -p foundation_deployment_cloudflare --lib` | Failed. `generation failed: rustfmt failed on the generated code: error: 'rustfmt' is not installed for the toolchain '1.98.0'` |
| Green | Same command | Passed. |
| Tests | `cargo test -p foundation_openapi --test formatter_fallback` and `cargo test -p foundation_codegentools --test codegen` | Passed. |

Files: `backends/foundation_openapi/src/unified/generator.rs`,
`backends/foundation_codegentools/src/codegen.rs`.
Versions: `foundation_openapi` 0.0.10 to 0.0.11, and `foundation_codegentools`
0.1.9 to 0.1.10.

The full `package-workspace` command with the minimal toolchain packaged all 134
crates. Its isolated `infrastructure_llama_bindings` build then stopped because
`tools/llama.cpp` is not initialized on Dark Tower. The CI image bakes that
submodule. The rustfmt failure that stopped the build before packaging is gone.

