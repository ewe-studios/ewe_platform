# Provision a personal Cloudflare Worker

Cloudflare Access can check the identity of each client that connects to the Worker.
In token mode, the Worker checks a private token.
One deployment has its own Durable Objects and container application.
A Durable Object holds the state for a sandbox or its index.

## Prepare the project

On the operator machine, build the project Worker with the personal entry point.
Use a preview client and Worker that support the same current personal plane identity.
Use the multipart output from a Wrangler dry run and a prepared Linux AMD64 image in Docker Engine.
Find the Worker's module name in the build output.
Give the provider token permission to manage Workers, Containers, and Access applications in the selected account.
Keep the provider token in the environment as `CLOUDFLARE_API_TOKEN`.
Set `CLOUDFLARE_ACCOUNT_ID` to the selected account identifier.
Use `--account-id ID` to override it for one creation. A plan account, if present, must match.
Keep values for project Worker secret references in the environment.

Save the project plan to `deploy/cf/personal.toml` in the project root.
Use the classes and migrations from your Worker build.
This example uses the sandbox-only Worker with its index and container class.

```toml
project = "my-project"
access_team = "my-team"
worker_upload = "build/worker-upload.bin"

[plan]
routes = []
secrets = [{ name = "SANDBOX_TOKEN", source = "worker_secret" }]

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
ewe_sandbox create cloudflare --name dev --host work-dev --email alice@example.com
ewe_sandbox create --host work-dev --name web
ewe_sandbox list --host work-dev
ewe_sandbox stop --host work-dev --name web
```

Creation requires the owner email in both authentication modes.
The default command uses the control-plane token `SANDBOX_TOKEN`. It makes no Cloudflare Access request.
Use a distinct private token for each plane, including planes in separate accounts.
The command uses the value you supply. A different host alias or storage directory does not change that value.
Keep each token in its own private file for later registration.
Set `CLOUDFLARE_API_TOKEN` and `SANDBOX_TOKEN` before you run it.
The client saves the verified endpoint under the alias. If you omit `--host`, the alias is the plane name.
Use the saved alias for later operations. Only creation needs the owner email.

Add `--with-cf-access` to protect the deployment with Cloudflare Access.

```sh
ewe_sandbox create cloudflare --name dev --host work-dev --with-cf-access --email alice@example.com
```

Complete the Access sign-in in the browser for that command.
The command waits 180 seconds for the sign-in by default.
Add `--login-timeout SECONDS` to change the wait. The value must be from 1 to 3600.
The email seeds the initial exact allow policy.
The versioned identity contains the account identifier, normalized owner email, and plane name, in that order.
Update an existing protected Worker from its original project directory with the saved alias.

```sh
ewe_sandbox create cloudflare --host work-dev --with-cf-access
```

The operator verifies the saved owner registration before it changes provider resources.
The update keeps the current Access application and policy. It uses the saved session.
On 21 December 2026, both approved projects pass this command on Apple silicon macOS with preview revision `ebcc2d45f`.
The new versions keep the verified ownership, Worker tag, bindings, container image, and Access policy.
Both saved aliases pass List after the updates. The previous Worker versions remain readable.
A new plane still requires its name and owner email.
Access mode removes the token reference before it reads secrets.
For an Access-only plan with no other Worker secrets, use these entries in the existing `[plan]` section.

```toml
[plan]
routes = []
secrets = []
```

Both lists are required. If you omit either list, the command can report `deployment registry storage failed`.
Change who can connect in the Cloudflare Access dashboard.
Redeploy preserves the dashboard policy.

### Correct a permission error

Use the preview operator with the permission checks on the client machine.
Check the reported account, resource and operation. Keep any reported deployment identifier.
For an authentication failure, check the selected credential and account.
For a permission denial, ask the account administrator to grant access to the reported operation.
Do not grant token management access only to inspect permissions.
Keep the host registration and deployment records. Check the existing resources before retrying the same command.
If the operator reports an ownership mismatch, stop and verify the selected host.
Never delete a resource solely because its name matches.

The macOS checks on 16 December 2026 use simulated Cloudflare responses.
A denied container read stops deployment before any write. A later failure retains the known deployment identifier in the error.

### Wait for the first Access challenge

Use the Mac operator with the protected provisioning readiness check.
After Cloudflare confirms a fresh protected deployment, its public address can briefly return status 404.
The operator waits within the existing creation deadline for the verified Access challenge.
The browser opens after discovery confirms the exact resource and issuer.
If the deadline ends, the operator keeps the candidate and exits before it opens the browser.
Retry the same project command with its existing journal after the address is ready.
A permission denial still stops the attempt. Existing host registration uses its normal immediate discovery.

