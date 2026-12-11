# Deploy a versioned agent service preset

## Inputs and artifact identity

Use `agent_rpc` as the preset name and `ewe/agent-rpc:<version>` as the recipe base.
The initial candidate version is the `foundation_ai_agentrpc` package version `0.0.5`.
Resolve the saved host before selecting an artifact.
A version selects one exact catalog entry for the driver and target architecture.
Keep the recipe version, release tag, driver, architecture, location, and digest separate.
Reject an unavailable target or version before packaging or uploading input.

## Selection and deployment

Use one resolver for `deploy --preset agent_rpc` and the versioned `FROM` selector.
The Docker selection uses a pinned image from the project's registry.
The Firecracker selection uses the catalog guest disk and kernel for that architecture.
The Cloudflare selection uses the tested agent-enabled project modules and its compatible image.
Keep the existing agent Durable Object binding and migrations.
Resolve model credentials on the execution project's authorized service.
The client supplies configuration and a secret reference. It sends no model credential.

## Acceptance

Check that both commands select the same version and digest for each target.
Reject a missing version, different architecture, and changed digest before any upload.
Start the packaged service and verify a streamed response on each supported target.
Repeat the operation and check how the host reports the name, version, and endpoint.
Stop and verify cleanup. Keep public catalog publication separate from staged acceptance.

## Native startup and credential scope

Use the existing service manifest input in the project directory.
For the agent service, use `agent-serve.json`.
Use the packaged program with its `serve --manifest` arguments.

A registered host reports its usable drivers and guest architecture.
The client selects the exact installed release entry for that host.
The execution host checks the selected entry against its own verified catalog.
It rejects different platform metadata or an unavailable digest before upload.
The Firecracker installer verifies its preset disk and its matching release kernel.
The deployment engine uses the existing program stream and service readiness checks.

The request carries the declared secret reference names only.
The project authorizes each name and resolves its value on the execution host.
Resolve the declared references again before service activation.
Missing references must leave the current service available.
Do not place a resolved secret in the archive, status, or persistent service record.
Use the same startup operation for the fixture that declares no secret.

### Register another program

The version 5 catalog identifies a program file, an argument vector, and one service port.
The provider supplies the same immutable image or guest references as an agent preset.
The client selects a compatible host driver before upload.
The host verifies the selected row and the project file against the transfer request.
An ordinary program declares no credential destinations.

Use the existing Python identity service to check both selectors on Docker.
Request its identity before and after the second deployment.
Verify that both deployments use the same sandbox identifier.
