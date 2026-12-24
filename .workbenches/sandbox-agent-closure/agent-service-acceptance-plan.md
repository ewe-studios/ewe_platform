# Agent service acceptance

The owner approved these four items on December 12, 2026.
This plan covers verification for specification 83 features 05 and 06.
The approved service behavior stays in the feature records.

## Browser service call

Use the WebAssembly browser client and the existing Miniflare fixture for `cf-agent-rpc`.
Miniflare runs Cloudflare Worker code on the test machine.
Use a deterministic model fixture and a short-lived, signed test credential.
Serve the browser client from a separate loopback origin. Allow that origin in the Worker.

```mermaid
sequenceDiagram
    participant Browser as Headless browser
    participant Worker as Local agent Worker
    participant Model as Model fixture
    participant Test as Test driver
    Browser->>Worker: Create instance
    Browser->>Worker: Stream a turn
    Worker->>Model: Send prompt
    Model-->>Worker: Release first text event
    Worker-->>Browser: Deliver first text event
    Browser-->>Test: Report first text
    Test->>Model: Release remaining reply
    Model-->>Worker: Release second text event and completion
    Worker-->>Browser: Deliver text and completion
    Browser->>Worker: Destroy instance and verify empty list
```

The browser receives the first text before the model completes its reply.

1. Extend the existing agent browser test workspace and reuse the local Worker fixture.
2. Build the browser client and Worker from the same revision.
3. Run the client with the existing headless Chromium test driver. Check the browser's cross-origin preflight.
4. Create an instance and start the turn through the browser client.
5. Release the final fixture text only after observing the first browser text event.
6. Check the exact reply, one completion event, and a successful final status.
7. Destroy the instance and verify an empty list. Stop the temporary processes.
8. Record the platform, browser version, revision, and test result.

The test fails if the browser or Worker is absent, the first event is buffered, or cleanup fails.
Add a short rerun entry to the existing agent browser example guide.
Use test logs as evidence. This work adds no user interface.

## Two personal Workers

Use the existing Cloudflare project and personal Worker provisioning commands.
Each owner uses an independent browser profile, client registry, and signed-in session.
The test needs two account-approved identities and an operator with project deployment and cleanup access.
Each disposable Worker needs a separate Access application and an exact-email allow policy.
Use two isolated model routes with distinct fixture reply markers and separate upstream instance state.

```mermaid
flowchart LR
    A[First owner] --> WA[First personal Worker]
    B[Second owner] --> WB[Second personal Worker]
    WA --> MA[First model service]
    WB --> MB[Second model service]
    A -. denied .-> WB
    B -. denied .-> WA
```

Each Worker accepts its owner and routes the same agent name to its own model service.

1. Prepare project artifacts and record the revision and artifact digests.
2. Provision separate temporary Workers. Verify each Access email rule and resource identity.
3. Sign in as each approved identity through the existing native client.
4. Create the same agent name on both services. Verify the expected distinct text and completion.
5. Try both cross-owner calls with the other application's credential. Check denial before model dispatch.
6. Check anonymous denial on both public services and on their enabled preview endpoints.
7. Destroy both agents and check both lists. Remove the Workers, policies, and owned fixture resources.
8. Read back the provider inventory. Confirm the absence of test resources and clear both local sessions.

Reuse the existing deployment types, authentication, and teardown paths.
Use the existing user guide or extend it if a documented step is missing.
Keep provider credentials and test account details out of the repository and logs.
Use the same application paths that operators use.

## Ordinary named Cloudflare deployment

Use the existing named host, publication authority, and workload commands.
The client performs the build. The registered host verifies and activates the result.
Use independent project scopes in the approved Cloudflare account.
Use the same workload name in both scopes and require distinct expected replies.

| Input | Required proof |
| --- | --- |
| Linux Python program | Deploy from source, fetch the response, repeat with the same identifier, and stop. |
| Plain JavaScript Worker | Use the pinned Wrangler selector. Fetch the exact response through the saved route. |
| JavaScript Worker with a separate WebAssembly module | Use the pinned Wrangler selector. Fetch a response that proves the module ran. |
| Rust Worker | Use the pinned Rust selector and lockfile. Fetch the exact response produced by the Rust program. |

Run `ewe_sandbox deploy --host <host> --name <name> .` from each source directory.
Use the matching `deploy fetch`, `list`, and `stop` commands.
Verify refusal before upload when the host does not support the format or the runtime requirements.
Verify that an unapproved replacement preserves the prior route and reply.
Verify empty saved lists, provider candidate lists, and authority staging after cleanup.
Connect each result to the existing operator guide and add the missing module example.

