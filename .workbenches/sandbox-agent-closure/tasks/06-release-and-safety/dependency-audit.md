# Task 06, decision 26. Dependency audit on 14 December 2026

Issue [#447](https://github.com/ewe-studios/ewe_platform/issues/447) requires a successful Dependabot run.
The branch has no such result. Keep the issue open.

A lock file records the package versions that Cargo selects.
The Linux release uses the linked operator lock in `ci/package_sandbox.sh`.
The upstream Firecracker lock verifies the source. It does not select the operator packages.

## Checks on macOS

Cargo uses Rust 1.98 as the workspace minimum.
`foundation_testing` inherits that value.
Cargo Audit 0.22.2 reads 1,641 advisories at [RustSec revision 9af89d8](https://github.com/RustSec/advisory-db/commit/9af89d8dc6de67777f9d58b78106c8add835ea2b).
Each audit returns status 1. The counts include all locked packages.

| Lock | Vulnerabilities before and after | Unsound warnings before and after | Yanked packages before and after | Unmaintained warnings |
| --- | --- | --- | --- | --- |
| Workspace | 27 → 27 | 15 → 13 | 5 → 0 | 12 |
| Linked operator | 2 → 2 | 13 → 9 | 3 → 0 | 4 |
| Upstream Firecracker 1.18.0, unchanged | 3 | 1 | 4 | 0 |

The workspace updates `event-listener` and `lru` 0.18.
It replaces the yanked versions of `async-executor`, `fqdn` and the three Serde packages.
The operator updates `event-listener`, `rustix`, Tokio and the three Serde packages.
Its `jwt-simple` 0.12.17 permits `rand` 0.8.8.

The upstream lock matches the digest in `backends/foundation_sandbox/specs/firecracker-release.toml`.
Its three findings concern `serde_json` 1.0.151.
Both Linux operator trees select 1.0.157 for Firecracker.

## Repeat the checks

Run these commands at the worktree root.
The first command prepares the pinned source and applies the release patches.
Locked metadata and both Linux tree checks pass on macOS.
These checks do not execute the Linux operator.

```sh
cargo run --locked --profile uat -p foundation_ci -- sandbox-prepare-firecracker
product=infrastructure/sandbox_firecracker_host
cargo metadata --locked --all-features --format-version 1 > /dev/null
cargo metadata --locked --manifest-path "$product/Cargo.toml" --format-version 1 > /dev/null
cargo tree --locked --manifest-path "$product/Cargo.toml" --target x86_64-unknown-linux-gnu
cargo tree --locked --manifest-path "$product/Cargo.toml" --target aarch64-unknown-linux-gnu
cargo audit --json
cargo audit --no-fetch --json -f "$product/Cargo.lock"
cargo audit --no-fetch --json -f infrastructure/firecracker/Cargo.lock
```

## What remains

- The workspace retains 17 Hickory findings through Deno. Issue [#139](https://github.com/ewe-studios/ewe_platform/issues/139) tracks that dependency.
- The libSQL dependency chain retains one `h2`, two `rustls` and five `rustls-webpki` findings.
- Both locks retain `crypto-bigint` 0.5.5 through `elliptic-curve` 0.13.8.
  [Issue #2317](https://github.com/ewe-studios/ewe_platform/issues/2317) tracks the incompatible authentication dependency changes.
- Only `x25519-dalek` uses `curve25519-dalek` 4.1.3 in both locks.
  [RustSec advisory 2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620.html) excludes its multiplication operation.
  The audit still counts this version.
- Both locks retain nine warnings for `heapless` 0.8 through `smoltcp` 0.12.
  The workspace also retains two warnings for `git2`, one for `lru` 0.16 and one for `rand`.
  Deno requires exactly `rand` 0.8.5.

## Release-blocking cryptography follow-up

Both Linux operator targets reach `crypto-bigint` 0.5.5 through normal dependencies.
`foundation_auth` uses P-256 directly. Its `jwt-simple` dependency also uses P-256, P-384, and secp256k1.
P-256, P-384, and secp256k1 are elliptic curves used for digital signatures.
The [RustSec advisory](https://rustsec.org/advisories/RUSTSEC-2026-0387.html) recommends `crypto-bigint` 0.7.9 or later.

Cargo rejects a dry-run update to 0.7.12 for each lock.
The shared dependency, `elliptic-curve` 0.13.8, requires `crypto-bigint` 0.5.
The compatible `jwt-simple` 0.12.17 update in the operator still selects that curve family.

| Scope | Dependency decision for [#2317](https://github.com/ewe-studios/ewe_platform/issues/2317) |
| --- | --- |
| Both locks | Move `foundation_auth` to `p256` 0.14.0 and `jwt-simple` 0.15.3. Version 0.13.0 is the first `jwt-simple` release that selects the 0.14 curve family. |
| Workspace | Also move `foundation_proxy` to `p256` 0.14.0 and `foundation_keychain` to `age` 0.13.0. The newer `age` moves its `hpke` dependency to 0.15.2 or later. |
| Both locks | Verify that the new curve family resolves to `elliptic-curve` 0.14.3 and a patched `crypto-bigint`. |

Review the public signing-key variants before approving the upgrade.
Those variants expose `jwt-simple` types.
Check token signing and verification, private key parsing, and decryption of existing keychain data.
Repeat both Linux operator tree checks and audit both locks.

### Direct P-256 dependency update

Authentication and the proxy now select the workspace `p256` 0.14 dependency.
The linked operator selects it for authentication on both Linux targets.
Both locks select `crypto-bigint` 0.7.12 for this curve family.
The patch keeps the existing signing-key variants and dependency types.

The linked operator still reaches the older curve family through `jwt-simple`.
Its P-256, P-384, and secp256k1 dependencies are mandatory in the 0.12 series.
The public `JwtSigningKey` enum accepts three concrete key types from that series.
Accepting key types from a later series requires a public interface decision.

The macOS check for `foundation_auth` and `foundation_proxy` passes with the `uat` profile.
Locked dependency tree checks pass for both Linux operator targets.
The macOS key parsing, key store, and signed-secret suites pass all 84 tests.
The proxy certificate provisioning suite passes all five tests.

### Keychain encryption dependency update

The keychain now uses `age` 0.13.0 and resolves `hpke` 0.15.3.
Both select the P-256 0.14 curve family.
Locked workspace metadata passes with all features.
The all-target workspace dependency tree shows `jwt-simple` as the sole path to `crypto-bigint` 0.5.5.

The macOS provisioning suite passes all four tests.
The legacy test decrypts the passphrase fixture from `age` 0.12.1 and checks the plaintext digest.
The provisioning suite also verifies current key encryption and retrieval.
The test run disables debug information and incremental builds to fit the build volume.

The workspace and linked operator still require a decision on the public signing-key types before the advisory can close.

## Master and Worker verification on 15 December 2026

[Pull request #2361](https://github.com/ewe-studios/ewe_platform/pull/2361) merged at `b22af4aa4e412f4ad192b508faf9920f9029457f`.
The audit uses Cargo Audit 0.22.2 and [RustSec revision e38d1f9](https://github.com/RustSec/advisory-db/commit/e38d1f9528843c0beafa140dfd9f646e74728dec).
The workspace and linked operator results use the exact master locks.

| Dependency graph | Master vulnerability reports | Reports after the Worker lock changes |
| --- | ---: | ---: |
| Workspace | 27 | 27 |
| Linked operator, Linux x86-64 | 2 | 2 |
| Linked operator, Linux Arm64 | 1 | 1 |
| Cloudflare Worker | 4 | 1 |
| Cloudflare demo | 4 | 1 |

Both Worker locks move `serde_json` from 1.0.154 to 1.0.157.
Each audit clears RUSTSEC-2026-0649, RUSTSEC-2026-0650, and RUSTSEC-2026-0659.
Issue [#2437](https://github.com/ewe-studios/ewe_platform/issues/2437) records these three findings.
Each lock changes only the package version and its registry checksum.
The locked Worker check passes for `wasm32-unknown-unknown` on Apple Silicon.
The two fixed locks still report two unsoundness warnings, three unmaintained packages, and five withdrawn package versions each.

Locked dependency trees on both Linux targets pass.
Both show `jwt-simple` 0.12.17, `elliptic-curve` 0.13.8, and `crypto-bigint` 0.5.5 in the linked operator.
The workspace and Worker locks also retain [RUSTSEC-2026-0387](https://rustsec.org/advisories/RUSTSEC-2026-0387.html).
The linked x86-64 audit also reports `curve25519-dalek` 4.1.3.
Its only operator path uses the multiplication operation that [RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620.html) excludes.

The separate [release verification](https://github.com/ewe-studios/ewe_platform/commit/cef26a59d04a7a224a66419c871bd238f4acfe2c) checks the published authentication set on its own source revision.
That set uses Authentication 0.0.20, ConnectRPC Authentication 0.0.3, and Cloudflare Deployment 0.4.0.
On that revision, the normalized sandbox package resolves only `crypto-bigint` 0.7.12 on both Linux targets.
Master still selects Authentication 0.0.19, ConnectRPC Authentication 0.0.2, and Cloudflare Deployment 0.3.0.
For [#2317](https://github.com/ewe-studios/ewe_platform/issues/2317), adopt the verified release set and regenerate the sandbox locks.
Repeat the old-key compatibility and operator graph checks on the integrated source.

Issue [#447](https://github.com/ewe-studios/ewe_platform/issues/447) remains open.
The workspace still reports 17 Hickory findings through Deno [#139](https://github.com/ewe-studios/ewe_platform/issues/139).
The libSQL graph still reports one `h2`, two `rustls`, and five `rustls-webpki` findings.
The two [workspace](https://github.com/ewe-studios/ewe_platform/actions/runs/48774793265) and [linked operator](https://github.com/ewe-studios/ewe_platform/actions/runs/48774793081) Dependabot runs fail.
The linked operator also retains nine `heapless` warnings tracked under [#2365](https://github.com/ewe-studios/ewe_platform/issues/2365).

### Authentication integration for issue 2317

The authentication check uses master `4b5cd5176` with the release updates.
Revision `c857fd780` adds preset changes and leaves the package sources and locks unchanged.
It retains the current key store and Cloudflare deployment code.
The workspace check includes the interface owner's one-line test dependency update from `0c58bb8e7`.
Apply that update with the authentication changes in the same integration.

All 11 affected Cargo locks select only `foundation_auth` 0.0.20, `jwt-simple` 0.15.3 and `crypto-bigint` 0.7.12.
The linked operators and Worker also select `foundation_connectrpc_auth` 0.0.3 and `foundation_deployment_cloudflare` 0.4.0.

| Locked Cargo tree | Result on the Mac |
| --- | --- |
| Workspace authentication with the server test feature | Pass in the isolated integration copy |
| Linked Linux operator for x86-64 and Arm64, with both GNU and musl libraries | All four pass |
| WebAssembly Worker and sandbox demo | Both pass |
| Seven other independent WebAssembly dependency trees | All pass |

OpenSSL verifies the old Ed25519, P-256 and RSA token signatures.
It also signs new messages and verifies each signature with the same keys.
The Rust test `prior_signing_keys_verify_old_and_current_tokens` passes on macOS.
It verifies old token claims, signs fresh tokens with the same keys and verifies their subject and scope.
The check uses one build job.

```sh
cargo test --locked --profile uat -j 1 -p foundation_auth --features server-test --test foundation_auth_tests prior_signing_keys_verify_old_and_current_tokens
```

Keep [issue 2317](https://github.com/ewe-studios/ewe_platform/issues/2317) open until master passes verification.

### Remaining reports for issue 447

Cargo Audit 0.22.2 uses [RustSec revision e38d1f9](https://github.com/RustSec/advisory-db/commit/e38d1f9528843c0beafa140dfd9f646e74728dec).
No audited lock reports RUSTSEC-2026-0387.

| Lock or target | Vulnerability reports | Remaining dependency |
| --- | ---: | --- |
| Workspace | 26 | Deno retains 17 Hickory reports. libSQL retains eight transport and certificate reports. One report concerns the curve library. |
| Linked Linux operator on x86-64 | 1 | The only path to `curve25519-dalek` 4.1.3 uses `x25519-dalek` 2.0.1. |
| Linked Linux operator on Arm64 | 0 | Both operator targets retain nine `heapless` warnings through `smoltcp` 0.12.0. |
| Worker and demo | 0 each | Each lock retains two withdrawn versions and two `git2` warnings. |
| Upstream Firecracker | 3 | The upstream lock selects `serde_json` 1.0.151. Both linked targets select 1.0.157. |

[The curve advisory](https://rustsec.org/advisories/RUSTSEC-2026-0620.html) excludes the peer multiplication in `x25519-dalek`.
For a dependency update, check `foundation_boringtun` with `x25519-dalek` 3.0.0 and `curve25519-dalek` 5.1.0.
For [issue 2365](https://github.com/ewe-studios/ewe_platform/issues/2365), check both `foundation_nativeapis` and `foundation_wireguard` with `smoltcp` 0.14.0 and `heapless` 0.9.4.
The Worker locks can test `pin-project-lite` 0.2.19 and `sha2` 0.11.3 to replace withdrawn versions.
The Worker lock reaches `git2` through `fff-search`. The WebAssembly tree excludes this path.
These candidates require separate compatibility checks.

Cargo Audit lacks five upstream registry entries.
Direct registry checks match all five checksums and show no withdrawals for those entries.
The upstream lock retains four other withdrawn versions and a `rustix` warning.
Both linked targets select `rustix` 1.1.6.
Keep [issue 447](https://github.com/ewe-studios/ewe_platform/issues/447) open.

## Clean operator resolution on 16 December 2026

On macOS, a clean archive of `640170dce` lacks two manifests under `infrastructure/sandbox_firecracker_host/source`.
Cargo metadata exits with status 101 at the local `vmm-sys-util` patch.
The [operator update job](https://github.com/ewe-studios/ewe_platform/actions/runs/48774793081) stops at the Firecracker manifest before it runs Cargo.

After source preparation, the pinned commit, three patch digests and four upstream file digests match.
The locked dependency trees resolve for both Linux processor targets.
They select Firecracker 1.18.0, `rustls` 0.23.49 and `rustls-webpki` 0.103.16.
The preparation step runs in the platform build. A clean dependency update still lacks those inputs. Issue #2577 remains open.

The [workspace update job](https://github.com/ewe-studios/ewe_platform/actions/runs/48774793265) reached dependency resolution.
The current root lock selects `glib` 0.22.11, `hickory-resolver` 0.25.2 and `libsql-sqlite3-parser` 0.13.0.
A weekly version update cannot establish that the security update succeeds. Issue #447 remains open.

## Prepared operator update check on 20 December 2026

The [operator dependency workflow](../../../../.github/workflows/sandbox-operator-dependencies.yaml) uses a free GitHub-hosted Linux runner.
The [check script](../../../../ci/check_sandbox_operator_dependencies.sh) uses the existing Firecracker source preparation.
It checks the locked AMD64 and Arm64 dependency graphs before and after the update.
It selects registry packages for the update and checks that every Git source keeps its locked revision.
It checks the tracked change set before and after the second preparation.
It writes a review patch for the operator lock alone.

A clean local source copy starts without the Firecracker checkout or generated source.
The preparation checks out the pinned revision and applies all three release patches.
Both locked Linux dependency graphs pass before and after the registry update.
The patch changes only the operator lock. It retains the Git revisions and passes the reverse patch check.

The local cases reject a wrong Firecracker pin, a dependency revision change, and a tracked edit outside the operator lock.
They also reject a source preparation failure and record a successful empty update.
The shell syntax check and workflow lint pass.
The hosted check starts on schedule or by manual dispatch after the workflow reaches the default branch.
[Operator issue #2577](https://github.com/ewe-studios/ewe_platform/issues/2577) · [Manual dispatch rules](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/manually-run-a-workflow)

## Hosted operator update check on 21 December 2026

The [Hosted operator check](https://github.com/ewe-studios/ewe_platform/actions/runs/50722186837) passes on master at `e13b25c6fcf0d00a2e4a280b6f542cf83d746a07`.
The clean checkout prepares the pinned Firecracker source.
Both locked Linux graphs (x86-64 and Arm64) resolve before and after the registry update.
The check keeps the Git source revisions and limits the update to the operator lock.
The [Operator lock patch](https://github.com/ewe-studios/ewe_platform/actions/runs/50722186837/artifacts/17405344151) contains the review patch.
[Issue #2577](https://github.com/ewe-studios/ewe_platform/issues/2577) meets the approved hosted check condition.
[Issue #447](https://github.com/ewe-studios/ewe_platform/issues/447) still requires a successful workspace Dependabot run.
The uploaded artifact has 28,057 bytes.
The artifact SHA-256 digest is `29ac83e680e750baf561e4dcc20afbfbf20b65e1a75144aee14921355e893f86`.

## Root Cargo security update on 21 December 2026

The operator selects **Try again** on [alert 299](https://github.com/ewe-studios/ewe_platform/security/dependabot/299).
GitHub starts [run 50902885784](https://github.com/ewe-studios/ewe_platform/actions/runs/50902885784) on [master 9555e3626](https://github.com/ewe-studios/ewe_platform/commit/9555e362604d2436972ab0059d5b167b608d967c).
The [Dependabot job](https://github.com/ewe-studios/ewe_platform/actions/runs/50902885784/job/157127604391) ends at 21:43:15 Coordinated Universal Time (UTC).
The updater exits with status 1 and reports four errors.

| Package | Version | Dependabot result |
| --- | --- | --- |
| [hickory-proto](https://github.com/ewe-studios/ewe_platform/security/dependabot/97) | 0.25.2 | Current constraints prevent the required update to 0.26.1 or later. |
| [hickory-resolver](https://github.com/ewe-studios/ewe_platform/security/dependabot/256) | 0.25.2 | Current constraints prevent the required update to 0.26.2 or later. |
| [libsql-sqlite3-parser](https://github.com/ewe-studios/ewe_platform/security/dependabot/38) | 0.13.0 | Dependabot finds no security update. |
| [rustls-webpki](https://github.com/ewe-studios/ewe_platform/security/dependabot/54) | 0.102.8 | Dependabot finds no compatible security update. |

The [workspace lock](https://github.com/ewe-studios/ewe_platform/blob/9555e362604d2436972ab0059d5b167b608d967c/Cargo.lock) identifies two dependency paths.

- `foundation_testbed` selects `deno_fetch` 0.285.0 and `deno_net` 0.253.0 directly and through `deno_websocket` 0.266.0.
  Both require Hickory Resolver 0.25.2 within the 0.25 series.
  The resolver and `deno_net` select Hickory Proto 0.25.2.
  [Issue 139](https://github.com/ewe-studios/ewe_platform/issues/139) tracks replacement of the Deno integration.
- `libsql` 0.10.0 selects the parser and `hyper-rustls` 0.25.0.
  The latter selects `rustls` 0.22.4 directly and through `tokio-rustls` 0.25.0.
  This version of `rustls` selects `rustls-webpki` 0.102.8.

The current stable releases of both Deno packages and `libsql` retain these constraints.
Check the [Deno fetch](https://index.crates.io/de/no/deno_fetch), [Deno network](https://index.crates.io/de/no/deno_net) and [libsql](https://index.crates.io/li/bs/libsql) package records before another update.
Keep [issue 447](https://github.com/ewe-studios/ewe_platform/issues/447) open until the root Cargo security update succeeds.
Feature 11 separately requires the full Linux, macOS and Windows audit.
