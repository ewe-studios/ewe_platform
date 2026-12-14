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

### Owner decision on 15 December 2026

The owner approves the breaking signing-key change and publication of `foundation_auth`.
Upgrade `jwt-simple` to the current stable version. Update the three public signing types and callers.
Select a new compatible release number for the breaking change under the workspace version rules.
Verify old key and token inputs, current round trips, and both Linux operator graphs.
Check the package with registry dependencies before publication. Verify the published archive and a separate consumer.
Keep unrelated changes and credentials out of the package.

### Authentication release source

The registry lists 0.0.19 as the last release before this change.
Release 0.0.20 uses the public key-pair types from `jwt-simple` 0.15.3.
The version change makes Cargo resolve the breaking interface separately.
The updated caller manifests use 0.0.20.

The compatibility test reads three existing key fixtures and verifies tokens from `jwt-simple` 0.12.14.
It signs and verifies new tokens with the same keys.
The test and the native compile check pass on macOS.
The registry dry run builds the package from published dependencies.
Locked workspace metadata and both Linux operator trees pass.
Both product locks select only `crypto-bigint` 0.7.12.

### Registry verification for authentication 0.0.20

Cargo publishes [authentication 0.0.20](https://crates.io/crates/foundation_auth/0.0.20) from source commit `0c58bb8e784774f87aba5d1a3740d5ec2a72c2cd`.
The registry checksum matches the downloaded package.
Its Secure Hash Algorithm 256-bit (SHA-256) checksum is `54044207f40f7368d3ef0a3729d6b0d573b9ff4d80537b2c60b250848c9429f8`.
The package records a clean source commit, and all 245 packaged source files match it.

A separate Cargo project uses exact registry versions and no source overrides.
It verifies all three old tokens and signs and verifies three new tokens on macOS.
Its lock selects only `crypto-bigint` 0.7.12.
The auth build passes for WebAssembly. All 84 native key and signed-secret tests pass.

### Dependent registry releases

Use the current integration source that includes Cloudflare generated packages 0.2.
The published Cloudflare deployment 0.3.0 matches its release source at a5e522c0f.
Keep the later integration changes to deployment planning and execution.

Publish `foundation_connectrpc_auth` 0.0.3 and `foundation_deployment_cloudflare` 0.4.0.
Both read the published `foundation_auth` 0.0.20 dependency.
The ConnectRPC crate exposes authentication configuration and error types.
The Cloudflare crate exposes the authentication secret type.
The new release numbers let existing registry consumers keep their previous type identities.

Before publication, test the local packages and run the registry dry runs.
Use the packaged sources in a separate consumer to verify the shared public types.
Repeat the check with the exact registry versions after publication.
Resolve the sandbox dependency graph for both Linux operator targets.
Require one `foundation_auth` version and the patched `crypto-bigint` series.
Record the source commit and archive checksum for each package.

The pre-publication consumer uses both staged packages and registry authentication 0.0.20.
It passes the registry auth verifier configuration into the ConnectRPC authenticator.
It also checks that the Cloudflare constructor receives the registry auth credential type.
The test passes on macOS.
Both Linux operator dependency trees select the same authentication and curve package versions.

Cargo assembles the sandbox archive with the two staged dependencies.
Its registry lock selects only authentication 0.0.20, `jwt-simple` 0.15.3, and `crypto-bigint` 0.7.12.
The staged package step makes no registry changes.

The native suites pass 30 ConnectRPC tests and four Cloudflare deployment tests.
The source includes the merged Cloudflare deployment changes.
The generated Cloudflare manifests match the merged source without new versions.

### Published dependent verification

Both registry dry runs pass before publication.
Cargo publishes the two packages from clean source commit `e7597fd3bf40d9384a2eb3798967ca5f40c88c16`.
The downloaded archives match their registry checksums and packaged source files.
Five ConnectRPC source files and 35 Cloudflare source files match the commit.

| Package | SHA-256 checksum |
| --- | --- |
| [ConnectRPC authentication 0.0.3](https://crates.io/crates/foundation_connectrpc_auth/0.0.3) | `8c0fcf88371da790049fe61658d6c5f75c63e8a54377a3e8110034b236942a9b` |
| [Cloudflare deployment 0.4.0](https://crates.io/crates/foundation_deployment_cloudflare/0.4.0) | `4923a17ac9c777ab0c744b64c0e21f1cc47337b3e6c7ecd98f442dee9c0438f0` |

The macOS consumer uses these exact dependencies from the registry.

```toml
[dependencies]
foundation_auth = { version = "=0.0.20", default-features = false }
foundation_connectrpc_auth = "=0.0.3"
foundation_deployment_cloudflare = { version = "=0.4.0", default-features = false, features = ["cloudflare"] }
foundation_netio = { version = "=0.0.21", default-features = false }
```

The test passes a verifier configuration to ConnectRPC and checks the Cloudflare constructor's credential type.
The normalized sandbox package also resolves both Linux operator targets from the registry.
It selects one authentication release and only `crypto-bigint` 0.7.12.
This check verifies the dependency graph. It does not execute the Linux operator.

### RustSec release gate, 15 December 2026

The release source selects the dependencies at `8650934979b7e44877dbe5ec4d579d92405afea1`.
Cargo Audit 0.22.2 uses [RustSec revision 65a1036](https://github.com/RustSec/advisory-db/commit/65a1036c9f9dd0462391d097dc7c0933d33e7e65) with 1,645 advisories.
The operator audits use the linked lock with the Linux operating system and architecture filter.
The locked dependency trees confirm the paths for each architecture.

| Lock and filter | Vulnerability reports | Unsound warnings | Unmaintained warnings | Exit status |
| --- | ---: | ---: | ---: | ---: |
| Workspace, unfiltered | 26 | 13 | 12 | 1 |
| Linked operator, Linux x86-64 | 1 | 9 | 4 | 1 |
| Linked operator, Linux Arm64 | 0 | 9 | 4 | 0 |
| Upstream Firecracker, unfiltered | 3 | 1 | 0 | 1 |

All three platform audits omit [RUSTSEC-2026-0387](https://rustsec.org/advisories/RUSTSEC-2026-0387.html).
Their locks resolve the patched `crypto-bigint` 0.7.12.
The x86-64 report is [RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620.html) for `curve25519-dalek` 4.1.3.
The only operator path is WireGuard, then `foundation_boringtun`, then `x25519-dalek` 2.0.1.
The advisory excludes the multiplication operation in `x25519-dalek`.
The 5.x curve dependency is separate and uses 5.1.0.

The upstream lock reports three `serde_json` 1.0.151 advisories and one `rustix` 1.1.4 warning.
The linked operator selects the patched `serde_json` 1.0.157 and `rustix` 1.1.6 on both Linux targets.
The upstream lock retains withdrawn `pin-project-lite` 0.2.17 and Serde 1.0.229 packages.
The audited linked lock has zero withdrawal reports.
Cargo Audit cannot complete the upstream withdrawal check because four entries are missing from its registry cache.

| Dependency root | Reports and next compatible target | Issue |
| --- | --- | --- |
| `foundation_testbed` → `deno_fetch` 0.285.0 and `deno_net` 0.253.0 → Hickory 0.25.2. `deno_fs` and `deno_io` also retain `rand` 0.8.5. | Seventeen vulnerability reports and one unsoundness warning. Hickory 0.26.2 covers six reports. Eleven list no patched release in the evidence. The Rand fix starts at 0.8.6 in the same series, but Deno requires exactly 0.8.5. | [Deno cutover #139](https://github.com/ewe-studios/ewe_platform/issues/139) and [security gate #447](https://github.com/ewe-studios/ewe_platform/issues/447) (high). |
| `libsql` 0.10.0 → Hyper 0.14 and Tonic 0.11 → `h2` 0.3.27. `hyper-rustls` and `tokio-rustls` 0.25 retain `rustls` 0.22.4 and `rustls-webpki` 0.102.8. | Eight vulnerability reports. A replacement libSQL dependency graph must reach `h2` 0.4.16, `rustls` 0.23.46, and `rustls-webpki` 0.103.16 in their respective series. Published libSQL 0.10.0 still requires the old families. | [#447](https://github.com/ewe-studios/ewe_platform/issues/447) (high). |
| `foundation_wireguard` and `foundation_nativeapis` → `smoltcp` 0.12.0 → `heapless` 0.8.0. | Nine unsoundness warnings in the workspace and each operator audit. Evaluate `smoltcp` 0.14.0 for both callers and resolve `heapless` 0.9.4 or later in that series. The dependency trace does not establish an affected call. | [#2365](https://github.com/ewe-studios/ewe_platform/issues/2365) (medium). |
| `fff-search` 0.9.6 and `ssh2-config` 0.6.0 → `git2` 0.20.4. | Two workspace unsoundness warnings. Candidate parent versions are `fff-search` 0.12.0 and `ssh2-config` 0.10.0. Both accept `git2` 0.21.0. This pass does not test either parent upgrade. | Workspace follow-up under [#447](https://github.com/ewe-studios/ewe_platform/issues/447). |
| `ratzilla` 0.3.1 → `beamterm-renderer` → `beamterm-core` 1.0.0 → `lru` 0.16.4. | One workspace unsoundness warning. A later parent must accept `lru` 0.18.2 or a later patched release. The published parent still requires 0.16. | Workspace follow-up under [#447](https://github.com/ewe-studios/ewe_platform/issues/447). No user interface work in this release. |

The linked package's four unmaintained notices concern `bincode`, `chrono`, `rustls-pemfile`, and `unsafe-libyaml`.
The workspace's twelve unmaintained notices remain in the raw audit evidence.
They do not add vulnerability reports or new release blockers.

The remaining advisories have no compatible lock-only repair in the current constraints.
Cargo uses resolver 3. The test crate inherits the workspace minimum Rust version of 1.98.
The latest relevant master security runs fail for the [workspace](https://github.com/ewe-studios/ewe_platform/actions/runs/48774793265) and the [linked product](https://github.com/ewe-studios/ewe_platform/actions/runs/48774793081).
The later successful [indicatif update](https://github.com/ewe-studios/ewe_platform/actions/runs/48784896885) covers a separate package.
Keep #447 open until the affected master security runs pass.
The #2317 repair passes this branch audit and still needs verification on master.
The evidence covers the named release source commit.
It makes no audit claim for the downstream integration branch or master.
