# Tower checks progress

## #1137 emulated slave deadline verification, 15 December 2026

The test uses source revision `5d6cc0f98748a0a74542f6a00d924f89dc10323d`.
The affected timeout, guest syscall fallback, and slave test files match `origin/master` at `ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868`.
The run uses the assigned Kiri Linux ARM64 host and Docker QEMU for Linux AMD64.
The command is `cargo +nightly-2026-09-20 test --locked --offline --profile uat -p foundation_sandbox --no-default-features --features slave,testing --test mod slave:: -- --test-threads=1`.
The run sets `EWE_SANDBOX_TEST_RPC_TIMEOUT_SECONDS=120`.
All 74 selected tests pass. Zero tests fail or skip. The run takes 103.39 seconds after a 29 minute 9 second first build.
The `slave::exec::exec_deadline_ends_the_process` regression passes.
The emulated `openat2` `ENOSYS` path uses the existing manual guest-root walk, and its tests pass.
The raw log is `.tmp/1137-emulation-5d6cc0f98.log`.
At the time of this receipt, the issue stayed open pending owner review of the named-skip wording.

### Owner acceptance for #1137 on 15 December 2026

The owner accepted the complete 74-test pass on the exact master-equivalent files.
The descriptor-based fallback succeeds when QEMU returns `ENOSYS` for `openat2`.
A named skip is unnecessary because the selected path tests pass.
Issue [#1137](https://github.com/ewe-studios/ewe_platform/issues/1137) is closed.

## Credential issuer output finding

The high-severity CodeQL finding in [PR #2321](https://github.com/ewe-studios/ewe_platform/pull/2321) concerns the success output in `ci/issue_cloudflare_registry_push_credential.py`.
The output used formatting for fixed names. It did not contain credential data.
The success message is now a fixed literal. A synthetic test checks the exact output.
The credential fixture suite passes 18 tests, and `git diff --check` passes.
No real credentials were read, issued, or stored.

The fix is on branch `fix/2321-codeql-credential-output`, based on `2faf5aa01`.
It awaits review and integration through PR #2321.

## Protected registry credential setup

Responsible worker: `tower_checks`.

Two owner-approved issuance attempts were made. Wrangler 4.144.0 returned a generic validation or storage failure.
Wrangler 4.170.0 used the configured account, `registry.cloudflare.com`, push-only scope, and 129600 requested minutes.
Its response matched the configured account and registry host. Its password decoded as a JWT with a future integer expiry.
The JWT did not provide a verifiable non-empty `access` claim. The check stopped before permission and requested-duration validation.
Neither attempt was confirmed stored. The actual permission and expiry remain unknown for both. Either request may have created a temporary credential that remains valid.
No further request was made. No credential value was printed or saved in a file. No other Cloudflare login or credential was accessed.

The existing release issue [#2076](https://github.com/ewe-studios/ewe_platform/issues/2076#issuecomment-7700646663) records the blocker.
The provider documents only `account_id`, `registry_host`, `username`, and `password` in the credential response.
The issuer now treats the password as opaque, records a conservative local deadline, and checks Basic login at the fixed registry root.
The Basic login proves authentication only. It does not prove the granted permission or provider expiry.
The synthetic suite passes 18 tests. It covers the API request, Basic login, validation, failure, and stdin-only storage path.
No live credential or login was used during the synthetic tests.

## One staging upload on 14 December 2026

One later owner-approved request asked for push permission and 129600 minutes.
The issuer checked the documented account and registry fields, then verified Basic login at the fixed registry root.
This verified login only. The documented response does not prove effective permissions or provider expiry.
The protected GitHub environment secret was stored successfully. Metadata was verified at 14:59:55 UTC.
The local deadline is 14 March 2027. No secret value is recorded here.
One local image push succeeded for `registry.cloudflare.com/88ed2dbb1a668225d78a1fac7fc34d40/agent-rpc-worker:staging-2321-570a25b7c9de-20261214`.
The registry digest is `sha256:f56dc61b86e9fc25c13c65dce3bc7e54bb6c66df95675cf6cc24c526d962f9b0`.
No retry, stable release tag, hosted release, or Worker deployment ran.

## Issue #1580 published guest regression

The published-service recovery test and its guide are on branch `fix/1580-live-published-services`.
Commits `ebfa90c22`, `709d886a4`, and `5ba2e7e92` add the test, guide index, readiness checks, and preview prerequisites.

The first hosted run failed before guest boot. Run [49416144737](https://github.com/ewe-studios/ewe_platform/actions/runs/49416144737), job [152104084905](https://github.com/ewe-studios/ewe_platform/actions/runs/49416144737/job/152104084905), tested integration revision `92cc8266a85f92be8f804fe90fe8d1eb16a312f3`.
It reported 468 passing tests and one failure. The new helper did not set the Firecracker driver before validation.
The failure did not exercise guest startup, persistence, recovery, or port checks.

Commit `a346349a3` selected the Firecracker driver. Commit `09d408fd4` uses the host-default direct launch, removes the spawner override from this published test, and fixes Python service indentation.
The existing no-network recovery test keeps its spawner override.
The exact emitted Python service passes syntax compilation.
The Kiri locked offline `--no-run` compile passes on commit `973a181ad`.
It compiles the test file from base `d719d6d7a` with only this fixture change.
Kiri cannot run the live guest because it has no Kernel-based Virtual Machine.
The corrected hosted live run remains pending.

The next hosted run reached the published helper but failed before guest boot.
Run [49419131195](https://github.com/ewe-studios/ewe_platform/actions/runs/49419131195), job [152114743209](https://github.com/ewe-studios/ewe_platform/actions/runs/49419131195/job/152114743209), tested integration revision `122202c54faf341d9a0e32f052c0012f9715a271`.
The published helper used a Firecracker driver without a guest network configuration.
The driver returned `UnsupportedNetwork`; no guest or persistence assertion ran.

Commit `ba21b6c20` adds the default guest network configuration to both published managers.
It reads the actual monitor process id from `network-owner.json` and verifies that record names the saved guest.
The Kiri locked offline `--no-run` compile passes on this commit.
The next hosted live run remains pending.

## Issue #2428 published guest DNS repair

Issue [#2428](https://github.com/ewe-studios/ewe_platform/issues/2428) reports DNS failure in the downloaded Firecracker demo on the earlier candidate.
The failure occurs before the HTTPS request. The demo reads the host resolver from `/etc/resolv.conf` and passes it to the guest.

The root cause is in the published guest path. The Firecracker handle stores its private link DNS proxy, but `SubstrateHandle::dns_proxy()` read only the in-process network runtime.
The runtime is absent after published recovery. The guest then received the host resolver instead of the private link address.

The fix returns the stored proxy and keeps the existing runtime fallback. One shared configuration check now detects both a configured DNS server and an explicit UDP forward for guest port 53.
The published identity stores this address for recovery.
The published-service regression checks both configuration forms before operator exit and after guest recovery.
The approved [Task 03 acceptance](../../tasks/03-operator-and-runtime/task.md) and the [linked Firecracker guide](../../../../backends/foundation_sandbox/docs/guides/how-to-run-linked-firecracker.md#recover-published-services) now include this check.

The fix landed in `0ac17b4564fb5d9cf0425f6c8448d0d52650100e` on `fix/2428-guest-dns`, based on master `b22af4aa4e412f4ad192b508faf9920f9029457f`.
The commit is integrated in [PR #2438](https://github.com/ewe-studios/ewe_platform/pull/2438) at `578a975c19bd6b6713b87c3aaff988c167dce5e8`.
Formatting and whitespace checks pass. The locked offline Mac CLI-feature `cargo check` passes.
The Mac could not cross-compile the Linux test module because `x86_64-linux-gnu-gcc` is not installed.
Hosted run [49446927823](https://github.com/ewe-studios/ewe_platform/actions/runs/49446927823) built the demo artifacts.
The downloaded-demo job [152217168232](https://github.com/ewe-studios/ewe_platform/actions/runs/49446927823/job/152217168232) passed on the integrated candidate.
Both guests resolved `example.com`, validated the public certificate, and received the expected HTTPS response.
The hosted `sandbox-e2e` job passed 469 of 469 tests in run [49446927823](https://github.com/ewe-studios/ewe_platform/actions/runs/49446927823). It includes the named published-service recovery test.
The same run passed `sandbox-cloudflare` and the downloaded-demo job. Both guests resolved `example.com`, validated the public certificate, and received the expected HTTPS response.
The linked Audit run [49446927960](https://github.com/ewe-studios/ewe_platform/actions/runs/49446927960) found Clippy blockers in Docker image builds, proxy TLS, Worker index state, and sandbox tests. Commits `5f1d30e93` and `56de90f79` fix these findings on the follow-up branch.
The exact local platform, proxy, Worker WebAssembly, Firecracker, deployment registry, and Docker test Clippy profiles pass. Hosted verification of the follow-up commits is pending.
Master run 49477456051 passes the DNS and HTTPS check for both guests. Issue #2428 is closed.

## Issue #2454 deployment platform CLI audit

Issue [#2454](https://github.com/ewe-studios/ewe_platform/issues/2454) tracks strict Clippy failures in `foundation_deployment_platform` CLI targets.
The failing hosted job [152272531132](https://github.com/ewe-studios/ewe_platform/actions/runs/49461136394/job/152272531132) ran from PR #2438 revision `f562fe292305b26aea6eea66981bd87b96274c98`.
It reported 129 denied diagnostics across eight CLI files and one rustfmt difference.

The fix removes mechanical Clippy warnings and extracts helpers from long command handlers.
It keeps command order and user-visible diagnostic text.
The exact locked `uat` Clippy command now passes locally with `cli`, `--all-targets`, `--no-deps`, and `-D warnings`.
Package rustfmt check and `git diff --check` pass.
The assigned Cargo home uses the managed MacSSD compiler wrapper and disables `uat` incremental compilation.
The scoped fix is on `fix/2454-platform-cli-audit`; hosted verification and integration remain pending.

## Task 06 #2437 and Sandboxfile #2459 verification

Current master `cb2efad8a60dfca1b17aa95ee3bb08a0b42cd3cd` pins `serde_json` 1.0.157 in both Cloudflare locks.
Both locked checks pass for target `wasm32-unknown-unknown`.
Cargo Audit 0.22.2 checked the locks against database revision `e38d1f9528843c0beafa140dfd9f646e74728dec`.
Both reports omit the three advisories named in #2437.
Each graph still reports RUSTSEC-2026-0387 for `crypto-bigint` 0.5.5; #2317 tracks that separate finding.
Issue [#2437](https://github.com/ewe-studios/ewe_platform/issues/2437) is closed with this evidence.
Logs remain in `.tmp/task2437-evidence`.

The pushed #2459 branch is `fix/2459-sandboxfile-oci-tar` at `c1c9e5a501adb9c9741c2602958ea51d251203f4`.
Its valid tar fixture patch hash matches the recorded value `6f6357aaa1b6a357405dcee05475afe57af3aa921562ee45413bb72873bb0e96`.
I applied the same scoped code diff to current master and ran both Apple Silicon image profiles.
The `images,docker,testing,slave` profile passes `build_from_oci` 1/1.
The same test passes 1/1 when the `cli` feature is enabled.
Current-master logs remain in `.tmp/task2437-evidence`.
The existing Linux x86-64 receipt passes this patch on base `be398a401`.
Keep #2459 open until integration and master verification complete.
