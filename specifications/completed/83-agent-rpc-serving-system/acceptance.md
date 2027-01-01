# Spec 83 acceptance

Review date is 20 December 2026. All nine features have evidence for their agreed scope.
The personal deployment proof combines a hosted owner check with a local authorization check.

## Glossary

WebAssembly is a portable binary format. In this specification, Workers run the portable agent service.
GGUF is the model file format used by the native server. Vault Transit encrypts data through a key service.
Connect, gRPC and gRPC-Web are remote procedure call protocols. The gRPC-Web protocol supports browser clients.

## Feature evidence

| Feature | Accepted evidence |
|---|---|
| [00 Worker readiness](features/00-foundation/feature.md) | The deployed Worker streams 16 frames from OpenRouter. The adjacent mock Worker also streams. [Provider stream](progress.md#feature-00-deployed-provider-stream) |
| [01 Model server](features/01-agent-rpc/feature.md) | A local model serves unary and streaming calls over Connect, gRPC and gRPC-Web on loopback. The native model path reads a GGUF model file. [Merged change](https://github.com/ewe-studios/ewe_platform/pull/126) |
| [02 WebAssembly streaming](features/02-wasm-async-streaming/feature.md) | Five lazy streaming checks pass. The deployed example streams through the generated service entry. [Merged change](https://github.com/ewe-studios/ewe_platform/pull/124) · [Deployed example](progress.md#feature-00-deployed-provider-stream) |
| [03 Agent service core](features/03-agent-rpc-core/feature.md) | The service, model catalog, instance registry and enrollment use one contract. Disconnect stops the active model turn. [Core receipt](progress.md#feature-03--agent-rpc-core) · [Cancellation](https://github.com/ewe-studios/ewe_platform/issues/1564) |
| [04 Native host and simulation](features/04-native-host-and-dst/feature.md) | Two runs compare matching traces for each of 32 seeds with the real registry. Native checks cover certificate enrollment, revocation and startup on private Unix and network listeners. [Simulation](progress.md#exact-master-simulation-for-feature-04) · [Native host](progress.md#exact-master-native-host-and-worker-archive-checks) |
| [05 Worker host and browser client](features/05-worker-host-and-web-client/feature.md) | A browser receives a token before the turn completes. Archive tests preserve prior entries on failed upload. The local Worker also verifies scoped storage migration and restart. [Browser](progress.md#verify-a-browser-turn-against-miniflare) · [Archive](progress.md#exact-master-native-host-and-worker-archive-checks) · [Migration](progress.md#master-index-migration-proof) |
| [06 Cloudflare host](features/06-cloudflare/feature.md) | Hosted Workers AI streams over Connect and gRPC-Web. The protected Worker also streams a model from the native container. Native checks verify both manifest listeners. Two hosted owner routes return distinct replies and preserve separate histories. [Workers AI](progress.md#feature-06-acceptance-receipts) · [Native ingress](progress.md#verify-native-authenticated-container-ingress) · [Listeners](progress.md#exact-master-native-host-and-worker-archive-checks) · [Hosted owner routes](progress.md#hosted-positive-agent-check-on-20-december-2026) · [Local authorization](progress.md#personal-agent-owner-authorization-on-20-december-2026) |
| [07 Pluggable server](features/07-pluggable-agent-rpc/feature.md) | The shared model server lands in the existing repository. The feature requires the landing task. [Merged change](https://github.com/ewe-studios/ewe_platform/pull/126) |
| [08 Key protection](features/08-key-protection-at-rest/feature.md) | Native tests verify migration, restart, key rotation and redaction. The browser test checks WebCrypto. The provider test uses Vault Transit in a real container. [Key receipt](progress.md#feature-08-evidence-review) · [Rotation](progress.md#2026-12-08-native-signing-key-rotation) |

## Personal deployment boundary

The hosted run authenticates each exact-email owner to their own Worker. Both use the same agent name.
The first owner receives two replies. The second receives one. Each turn has one completion.
Both agents stop, and both lists are empty. Provider readback verifies cleanup and preserves the original projects.
Both disposable origins reject requests without Access credentials.

The local fixture checks cross-owner dispatch denial with a verified synthetic grantee.
It also checks valid and invalid bearer credentials. The owner excludes cross-owner sign-ins from the hosted run.
[Hosted receipt](progress.md#hosted-positive-agent-check-on-20-december-2026) · [Local fixture](progress.md#personal-agent-owner-authorization-on-20-december-2026) · [Operator guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-verify-paired-personal-agent-workers.md)

## Follow-up scope

[Spec 92](../../92-sandbox-and-agent-rpc-closure/requirements.md) owns unified delivery platform checks.
[Spec 100](../100-sandbox-hosts-and-deployment/requirements.md) owns general sandbox host registration and operation history.
Initial propagation of a named sandbox route remains open in [#1881](https://github.com/ewe-studios/ewe_platform/issues/1881).
The Google remote key client regression [#2362](https://github.com/ewe-studios/ewe_platform/issues/2362) has separate provider verification.
The released sandbox package and new package candidates have their own release receipts.