The existing Python receipt covers both independent projects.
The Worker receipts cover local builds and module digests, direct authority publication, and the paired ordinary deployment.
Record a new per-format receipt from a current revision where an existing receipt cannot identify the source selector and response.

## Cloudflare route readiness

Confirm the new route before selecting it and reporting ready.
After the authenticated publication call, the native authority checks the exact staged address.
The route check sends no provider credentials and follows no redirects.
Use the activation deadline and a bounded configured retry delay for the provider's initial propagation response.
Capture the provider response before selecting the rule that identifies a propagation failure.
Keep an application response with status 404 distinct from a provider route that is still propagating.
Use the existing candidate cleanup when the check fails or the caller cancels.
An expired replacement preserves the current ready workload and its route.
The existing operator command waits for a result within its deadline.

Verify these cases in the local provider fixture and repeat the ordinary client on the hosted provider.

1. The provider returns a temporary route error, then the authenticated check succeeds and the new route becomes ready.
2. A route never propagates. The deployment fails within its deadline and the current route continues serving.
3. A caller cancels while the check waits. The candidate is removed and the current route continues serving.
4. The application's own status 404 reaches the caller after the route becomes ready.
5. A check for one project does not change the other project's state.

## Follow-up records

| Item | Evidence still needed |
| --- | --- |
| [Native reconnect on Apple Silicon](https://github.com/ewe-studios/ewe_platform/issues/1684) | Repeat the reconnect test under the default thread schedule and verify its bounded wait. |
| [Persistent demo monitoring](https://github.com/ewe-studios/ewe_platform/issues/1482) | Verify a scheduled route probe detects an unavailable deployment. |
| [Google Cloud key creation](https://github.com/ewe-studios/ewe_platform/issues/1582) | Link the landed collection path and billed cleanup receipt to the issue. |
| [Specification 92 feature 08](../../specifications/92-sandbox-and-agent-rpc-closure/features/08-ai-agentrpc-rename-and-layering/feature.md) | Map test evidence to the catalog, manifest, turn stream, and rename acceptance checks. |
| [Workload and service stories](closure-checklist.md#workbench-records) | Story 01 lacks a goal. Stories 02 and 03 lack story and goal records. The closure checklist records the waiver. |

## Related records

- [Specification 83 feature 05](../../specifications/completed/83-agent-rpc-serving-system/features/05-worker-host-and-web-client/feature.md)
- [Specification 83 feature 06](../../specifications/completed/83-agent-rpc-serving-system/features/06-cloudflare/feature.md#approved-personal-deployment-acceptance-for-t5)
- [Ordinary named Cloudflare project deployment](https://github.com/ewe-studios/ewe_platform/issues/1784)
- [Cloudflare route readiness](https://github.com/ewe-studios/ewe_platform/issues/1881)
- [Secure client story](stories/01-secure-agent-calls/STORY.md)

## Verified Access workload authority

The owner approved the [issue 2167](https://github.com/ewe-studios/ewe_platform/issues/2167) handoff on December 13, 2026.
The Worker verifies the Access signature, time, issuer, and application audience.
The verified issuer and subject identify the project owner across assertion refreshes.
The installed project binding identifies the project. The request cannot choose it.
The private dispatch carries only the project and the derived identity needed to check ownership.

```mermaid
sequenceDiagram
    participant Client as Named host client
    participant Worker as Personal Worker
    participant Object as Workload Durable Object
    participant Prior as Previous workload object
    Client->>Worker: Send verified application assertion
    Worker->>Worker: Check assertion and configured owner
    Worker->>Object: Stage and activate with private authority
    Object->>Prior: Verify ownership before replacing a route
    Object-->>Client: Return the same owner-scoped receipt
```

The Worker removes caller-supplied private headers before it forwards an authenticated request.
Bearer projects keep their current checks. Personal projects continue to use their configured exact-email owner.
The receipt and active workload retain stable ownership for fetch, stop, and replacement cleanup.
The prior route stays selected when a different owner cannot authorize replacement.
Independent personal projects can deploy the same name.

Verify missing, invalid, and spoofed identity rejection before a package upload.
Verify that another owner cannot activate, fetch, replace, or clean up a receipt.
Check that a valid refreshed assertion can repeat activation.
Run the ordinary named Python deployment with two approved independent users when both are provisioned.
Verify distinct replies, cross-project refusal, and empty provider inventories after teardown.
Record local and hosted results separately and keep any sign-in step last.
