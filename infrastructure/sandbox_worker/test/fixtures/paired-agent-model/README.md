# Disposable model routes for the paired personal agent proof

See the [paired personal agents guide](../../../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-verify-paired-personal-agent-workers.md) for the owner checks.

Each [model Worker](worker.mjs) serves a fixed reply at `POST /v1/chat/completions`.
It accepts only the `pair-fixture` model, its own bearer credential, and its expected synthetic prompt history.
It makes no external request and uses no model inference or persistent storage.

## Test the two routes locally

On the Mac, set `EWE_WRANGLER_BIN` to the pinned Wrangler entry point.
Run the check from the repository root.

```sh
node infrastructure/sandbox_worker/test/paired-agent-model.mjs
```

The first fixture returns `first fixture reply`. The second returns `second fixture reply`.
The check verifies the two streamed text parts, one terminal marker, rejected credentials, and the input limit.
It accepts the first owner's follow-up only after it verifies the prior user prompt and the prior reply.
It rejects either owner's prompt on the other fixture and leaves the request contents out of the logs.
It stops both local Workers.
The check and both offline packages pass on Apple silicon macOS with Wrangler 4.170.0.

## Prepare two isolated hosted fixtures

Use the approved Cloudflare account. Review the positive-only agent runner and the teardown steps before provisioning.
Use two new script names. Verify that neither name already exists in the account.
Set one model origin per project. The address uses the Worker origin without a path.

Each disposable Worker uses the following configuration. Replace the name and marker for its own scope.

```toml
name = "approved-disposable-model-a"
main = "worker.mjs"
compatibility_date = "2026-05-12"
workers_dev = true
preview_urls = false

[vars]
PAIR_MODEL_SIDE = "a"
PAIR_MODEL_REPLY = "first fixture reply"
PAIR_MODEL_REQUEST_MAX_BYTES = "16384"
```

The input limit is in bytes. This example uses the same 16 KiB limit as the hosted AgentRPC test.
Use `PAIR_MODEL_SIDE = "b"` and `second fixture reply` for the other Worker.
Use a different 32-byte random key for each fixture. Encode the key as 64 lower-case hexadecimal characters.
Supply `PAIR_MODEL_KEY` in a private JavaScript Object Notation (JSON) secrets file for the corresponding Wrangler deploy.
Use `--secrets-file` to include the credential in the first deployed version.
Keep the key out of the Worker modules, Wrangler configuration, terminal output, and test reports.
Use the same fixture key in its matching personal project's `PAIR_MODEL_KEY` secret.
The other project uses only its own fixture key.
See the [Cloudflare secret instructions](https://developers.cloudflare.com/workers/configuration/secrets/).

Record the exact account, script identifier, original tag, active version, and HTTPS origin after each successful deployment.
Verify the matching receipt before updating or removing a test resource.
Keep the existing owner projects and scopes.

## Teardown and readback

1. Destroy the agent instances created by the proof. Verify both agent lists are empty.
2. Read both agent fixture receipts. Compare the Worker tags, versions, namespace identifiers, container application identifiers, and new image tags.
3. Stop and remove only the recorded test container applications by identifier. Confirm that each is absent.
4. Remove the two newly created agent Workers. Confirm their identifiers are absent before removing their Access applications.
5. Remove only the recorded test Access applications by identifier. Keep both existing owner projects and their Access applications.
6. Verify the two model Worker identities. Remove just those two scripts with `wrangler delete <verified-script-name>`.
7. Remove only image tags created for these fixtures. Keep any reused image or tag.
8. Verify all four scripts, test applications, private namespaces, and new image tags are absent.
9. Remove the disposable secret files and registries.

Do not force deletion or delete a resource whose ownership or previous write is unconfirmed.
The model Workers do not create databases, buckets, container images, or Access applications.

[Worker removal](https://developers.cloudflare.com/workers/wrangler/commands/workers/#delete) · [Container application removal](https://developers.cloudflare.com/api/containers/applications/methods/delete/) · [Access application removal](https://developers.cloudflare.com/api/zero-trust/access/applications/methods/delete/) · [Namespace readback](https://developers.cloudflare.com/api/durable-objects/namespaces/methods/list/) · [Image tag removal](https://developers.cloudflare.com/containers/guides/image-management/#registry-limits)