[Access readiness issue](https://github.com/ewe-studios/ewe_platform/issues/2751)

### Recover after a creation conflict

The client reserves the Worker name before it publishes an image or script.
If two independent clients request the same plane, only one can reserve the name.
The other client stops. It cannot replace the first client's Worker.

On the original client, repeat the same provisioning command with the original inputs.
Use the same account, owner, plane, Worker modules, and local guest image.
For a project deployment, retain the project records. For a direct deployment, retain the configured host registry.
The operator records confirmed identifiers before later provider changes.
The incomplete attempt stays separate from the last verified deployment.
Cloudflare Access must cover the selected Worker and its owner binding before the operator enables the protected address.
Complete sign-in on the original client so the operator can verify the owner registration.

If a provider reply is missing, check the reported operation in the selected account.
An unconfirmed step stops the retry before another provider change.
Ask the account administrator to identify the resource by its immutable identifier.
Keep the receipt and the existing resources during this check.
If a receipt write fails, the operator reports the confirmed identifier when the provider returned one.
Never remove a Worker or container application based on its name alone.
Use the [registration steps](../hosts/how-to-deploy-a-remote-workload.md) to connect another client to the verified deployment.

If the first deployment read fails after the bootstrap upload, keep the local upload receipt.
Run the same command again on the original client after the read becomes available.
The client verifies the saved Worker identity and the active deployment before it creates the Access application.
If the receipt identifies a version, that version must receive all traffic in the active deployment.
The bootstrap check leaves traffic and the disabled public and preview addresses unchanged.

The [macOS retry checks](../../../tests/deploy/preset_engine/provisioning_resume.rs) use simulated provider responses.
They cover a failed deployment read after upload and a later Access creation denial.
A retry with a different active version stops before Access creation.
A retry with the saved active version creates the Access application without another Worker upload.
A follow-up read failure leaves the application identifier available for retry.
The deployment remains incomplete until the client verifies the owner registration.

### Recover a failed container read

Use a build that includes `--confirm-container-prewrite-failure`.
On the original Mac client, keep the local journal and the original project, account, owner, and guest image.
Confirm from the original failure that the namespace read failed before the container creation request was sent.
An empty application list alone does not establish that fact.
If the system may have sent a creation request, keep the journal and ask the account administrator to investigate.

Repeat the original command with the exact physical application name shown in the pending operation.

```sh
ewe_sandbox create cloudflare --project-root "$PROJECT" --name "$PLANE" \
  --email "$OWNER" --with-cf-access \
  --confirm-container-prewrite-failure "$APPLICATION"
```

Use the same account selection and any original alias option.
The command verifies the local receipts, Worker deployment, image, and namespace before it creates the application.
An existing application or a conflicting record stops recovery.
The confirmation applies once. Use the original command without this option for later retries.
Complete sign-in on the original client. Successful verification prints the protected Worker address.
Keep the Worker, application, and local receipts. Recovery has no cleanup step.

The [command check](../../../tests/cli/entry.rs) verifies the confirmation argument.
The [provisioning check](../../../tests/deploy/preset_engine/provisioning_resume.rs) verifies that recovery requires the original Worker.
The [provider checks](../../../../cloudflare/deployment/tests/container_api.rs) use simulated Cloudflare responses.

The 19 December 2026 live macOS check confirms both container applications and registers both owners with separate clients.
The operator uses the single-use recovery confirmation once for each deployment in issue #2656.
The second deployment initially has no managed sign-in challenge, as issue #2660 records.
After the challenge appears, the operator repeats the original command for the second deployment without confirmation.
The second owner completes registration.

If the command confirms the container but cannot discover the managed sign-in challenge, keep the saved receipts.
On the original client, repeat the original command without the recovery confirmation after the challenge is available.
Complete sign-in as the original owner to finish registration.

See the [sandbox guide index](../README.md) for related deployment and verification guides.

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
Use a distinct local alias for every registered plane or sign-in in this client profile.
A failed renewal preserves the saved credential. If Access asks you to sign in again, repeat the registration command.

Two owners can register separate Workers with the same plane name.
Save each verified plane under a different alias.

```sh
ewe_sandbox list --host alice-lab
ewe_sandbox list --host bob-lab
ewe_sandbox stop --host bob-lab --name build
```

## Check personal Worker identity locally

Run the [local Access fixture](../../../../../infrastructure/sandbox_worker/test/access-workload.mjs) on the Mac with Node.js and Wrangler 4.170.0.
Use the built preview Worker module. The fixture uses synthetic sign-ins and does not deploy a Worker.
Two Workers with the same plane name return different verified account and owner fields.
A token for the other Access application fails. A Worker with no account binding fails before it returns an identity.
The fixture closes both local Workers and the invalid binding fixture when it finishes.

## Check personal agent owner authorization locally

On the Mac, build the preview Worker with both entry and agent features.
Set `EWE_WORKER_MODULE_DIR` to the built module directory.
Set `EWE_WRANGLER_BIN` to the pinned Wrangler executable.
Run the [local owner check](../../../../../infrastructure/sandbox_worker/test/personal-agent-owner.mjs) from the repository root.

```sh
node infrastructure/sandbox_worker/test/personal-agent-owner.mjs
```

The synthetic owner can read agent capabilities. The synthetic grantee receives status 401.
A valid sandbox bearer still reaches the token-mode agent route. An invalid bearer receives status 401.
The fixture stops both local Workers.
On 20 December 2026, the check passes on Apple silicon macOS with Wrangler 4.170.0.
See [issue #2737](https://github.com/ewe-studios/ewe_platform/issues/2737).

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

## Verify an agent session after a restart

Use the Mac with Node.js, the project version of Wrangler, and the local preview Worker build.
The [migration check](../../../../../infrastructure/sandbox_worker/test/agent_migration.mjs) uses synthetic credentials and a local Durable Object.
From `infrastructure/sandbox_worker`, run the following command. Set `EWE_WRANGLER_BIN` to the Wrangler JavaScript entry file.

```sh
node test/agent_migration.mjs build
```

The check sends an authenticated request to create an instance.
It uses the saved Structured Query Language (SQL) record from before the storage pair is present.
The authenticated owner sees the same session after the Worker binds the storage and after a second restart.
A different owner binding on the original object cannot read that session.
The original owner can still read the session when the verified binding returns.
The check removes its local storage and makes no changes to a Cloudflare account.

The check passed on Apple silicon with the local release Worker build and Wrangler 4.170.0.
