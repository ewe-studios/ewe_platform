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
Use the [operator guide](../../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-two-pinned-container-classes) to create, inspect and stop both sandboxes.
For each sandbox, record its identifier, the provider's image digest and the output of `cat /class-reply`.
Submit an unknown digest. Expect a typed root filesystem error and no additional container.

## Private service, issue 954

Use the [example program and Sandboxfile](../../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md).
The default service listens on port 8021. Keep the port private to the sandbox.
Use the two approved Access identities. Use each identity with its own client registry and project.
Use the fixture name `verified` in both projects. Change the response body in the second project to `cloudflare-project-b-python`.
Record each owner's reply. Send an anonymous list request and expect an unauthenticated result.
Verify that the first project's exact-email allow policy excludes the second owner.
The owner reports no code for the first project and completes sign-in to the second project. Cloudflare enforces email delivery.
The hosted check sends no signed cross-owner request. Use the local signed fixture to verify the Worker owner check.
The fixture supplies a valid assertion for a different subject in the same application.
Never save assertions or credential files in an acceptance record.

## Named workload formats, issue 1784

Use the same two approved identities and temporary projects.
Register each project under a distinct name in its client's registry.
Use a separate publication scope and a compatible Python container for each project.
Use the existing local Deployer for Worker publication. Keep provider credentials on the native client.
[Feature 05 publication plan](../../../../specifications/completed/100-sandbox-hosts-and-deployment/features/05-cloud-hosts/plan.md#personal-deployment-through-the-existing-control-plane)
Prepare and run the [four-format check](../../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-worker-to-project.md#check-the-four-source-formats-on-two-projects).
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
