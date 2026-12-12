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

## Proposed persistent demo safeguards

Implementation needs owner approval. This proposal changes no public service.

The public root and probe return HTTP 404 with Cloudflare error 1042.
Authenticated account queries confirm the script is absent.
An account audit log query returns a permissions error.
The earlier incident left the script present and the route disabled.

The preview script can accept the persistent Worker name.
A local command stub proves that a failed deployment still calls delete for that name.
The explicit persistent destroy task also deletes that script.
The account evidence does not identify which action removed the script.

1. Reject the persistent name in the preview script before authentication, build checks, or cleanup.
2. Keep the explicit destroy task for owners who intend to remove the persistent demo.
3. Use a local command stub to confirm the persistent name causes no Wrangler call.
4. Confirm that a different preview name still enters the worker-scoped cleanup path on deployment failure.
5. For the monitoring follow-up, make a daily bounded request to `/api/probe` without provider credentials.
6. Require status 200 and the expected probe JSON. Record one failure issue and reuse it for later failures.
7. Prove both outcomes with local fixtures before enabling the scheduled run. No scheduled run restores the Worker.

[Persistent demo incident](https://github.com/ewe-studios/ewe_platform/issues/1482) · [Cloudflare route settings](https://developers.cloudflare.com/workers/configuration/routing/workers-dev/)

## Follow-up records

| Item | Evidence still needed |
| --- | --- |
| [Native reconnect on Apple Silicon](https://github.com/ewe-studios/ewe_platform/issues/1684) | Repeat the reconnect test under the default thread schedule and verify its bounded wait. |
| [Persistent demo monitoring](https://github.com/ewe-studios/ewe_platform/issues/1482) | Verify a scheduled route probe detects an unavailable deployment. |
| [Google Cloud key creation](https://github.com/ewe-studios/ewe_platform/issues/1582) | Link the landed collection path and billed cleanup receipt to the issue. |
| [Specification 92 feature 08](../../specifications/92-sandbox-and-agent-rpc-closure/features/08-ai-agentrpc-rename-and-layering/feature.md) | Map test evidence to the catalog, manifest, turn stream, and rename acceptance checks. |
| [Workload and service stories](closure-checklist.md#workbench-records) | Story 01 lacks a goal. Stories 02 and 03 lack story and goal records. The closure checklist records the waiver. |

## Related records

- [Specification 83 feature 05](../../specifications/83-agent-rpc-serving-system/features/05-worker-host-and-web-client/feature.md)
- [Specification 83 feature 06](../../specifications/83-agent-rpc-serving-system/features/06-cloudflare/feature.md#approved-personal-deployment-acceptance-for-t5)
- [Ordinary named Cloudflare project deployment](https://github.com/ewe-studios/ewe_platform/issues/1784)
- [Cloudflare route readiness](https://github.com/ewe-studios/ewe_platform/issues/1881)
- [Secure client story](stories/01-secure-agent-calls/STORY.md)
