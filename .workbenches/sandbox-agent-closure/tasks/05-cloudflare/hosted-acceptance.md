# Cloudflare hosted acceptance inputs

Use one temporary Worker from the accepted source revision. Record the revision and the Worker build hash.
Use unique Worker and application names. Record the resources that this run creates.
Use the existing account and the identities approved in [Task 05](task.md).

## Image classes, issue 952

Prepare the standard Alpine image and the Cloudflare Sandbox product image for Linux AMD64. Include the sandbox guest executable and the standard slave entry point in both images.
Put the text `primary-fixture` in `/class-reply` in the primary image.
Put the text `alternate-fixture` in the same file in the alternate image.
Record the two distinct registry manifest digests. Use each full digest reference in its container configuration and image variable.
Keep `SandboxDo` and add `AlternateSandboxDo` in the next migration. See the [Worker configuration](../../../../infrastructure/sandbox_worker/README.md#use-two-pinned-container-images).
Use the [operator guide](../../../../backends/foundation_sandbox/docs/guides/how-to-run-a-cloudflare-sandbox.md#check-two-pinned-container-classes) to create, inspect and stop both sandboxes.
For each sandbox, record its identifier, the provider's image digest and the output of `cat /class-reply`.
Submit an unknown digest. Expect a typed root filesystem error and no additional container.

## Private service, issue 954

Use the [example program and Sandboxfile](../../../../backends/foundation_sandbox/docs/guides/how-to-deploy-a-remote-workload.md).
The default service listens on port 8021. Keep the port private to the sandbox.
Use the two approved Access identities. Use each identity with its own client registry and project.
Use the fixture name `verified` in both projects. Change the response body in the second project to `cloudflare-project-b-python`.
Record each owner's own reply. Request the first workload without an identity and with the second identity. Expect the unauthenticated result and no service bytes.
If the Access application rejects the second identity at the edge, record that rejection.
To verify the owner check in the Worker, also use the local signed fixture. It supplies a valid assertion for a different subject in the same application.
Never save assertions or credential files in an acceptance record.

## Named workload formats, issue 1784

Use the same two approved identities and temporary projects.
Register each project under a distinct name in its client's registry.
Configure each project with a separate publication scope and a compatible Python container.
Prepare and run the [four-format check](../../../../backends/foundation_sandbox/docs/guides/how-to-deploy-worker-to-project.md#check-the-four-source-formats-on-two-projects).
The check uses the ordinary named command for Python, JavaScript, JavaScript with WebAssembly, and Rust.
Record the two distinct replies for each format and the second project's reply after the first workload stops.
Record both final workload lists and the provider readback for both publication scopes.

## Provider-dependent checks

| Issue | Input needed for a hosted test | Current boundary |
| --- | --- | --- |
| #953 | A terminal provider that can resize and retain a running command. | The stock Worker has no terminal provider. |
| #955 | A guest with the tape archive utility and an empty destination directory. | The library restores filesystem archives. The provider cannot save running processes. |
| #956 | A provider that blocks direct internet access and intercepts all outbound requests. | The stock Worker cannot enforce the outbound allow list. |
| #957 | A private R2 bucket binding and trusted host storage for backup records. | The library uses a bucket binding. The guest cannot mount the bucket as a filesystem. |

Stop the fixture sandboxes. Remove the resources recorded for this run, then check that they are absent.
Record each cleanup failure. Keep hosted acceptance open until the selected provider and identities are available.

## Personal control planes on 15 December 2026

The scoped account read verifies the Trinoxf Worker namespace and the ewestudios Access team.
The initial inventory has zero Workers, zero container applications, and two existing Access applications.
The two new Workers each use a separate Access application with one exact-email allow policy.
Their preview addresses stay disabled.

The temporary Workers use the approved fallback module from `71e98c34d`.
Its WebAssembly module digest is `12046c5cc88220f5f5b822762b1373639b02689362189bfec47225ee60fbd2f3`.
The prepared Wrangler upload digest is `34e3b9014bd9fe093b59c3fa76ebe729b75a793dcd2cfafeae743d5e642cc1e5`.
Master `b22af4aa4` has the same Worker dependency lock and the same Access and workload handlers.
The deployment uses one compatible Linux AMD64 Python runtime for each application.

At 10:43 Hong Kong time, both applications report one healthy placement.
Anonymous List calls to both protected addresses return Hypertext Transfer Protocol (HTTP) status 403.
The provider operator verifies both exact-email policies and hands both endpoints to the client operator for separate browser sign-in.
The client operator reports successful dynamic registration before the initial teardown.
The first teardown removes both Workers, their container applications and their Access applications.
It leaves both registry images in place. The two existing Access applications are outside the test scope.
At 11:00 Hong Kong time, both restored placements are healthy under their original endpoint names.
The restored Workers use new provider identities and new Access applications.
The operator verifies both exact-email policies, disabled previews and anonymous List status 403.
Both discovery requests return status 401 with a same-origin metadata address.
Both metadata requests return status 200. The client must still complete each owner's sign-in.
Enroll again in each isolated client registry to get a grant for the restored deployment.
The full four-format acceptance still requires configured Worker publication scopes.

[Access client steps](../../../../backends/foundation_sandbox/docs/guides/how-to-deploy-a-remote-workload.md#register-an-access-control-plane)
