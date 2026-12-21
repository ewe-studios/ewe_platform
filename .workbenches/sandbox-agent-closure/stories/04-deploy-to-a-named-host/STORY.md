# Deploy a program from a client

## Story

My client holds the project, guest disk, and kernel. The deployment command transfers the files that the host needs.
I register Dark Tower once. I deploy my Python service there from its project directory.
I create a second sandbox for builds. I can address either sandbox by name after restarting the client.
When I travel, I can still reach both through my paired device identity.

## Examples from the discussion

- “ewe_sandbox create --host darktower --name build”
- “i think --host should be optional”
- “if they do then user must supply --host to scope it”
- “cloudflare is just another host and not a special subcommand”
- “agent-rpc is just a deployment agent_sandbox comes with”

## Delivery

The owner approves implementation of this story on December 9, 2026.
The assigned worker owns all seven features in specification 100.
[Track implementation and verification](../../../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md).

## Cloudflare and agent service decisions

The owner selects one Cloudflare project plan with named standard Alpine and Cloudflare Sandbox product images.
Generate Wrangler configuration when required. Preserve the project bindings and migrations for both variants.
The Rust crate supplies the service executable in the versioned `agent_rpc` preset.
The preset uses the ordinary deployment command.

The sandbox crate owns the reusable Cloudflare container and index objects.
The agent crate owns the Worker agent object and its state.
The sandbox Worker assembles the objects and keeps the deployed class names and migration history.
Verify the sandbox-only Python service and the separate agent-enabled Worker stream.

## Verified Worker configurations

The sandbox-only build links no agent crate.
The local Worker starts the Linux AMD64 Python container and lists it.
The Python service answers inside the container. The command streams that answer through the Worker.
The separate agent-enabled Worker streams an authenticated reply from the test model.
The migration fixture reads the saved state and streams a reply after migration.

## Activities

Install the operator, register a control plane, select a driver, deploy an artifact, and reach the service.
If two known hosts own the same sandbox name, select the host before executing a command.

## Cloudflare owner identity

When I create a Cloudflare control plane, I provide its owner email in token or Access mode.
Access is optional. If I select it, creation verifies that the signed-in email matches the owner email.
The identity key uses the versioned, length-prefixed fields `(Cloudflare account identifier, normalized owner email, control-plane name)` in that order.
The account defaults to `CLOUDFLARE_ACCOUNT_ID`. I can override it with `--account-id` for this command only.
Registration and deployment check available permissions without requiring wider token access.
When the provider denies an operation, I can identify the failed step and how to correct it.
The account can hold my `dev` and `prod` planes, each with separate state and credentials.
Another owner can also have a `dev` plane in that account.
I can also own `dev` in another account without sharing state or credentials.
When another client registers an existing plane, it reads the owner binding from that plane.
Later commands use the saved local host alias. They do not ask for the owner email again.
An invitation lets another person use a grant. It does not change the control-plane owner.
My saved alias selects a verified current identity. An alias alone cannot discover a plane.
The client rejects incomplete and obsolete keys even after sign-in. It leaves existing data untouched.
It never searches old storage or converts an earlier registration.

## Deployment storage isolation

The client and control plane use the same provider contract with separate data stores.
Each store pairs one repository and virtual filesystem for the verified deployment identity.
Alice and Bob can both use `dev` and `web/config.toml` without sharing data.
Alice can also use `dev` in another account without sharing data.
After restart, each side opens its existing store through the saved verified identity.
An unresolved identity fails before a store reads or writes data.
Each host type's manager chooses staging or streaming and owns its operation order, recovery, and cleanup.
The generic pairing contract does not impose one workflow on every host.
Project streaming acceptance checks bounded chunks for selected streaming adapters.
It does not claim that every adapter streams.
Both services use the verified personal control-plane key. Each service keeps its own records and files.
They do not share data by using the same abstraction.
The generic contract lives in backend-neutral `foundation_storage`.
Each service adapts existing database and filesystem capabilities to that contract.
The adapters reuse `foundation_vfs` traits without requiring a concrete backend in the core.

[Deployment storage plan](../../../../specifications/completed/100-sandbox-hosts-and-deployment/deployment-storage.md)

[Goal](GOAL.md) · [Features and acceptance](../../../../specifications/completed/100-sandbox-hosts-and-deployment/requirements.md)
