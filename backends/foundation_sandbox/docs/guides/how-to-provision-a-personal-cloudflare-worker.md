# Provision a personal Cloudflare Worker

Cloudflare Access checks the identity of each client that connects to the Worker.
One deployment has its own Durable Objects and container application.
A Durable Object holds the state for a sandbox or its index.

## Prepare the project

Build the project Worker with the personal Access entry point.
Use the multipart output from a Wrangler dry run and a prepared Linux AMD64 image in Docker Engine.
Find the Worker's module name in the build output.
Give the provider token permission to manage Workers, Containers, and Access applications in the selected account.
Keep the provider token in the environment as `CLOUDFLARE_API_TOKEN`.
Keep values for project Worker secret references in the environment.

Save the project plan to `deploy/cf/personal.toml` in the project root.
Use the classes and migrations from your Worker build.
This example uses the sandbox-only Worker with its index and container class.

```toml
project = "my-project"
account_id = "0123456789abcdef0123456789abcdef"
access_team = "my-team"
worker_upload = "build/worker-upload.bin"

[plan]
routes = []
secrets = []

[plan.worker]
name = "my-project"
main = "index.js"
compatibility_date = "2026-05-12"

[[plan.bindings]]
durable_object = { name = "SANDBOX", class_name = "SandboxDo" }

[[plan.bindings]]
durable_object = { name = "SANDBOX_INDEX", class_name = "SandboxIndexDo" }

[[plan.migrations]]
tag = "v1"
new_sqlite_classes = ["SandboxDo", "SandboxIndexDo"]
renamed_classes = []

[[plan.containers]]
class_name = "SandboxDo"
name = "my-project"
image = { local_image = "my-project-guest:prepared" }
max_instances = 10
instance_type = "lite"
```

The provisioner gives the Worker and container unique names.
It uses the account's `workers.dev` address and turns off preview addresses.
Use same-Worker Durable Objects for per-deployment storage.
The personal plan does not attach existing shared routes or storage.

## Create and use the control plane

Run from the project root.

```sh
ewe_sandbox create cloudflare --name alice
ewe_sandbox create --host alice --name web
ewe_sandbox list --host alice
ewe_sandbox stop --name web
```

The default command uses the control-plane token `SANDBOX_TOKEN`.
It makes no Cloudflare Access request.
Set `CLOUDFLARE_API_TOKEN` and `SANDBOX_TOKEN` before you run it.
The client saves the verified endpoint under the host name.
A second client can use the endpoint with `ewe_sandbox hosts add cloudflare --token-file PATH`.

Add `--with-cf-access` to protect the deployment with Cloudflare Access.

```sh
ewe_sandbox create cloudflare --name alice --with-cf-access --email alice@example.com
```

Complete the Access sign-in in the browser for that command.
The command waits 180 seconds for the sign-in by default.
Add `--login-timeout SECONDS` to change the wait. The value must be from 1 to 3600.
The email seeds the initial exact allow policy.
The identity key is `(control plane, email)`.
Repeat the command from the same project to reuse the recorded deployment.
Change who can connect in the Cloudflare Access dashboard.
Redeploy preserves the dashboard policy.

## Give another user access

Configure the Worker's scoped credential in the Cloudflare account.
Give it **Individual Access App Read** for this application and **Individual Access Policy Admin** for its managed policy.
Add it as the Worker secret `EWE_SANDBOX_GRANT_POLICY_TOKEN`.
Sign in as the owner on each client that can grant access.

```sh
ewe_sandbox cloudflare grant --host personal-test --email teammate@example.com
```

The command checks the registered Worker and its Access application before updating the application policy.
It keeps the existing allowed users and restrictions. Repeating the command for the same email leaves the policy unchanged.
Independent clients submit grants to one Durable Object for this policy.
The object records each pending grant, updates Cloudflare, and verifies the result before acknowledging it.

The invited user signs in from their device using the same Worker endpoint.

```sh
ewe_sandbox hosts add cloudflare personal-test --endpoint https://YOUR-WORKER.YOUR-SUBDOMAIN.workers.dev --with-cf-access
ewe_sandbox list --host personal-test
```

Select the invited email in the browser.
The command waits 180 seconds for the sign-in by default.
Add `--login-timeout SECONDS` to change the wait. The value must be from 1 to 3600.

## Register the Worker from another device

Use the registered name and the Worker's HTTPS address.
Without `--with-cf-access`, pass the control-plane token in a private file.

```sh
ewe_sandbox cloudflare add personal-test --endpoint https://YOUR-WORKER.YOUR-SUBDOMAIN.workers.dev --token-file ./control-token
ewe_sandbox list --host personal-test
```

With `--with-cf-access`, the command opens Cloudflare Access in your browser.

```sh
ewe_sandbox cloudflare add personal-test --endpoint https://YOUR-WORKER.YOUR-SUBDOMAIN.workers.dev --with-cf-access
ewe_sandbox cloudflare refresh --host personal-test
ewe_sandbox list --host personal-test
```

The client stores your private sign-in separately from the host record.
If the name matches several registrations, specify the owner and your signed-in email.

```sh
ewe_sandbox cloudflare refresh --host personal-test --owner owner@example.com --signed-in teammate@example.com
```

A failed renewal preserves the saved credential. If Access asks you to sign in again, repeat the registration command.

Two owners can both register a Worker named `lab` in one client registry.
Select the owner when you create, list, or stop sandboxes in that registry.

```sh
ewe_sandbox --host-owner alice@example.com create --host lab --name build
ewe_sandbox --host-owner bob@example.com create --host lab --name build
ewe_sandbox --host-owner alice@example.com list --host lab
ewe_sandbox --host-owner bob@example.com stop --host lab --name build
```

Add `--host-user EMAIL` if you have several sign-ins to one owner's Worker.

## Verify two personal agent Workers

Use a preview build with the agent route and a project plan that includes the agent bindings.
Use two identities approved for the Cloudflare account. Sign in as each owner in a separate browser profile.
On the operator machine, run the personal provisioning command for each email with a separate deployment name.
Use an isolated model service for each project. Configure the same model name and a distinct fixture reply in each.

Keep each short-lived Access session token in a separate private file.
Set the following inputs on the verification machine. The test reads each token from its file.

| Inputs | Value |
| --- | --- |
| `CF_PERSONAL_AGENT_A_URL` and `CF_PERSONAL_AGENT_B_URL` | The two confirmed HTTPS addresses. |
| `CF_PERSONAL_AGENT_A_EMAIL` and `CF_PERSONAL_AGENT_B_EMAIL` | The two approved owner emails. |
| `CF_PERSONAL_AGENT_A_TOKEN_FILE` and `CF_PERSONAL_AGENT_B_TOKEN_FILE` | The corresponding private credential files. |
| `CF_PERSONAL_AGENT_A_EXPECTED_TEXT` and `CF_PERSONAL_AGENT_B_EXPECTED_TEXT` | The two exact fixture replies. |
| `CF_PERSONAL_AGENT_MODEL` | The common fixture model name. |

Run the check from the repository root on the verification machine.

```sh
cargo test --locked -p foundation_ai_agentrpc --test mod \
  two_personal_workers_reject_cross_access_and_stream_distinct_replies -- --ignored
```

The check confirms the two Access applications and refuses anonymous and cross-owner calls.
Both deployments stream a distinct reply for the same instance name.
The check destroys both instances and confirms their removal.
Remove both disposable deployments and their Access applications from the approved provider account.
Verify that neither application or Worker remains. Remove the two local credential files.
