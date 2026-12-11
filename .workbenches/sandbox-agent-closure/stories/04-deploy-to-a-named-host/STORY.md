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
[Track implementation and verification](../../../../specifications/100-sandbox-hosts-and-deployment/progress.md).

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

[Goal](GOAL.md) · [Features and acceptance](../../../../specifications/100-sandbox-hosts-and-deployment/requirements.md)
