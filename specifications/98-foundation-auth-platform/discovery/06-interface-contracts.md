# Discovery 06: interface contracts

## Purpose

The platform supports web operations described by OpenAPI and operations exposed through Protocol Buffers (Protobuf) and ConnectRPC. This page separates those public interfaces from internal authoring and generation choices. It does not select a canonical source or add launch gates.

## Glossary

| Term | Meaning |
| --- | --- |
| OpenAPI Specification (OpenAPI) | A format that describes HTTP operations and data. |
| Protobuf | A format for defining messages and services. |
| ConnectRPC | A remote procedure call protocol that uses Protobuf service definitions. |
| HTTP | Hypertext Transfer Protocol, used for web requests and responses. |

## Current issuer surface

`foundation_auth` currently exposes an HTTP issuer. `IdpServer` registers discovery, key-set, authorize, token, UserInfo, introspection, device authorization, callback, registration, recovery, and multi-factor authentication routes. See [route registration](../../../backends/foundation_auth/src/server/idp_server.rs#L166-L190).

The server receives its SQL store, key-value cache, and host context through `HandlerStorage`. See [HandlerStorage](../../../backends/foundation_auth/src/server/storage.rs#L889-L920).

The crate exports cross-platform clients for discovery, upstream identity, UserInfo, and token introspection. See [crate exports](../../../backends/foundation_auth/src/lib.rs#L67-L95). These client helpers do not show ConnectRPC service generation.

## Public interface support

The public platform supports both of these interface forms:

- Web operations have OpenAPI descriptions. OpenAPI is the public description of the web interface.
- ConnectRPC operations use Protobuf service definitions and the ConnectRPC protocol.

The exact operations exposed by each interface remain to be specified. The interfaces do not need identical route coverage. A web operation may remain HTTP-only, and a ConnectRPC operation may have no matching web operation.

Standard OIDC discovery, redirects, authorization, token exchange, UserInfo, introspection, device authorization, callbacks, and key publication keep their standard HTTP behavior. Adding ConnectRPC support does not change or replace those endpoints.

## Internal authoring and generation examples

Public support for both interfaces does not select how the repository authors or generates their descriptions. The following are local implementation examples, not a decision about the canonical source.

### OpenAPI

`foundation_openapi` provides a pipeline for generating typed Rust artifacts from OpenAPI inputs. Its pipeline records source path, version pins, selection, and overlays. It separates a read-only freshness check from an explicit write operation. See [pipeline source](../../../backends/foundation_openapi/src/pipeline.rs), [unified generator](../../../backends/foundation_openapi/src/unified/generator.rs), [generated type tests](../../../backends/foundation_openapi/tests/generated_types.rs), and [pipeline tests](../../../backends/foundation_openapi/tests/pipeline.rs).

This is evidence that OpenAPI can describe HTTP operations and generate typed artifacts in this repository. The inspected code does not show generation of Protobuf service definitions from OpenAPI.

### ConnectRPC

`foundation_connectrpc` documents three service definition modes: Protobuf with a build script, a Protobuf compiler plugin, and a Rust code-first macro. These modes produce procedure paths, service traits, registration functions, and typed clients. See the [generation guide](../../../backends/foundation_connectrpc/README.md#code-generation).

The crate build script compiles a Protobuf file, reads its service descriptor, and writes generated code into `OUT_DIR`. See [build script](../../../backends/foundation_connectrpc/build.rs#L1-L33) and [service generation](../../../backends/foundation_connectrpc/build.rs#L88-L120).

This is evidence that Protobuf can define ConnectRPC services in this repository. The inspected code does not show generation of OpenAPI descriptions from those services.

## Internal authoring options

The canonical source remains undecided. These are internal authoring options. Each can support the public interfaces above, but none is selected:

| Option | What local evidence supports it | Question to resolve |
| --- | --- | --- |
| OpenAPI as internal source | The OpenAPI pipeline generates typed Rust artifacts and directly describes HTTP operations. | What internal representation or hand-maintained Protobuf definitions will support ConnectRPC? |
| Protobuf as internal source | ConnectRPC generation produces typed clients and service registration from Protobuf. | What internal representation or hand-maintained OpenAPI descriptions will support web operations? |
| Separate internal descriptions | Both existing generators can own their respective wire formats. | What review or tooling will keep shared operation meaning and data shapes aligned? |

The owner can select which operations appear on each public interface. Supporting both interfaces does not require duplicating every operation. Decisions about generated artifacts, checked-in output, and stale-output checks belong in a later feature plan. This page adds no required generation or continuous integration rule.

## Shared behavior

Where both interfaces expose the same operation, they should call the same issuer rules and storage operations. This keeps identity, proof, session, and authorization behavior consistent.

```mermaid
flowchart LR
    Public[Public interface support] --> HTTP[Web operations described by OpenAPI]
    Public --> RPC[Operations exposed through Protobuf and ConnectRPC]
    HTTP --> Rules[Shared issuer rules where operations overlap]
    RPC --> Rules
    Rules --> Store[(Injected SQL and key-value storage)]
```

The diagram shows two supported public interfaces and shared behavior where operations overlap.

## Historical evidence

The earlier research records the original unresolved canonical-source question. Keep it as historical evidence alongside the concrete local examples above.

- [Earlier API contract research](../research.md#api-contract-and-code-generation-research)
- [Research status](../progress.md)
- [Discovery 01 launch scope](01-launch-scope.md)
