# Cloudflare sandbox capabilities and temporary demonstrations

The owner approves decisions 14 through 21 on 13 December 2026.
Use the existing sandbox interfaces. Return a typed capability error when the provider cannot enforce a requested behaviour.
Check support before creating resources. Keep unrelated deployments intact.

## Capability checks

| Issue | Required behaviour | Acceptance check |
| --- | --- | --- |
| #952 | Select a distinct image for each container class. | Start two classes. Verify each image by its digest and its distinct response. |
| #953 | Provide interactive terminals when available. | Check input, output, resize and exit. Verify the configured disconnect policy. |
| #954 | Authenticate access to private sandbox services. | Verify the owner receives the expected reply. Reject anonymous requests and requests from another owner. |
| #955 | Export and restore portable filesystem snapshots. | Restore into a new sandbox. Compare contents, ownership and permissions. Report unavailable runtime snapshots explicitly. |
| #956 | Restrict outbound requests to configured destinations. | Permit an approved destination. Reject an unlisted destination and a redirect to it. |
| #957 | Support storage buckets and directory backups. | Back up a directory and restore it into a fresh sandbox. Compare contents and reject access by another owner. |

## Temporary demonstrations

For #1482, run the health probe during each demonstration. Remove the need for a permanent public endpoint.
Use unique names and record the resources that this run creates. Check readiness and run the sandbox workflow.
Remove only those resources after success, failure or explicit cancellation. Verify their absence and surface cleanup failures.
A failed deployment must never delete an existing resource with the same name.
Apply the [cancellation policy](../04-agent-lifecycle/task.md#approved-cancellation-policy) when the caller loses its connection.

See the [prepared hosted inputs](hosted-acceptance.md) for class images, service replies and the evidence to collect.

## Hosted ownership check for issues 2167, 1784 and 1881

The owner approves two temporary Worker deployments within one Cloudflare account.
Use the existing account only. This approval does not cover a second account.
The agent service worker (`agent_specs`) checks access before creating resources.
The account holds both projects. Each project uses a different approved Cloudflare Access identity.

1. Confirm that the account permits the test and both users can sign in.
2. Use separate browser profiles and separate client registries.
3. Deploy the same workload name with a different response in each project.
4. Check each user's own service and reject requests to the other user's service.
5. Verify that neither user can change the other deployment.
6. Remove the temporary resources and verify their absence.

Follow the [remote workload guide](../../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md#register-an-access-control-plane).
Keep hosted acceptance open if either identity is unavailable.

## Existing applications

The owner authorizes the removal of the four remaining applications only after dependency checks.
Check the account, application identities, live instances and namespace references before deletion.
Keep registry images and separate storage. Verify removal by listing applications and checking each identifier.
Keep this one-time cleanup separate from the automatic demonstration workflow.

### Cleanup receipt

On 13 December 2026, the Trinoxf account listed no Worker scripts, Worker services, Pages projects, or Durable Object namespaces.
The account has no Workers for Platforms dispatch access. All four associated namespace lookups returned HTTP 404.
All 11 visible instance records showed inactive. All six application placements reported a stopped container.

| Application identifier | Delete | Readback |
| --- | --- | --- |
| `a03c5fb6-2ed4-401d-b666-6a351c397cc1` | HTTP 200 | HTTP 404 (1609) |
| `a0373d58-70f3-46be-81eb-aa1937b49fa8` | HTTP 200 | HTTP 404 (1609) |
| `a03b734f-5661-4d14-a14e-92b7f9321b77` | HTTP 200 | HTTP 404 (1609) |
| `a0367f31-5ff2-4bc9-a110-5df0bee10f49` | HTTP 200 | HTTP 404 (1609) |

The refreshed application inventory was empty. The cleanup called only the four application deletion endpoints.

## Issue 952 local verification, 14 December 2026

On Apple Silicon macOS, the library starts two simulated classes with different manifest digests.
The test selects the product class first and then Alpine.
It checks each service reply and recomputes each digest from a separate manifest file.
Unknown images cause no start attempt. Repeated identifiers, repeated digests and missing pins fail registration.
The deployment check confirms that Wrangler keeps each class pin and rejects invalid plans before deployment.

- `cargo test --offline -p foundation_sandbox --features cloudflare,testing --test mod cloudflare::container::` passes all 12 tests.
- `cargo test --offline -p foundation_deployment_cloudflare --test deploy_product each_class_keeps_its_registry_digest` passes.
- The changed Rust files pass the format check. Both manifest digests match the independent file check.

See the [operator guide](../../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-two-pinned-container-classes).
No hosted resources participate. See the shipped two-class Worker check below. Hosted verification remains open.

## Issue 953 local verification, 14 December 2026

On Apple Silicon macOS, `cloudflare::container::terminal_stream_and_disconnect_policy` passes with the `cloudflare,testing` features.
The fixture checks input, output, a resize, process exit, late input, termination and transfer of a live session.
Without a provider, the library returns a typed capability error before execution.
The [guide](../../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#interactive-terminals) describes the required provider.
The stock Worker has no terminal provider. Hosted acceptance remains open.

## Issue 954 local verification, 14 December 2026

The owner receives the service reply. Missing owners, anonymous callers, foreign owners and the guest control port fail before container access.
The WebAssembly check passes with `cloudflare,cloudflare-grants` for `wasm32-unknown-unknown`.
All 14 tests in `cloudflare::container::` pass on Apple Silicon macOS with `cloudflare,testing`.
The all-target check passes. See [the guide](../../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md).
Hosted verification remains open.

## Issue 955 local verification, 14 December 2026

The fixture streams a split archive between independent guest handles and applies the received bytes with the guest unpacker.
The restored file contains `hello`. Its owner and group match the fixture, and its mode is `0640`.
The runtime request returns `UnsupportedCapability` before execution.
All 15 tests in `cloudflare::container::` pass on Apple Silicon macOS with `cloudflare,testing`.
The all-target check passes. See [the guide](../../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md).
Hosted verification remains open.

## Issue 956 local verification, 14 December 2026

The allowed request and local redirect pass. A foreign host, changed port, credentials and foreign redirect fail before transport.
The additional driver test rejects startup, wake and reattachment without confirmed enforcement.
The broader local suite passes 109 of 110 checks twice. `driver_ignores_cpu_and_memory` expects eight virtual processors despite the limit of one.
Issue 872 requires the limit check. The resource test is outside Task 05.
All 16 tests in `cloudflare::container::` pass on Apple Silicon macOS with `cloudflare,testing`.
The all-target check passes. See [the guide](../../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md).
Hosted verification remains open.

## Issue 957 local verification, 14 December 2026

The host stores two archive parts, reopens its saved record and restores the files under a fresh sandbox identifier.
Another owner cannot restore or delete the objects. Corrupt data fails the digest check. Cleanup empties the fixture bucket.
The additional outbound driver test passes. The R2 adapter passes the `wasm32-unknown-unknown` check with `cloudflare,cloudflare-grants`.
All 17 tests in `cloudflare::container::` pass on Apple Silicon macOS with `cloudflare,testing`.
The all-target check passes. See [the guide](../../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md).
Hosted verification remains open.

## Final local check

Commit `5c3ed00c2` passes the 18 focused tests and the deployment digest test.
The final local Cloudflare suite passes 111 tests and fails one.
Run `cargo test --offline -p foundation_sandbox --features cloudflare,testing --test mod cloudflare:: -- --skip e2e`.
The only failure is `driver_ignores_cpu_and_memory` at `backends/foundation_sandbox/tests/cloudflare/driver.rs:338`.
It requests eight virtual processors. The driver limits the count to one.
[Issue #2364](https://github.com/ewe-studios/ewe_platform/issues/2364) tracks the stale test after the validation fix in issue 872.
The corrected suite passes all 124 local Cloudflare tests on the source from pull request 2361.
No hosted test, deployment, or release runs in this check.

## Issue 952 shipped Worker verification

The WebAssembly (Wasm) Worker exports the primary and alternate sandbox classes.
The Worker selects a class by its configured image digest. The index routes later calls by sandbox identifier.
The default Worker configuration still supports its existing image name.

On Apple Silicon macOS, Miniflare and Kiri start two Linux containers through the built Worker.
The local fixture verifies each image manifest and its matching engine image.
The alternate class returns `alternate-fixture` from digest `sha256:00c60537f4201f1d2b2304ccabe79ca715721c756035d8e09d8db7656d2adf5f`.
The primary class returns `primary-fixture` from digest `sha256:e562bcf0061bf09dca67b72c293d68db99728f41c59df2da022669a97a325b58`.
The Worker rejects an unknown digest. Both Stop calls return status 200.
The Wasm check, Worker bundle build, 15 native routing and class tests, and deployment digest test pass.

See the [operator guide](../../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-two-pinned-container-classes) for the local check.

## Verify the merged 2321 source, 15 December 2026

Build the Worker from revision `ff0e58a2b` and run the local checks on Apple Silicon macOS.
The local Worker passes both class starts, the unknown digest rejection, the distinct replies and both Stop calls.
The alternate and primary manifests have digests `sha256:8c4c134257e22dc12963b3c1946a1e620d0a8a3492c7871145697b3f2d5b8efd` and `sha256:402b8dc3fc22590d993ca78fd25990cd5293d7e7afe10eb98e89bba079b79075`.

The private service fixture activates a workload under a signed test identity.
It selects the port of a service that starts with the guest. The guest confirms that the port listens before the slave starts.
The owner receives the expected response. The Worker rejects anonymous and foreign-subject requests with no service bytes.
The test verifies access through the production route. The fixture supplies the saved port, so it does not verify the activation readiness probe.
The separate activation readiness attempt timed out when the staged program did not listen.

The six native checks for issues 953 through 957 pass on the same revision.
See the [hosted acceptance inputs](hosted-acceptance.md) for the remaining checks.

## Verify staged service readiness on integrated 2324 source

Build the Worker from `ea2d46d9b65a8983b70941aee4d7b3d41aba613b`.
The local WebAssembly module has digest `sha256:eacff7fcc6ff441f2c92bebbc6c5fb1319cf1df8a0457c38b700d7f24308d1d5`.
Use Miniflare and Kiri on Apple Silicon macOS with a compatible Linux AMD64 Python guest.
The earlier Python service shape starts, binds port 8080, activates, returns its reply, and stops on this revision.
The guest startup trace shows Python starts and binds. The earlier readiness timeout does not occur.

The repeatable fixture stages a service on port 8021.
It waits for the production WorkloadActivate result. The fixture does not set the port in storage.
The service returns the reply for this run only after it receives the Worker's readiness probe.
The owner gets that reply. Anonymous and foreign-subject requests get an unauthenticated response with no service bytes.
Stop returns status 200. The check uses no hosted resources.

The earlier timeout has no confirmed production cause on this revision.
No Worker or guest code changes. The stronger local check replaces the fixture that set the saved port.

## Verify two local projects with the same workload name

On Apple Silicon macOS, the local Worker fixture stages and activates a Python service in each project.
Both use the name `private-fixture`. Each name lookup returns its own sandbox identifier.
Each service observes the readiness probe and returns the reply for its owner.
Anonymous calls, another subject in the same project and another project cannot read the service.
The denied Stop calls leave both services ready. The owners stop both services with status 200.

The test uses the Worker bundle built from the 2327 fix. Its digest is `sha256:12046c5cc88220f5f5b822762b1373639b02689362189bfec47225ee60fbd2f3`.
See the [operator guide](../../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#private-services).
The hosted checks for issues 2167 and 1784 remain open.

## Verify named Cloudflare routes and publication scope, issue 1784

On Apple Silicon macOS, source revision `3f45f342b` passes 19 native tests with `deploy-cloudflare-cli,cloudflare,testing`.
It verifies saved route selection after restart and checks equal sandbox names under separate owners.
The signed fixture verifies project scope for both Worker selectors and rejects changed module bytes.
The command test verifies that host and driver selection work independently.
The project registry also keeps its saved state after an interrupted write.

Eight more local checks pass with network access disabled.
The fixture builds plain JavaScript and JavaScript with a separate WebAssembly module using Wrangler 4.170.0.
A locked Rust build and the Wrangler build both prepare streamed modules from private source snapshots.
Six tests check workload receipt, preflight, owner binding and activation cleanup.
Three hosted test entries return before contacting a provider because the hosted endpoint is absent.

The [four-format host check](hosted-acceptance.md#named-workload-formats-issue-1784) requires two approved projects and Access identities.
