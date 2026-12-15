# Tower checks learnings

For #1137, run the complete `slave::` test selection under QEMU on the ARM64 host.
The existing test timeout override handles slow emulation; no source change was needed.
The 120-second override passes all 74 slave tests on the current master-equivalent files.
The Linux guest root code handles `openat2` returning `ENOSYS` with a manual walk, so the syscall case passes instead of failing or being skipped.
Record the exact source revision, master file comparison, emulated platform, command, timeout, and raw log.
The initial receipt asked the owner to review its named-skip request. The owner accepts the existing fallback instead: QEMU returns `ENOSYS`, the manual walk passes, and no skip is needed.

The success line formatted fixed environment and secret names. The scanner flagged the flow as sensitive output, although it exposed no credential value.
A fixed success message removes the formatting flow and avoids claiming that the secret value was displayed.
Test the exact emitted message with a synthetic credential fixture. Do not access a real credential for this check.

Two owner-approved requests were made. Wrangler 4.144.0 returned a generic validation or storage failure. Wrangler 4.170.0 matched the configured account and managed registry, but its JWT did not expose the `access` claim expected by the validator.
The 4.170.0 response passed the basic future-expiry check, but its requested lifetime and permissions could not be verified.
Neither request was confirmed stored. Either temporary credential may remain valid. No further request was made. Do not retry when validation or storage fails.
Capture command output only in memory. Validate all fields before sending the JSON secret to GitHub through standard input.
Test each parsing, validation, expiry, and storage failure path with synthetic values before the next owner-approved request.
Cloudflare documents an opaque registry password. Its credential response does not document effective permissions or expiry.
The registry uses a Basic challenge at `/v2/`. This check proves login only. It does not prove push-only scope.
Use the requested permissions and lifetime in the API call, then apply a local deadline from request start.
Reject a documented identity mismatch, malformed response, explicit conflicting permission or expiry, unexpected Basic challenge, failed login, or redirect.
Disable proxies and redirects so the API token and registry login stay on their fixed endpoints.
Check that the protected GitHub secret does not exist before requesting a credential. Send the new secret only through standard input.
Do not retry after a provider response when validation or storage fails. A temporary credential may remain active.
Test the complete success and failure paths with synthetic transport and credentials. Do not run live auth for these tests.
The 18-test suite covers control characters in API tokens, malformed challenges, redirects, failed login, and secret-storage checks.

One later approved registry request returned documented account and host fields. Basic login passed at the expected `/v2/` challenge.
The request asked for push permission. The documented response does not prove effective permissions or exact expiry.
The local deadline uses the requested 90-day duration. One staging push confirmed that this credential can push the selected image.
Do not report this as independent proof that the credential has no other rights.

The first hosted issue #1580 test failed during input validation because the spec omitted `DriverId::Firecracker`.
The runner uses the nonlinked runtime. `FirecrackerLaunch::HostDefault` selects its direct launch path.
An explicit unjailed request needs linked-runtime permission and is invalid in this runner.

The published-service test must use the real process spawner.
The earlier no-network test still needs its `SurvivingSpawner` fixture, so keep that override local to that helper.
Rust string continuation removed the Python indentation after `while`.
Use concatenated string literals and compile the emitted script to check its syntax.

The published recovery manager needs `GuestNetworkConfig`; otherwise the Firecracker driver rejects `NetworkMode::Host` before boot.
The default configuration provides guest and host link addresses.
The driver copies published ports from the spec into this configuration and adds DNS forwards from the spec.
This test uses IP addresses and needs no DNS lookup.

The published child reports the helper process id, not the Firecracker monitor id.
The run directory `pid` file therefore cannot pin the monitor sockets.
Read the `monitor` field from `network-owner.json`, check its guest id, then verify both monitor sockets.

The downloaded Firecracker demo used the host resolver address from `/etc/resolv.conf`.
A published guest must instead receive the private link DNS proxy when the network has a DNS forward.
The initial handle kept that address, but the published recovery path created a handle without a network runtime.
Its `dns_proxy()` method ignored the saved address and returned no proxy.

Detect DNS proxy use from both configured DNS servers and explicit UDP forwards to guest port 53.
Store the same address in the published identity and return it from the handle after recovery.
Test both configuration forms before and after recovery. The downloaded demo on PR #2438 now resolves `example.com`, validates the public certificate, and receives the expected HTTPS response in both guests. Keep #2428 open until the same check passes on master.
The Mac CLI-feature library check passes. A Linux test-module cross-check cannot compile `ring` because the configured cross-GCC binary is absent; use the hosted Linux runner for this check.

## Issue #2454 deployment platform CLI audit

The hosted strict audit found 129 diagnostics after the CLI feature-powerset build.
Most were direct formatting and reference suggestions.
The remaining findings included lossy byte-size casts, PID sign casts, and command handlers that exceeded the line limit.
Use integer byte scaling and helper functions to keep behavior predictable without lint suppressions.
The assigned Cargo home already contains the managed compiler wrapper; direct `sccache --show-stats` needs the repository socket variables to inspect its service.

## Issue #2474 Worker R2 bounded reads

The R2 object body must use its readable stream. `arrayBuffer()` loads the entire object before the caller receives data.
Check each JavaScript chunk length and the configured total before copying the chunk.
Cancel the stream reader when the caller drops the stream or a limit fails.
The Worker binding returns an R2 object body as a typed readable stream.

The 20 mebibyte multipart test reads its uploaded body back.
The new default read cap is 16 mebibytes, so the test must configure a matching limit.
The initial local link failed because the pinned Rust linker could not load `libLLVM.dylib`.
Homebrew `wasm-ld` worked through a command-scoped Cargo target linker variable.
The managed per-worktree Cargo home remained unchanged and passed the repository's exact configuration check.
The provider wrapper overlay from `9766640de` was temporary. Restore the original worktree file after the test.
