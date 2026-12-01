# Discovery 06: interface contracts

## Purpose

The issuer exposes HTTP operations and may expose ConnectRPC operations. This page records local generation examples and options for the owner. It does not select a source or add launch gates.

## Glossary

| Term | Meaning |
| --- | --- |
| OpenAPI Specification (OpenAPI) | A format that describes HTTP operations and data. |
| Protocol Buffers (Protobuf) | A format for defining messages and services. |
| ConnectRPC | A remote procedure call protocol that uses Protobuf service definitions. |
| HTTP | Hypertext Transfer Protocol, used for web requests and responses. |

## Current issuer surface

`foundation_auth` currently exposes an HTTP issuer. `IdpServer` registers discovery, key-set, authorize, token, UserInfo, introspection, device authorization, callback, registration, recovery, and multi-factor authentication routes. See [route registration](../../../backends/foundation_auth/src/server/idp_server.rs#L166-L190).

The server receives its SQL store, key-value cache, and host context through `HandlerStorage`. See [HandlerStorage](../../../backends/foundation_auth/src/server/storage.rs#L889-L920).

The crate exports cross-platform clients for discovery, upstream identity, UserInfo, and token introspection. See [crate exports](../../../backends/foundation_auth/src/lib.rs#L67-L95). These client helpers do not show ConnectRPC service generation.

## Local generation examples

### OpenAPI

`foundation_openapi` provides a pipeline for generating typed Rust artifacts from OpenAPI inputs. Its pipeline records source path, version pins, selection, and overlays. It separates a read-only freshness check from an explicit write operation. See [pipeline source](../../../backends/foundation_openapi/src/pipeline.rs), [unified generator](../../../backends/foundation_openapi/src/unified/generator.rs), [generated type tests](../../../backends/foundation_openapi/tests/generated_types.rs), and [pipeline tests](../../../backends/foundation_openapi/tests/pipeline.rs).

This is evidence that OpenAPI can describe HTTP operations and generate typed artifacts in this repository. The inspected code does not show generation of Protobuf service definitions from OpenAPI.

### ConnectRPC

`foundation_connectrpc` documents three service definition modes: Protobuf with a build script, a Protobuf compiler plugin, and a Rust code-first macro. These modes produce procedure paths, service traits, registration functions, and typed clients. See the [generation guide](../../../backends/foundation_connectrpc/README.md#code-generation).

The crate build script compiles a Protobuf file, reads its service descriptor, and writes generated code into `OUT_DIR`. See [build script](../../../backends/foundation_connectrpc/build.rs#L1-L33) and [service generation](../../../backends/foundation_connectrpc/build.rs#L88-L120).

This is evidence that Protobuf can define ConnectRPC services in this repository. The inspected code does not show generation of OpenAPI descriptions from those services.

## Options for the owner

The canonical source remains undecided. The following are options to assess, not requirements:

| Option | What local evidence supports it | Question to resolve |
| --- | --- | --- |
| OpenAPI as source | The OpenAPI pipeline generates typed Rust artifacts and directly describes HTTP operations. | How should ConnectRPC services and standard OIDC redirects map from OpenAPI? |
| Protobuf as source | ConnectRPC generation produces typed clients and service registration from Protobuf. | How should OpenAPI descriptions and standard OIDC HTTP routes map from Protobuf? |
| Separate HTTP and RPC descriptions | Both existing generators can own their respective wire formats. | What review or tooling will keep operation meaning and data shapes aligned? |

The owner can also decide that some operations belong only to HTTP and others may use both surfaces. Standard OIDC redirects, discovery, token exchange, UserInfo, and key publication remain HTTP behavior.

If the owner selects generated contracts, useful design questions include which artifacts to check in, how to review generated diffs, and how to detect stale outputs. These are options for the feature plan; this page adds no required generation or continuous integration (CI) rule.

## Shared behavior

Whichever option the owner selects, both surfaces should call the same issuer rules and storage operations. This avoids separate identity, proof, session, or authorization behavior.

```mermaid
flowchart LR
    Decision[Owner selects contract approach] --> HTTP[HTTP and OpenAPI surface]
    Decision --> RPC[Protobuf and ConnectRPC surface]
    HTTP --> Rules[Shared issuer rules]
    RPC --> Rules
    Rules --> Store[(Injected SQL and key-value storage)]
```

The diagram shows the two possible client surfaces using shared issuer behavior.

## Historical evidence

The earlier research records the original unresolved canonical-source question. Keep it as historical evidence alongside the concrete local examples above.

- [Earlier API contract research](../research.md#api-contract-and-code-generation-research)
- [Research status](../progress.md)
- [Discovery 01 launch scope](01-launch-scope.md)
