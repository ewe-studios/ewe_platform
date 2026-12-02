# Discovery 06: interface contracts

## Purpose

The platform supports web operations described by OpenAPI and operations through Protocol Buffers (Protobuf) and ConnectRPC. This page records the shared message contract. It does not decide how each message is authored.

## Glossary

| Term | Meaning |
| --- | --- |
| OpenAPI Specification (OpenAPI) | A format that describes HTTP operations and data. |
| Protobuf | A format for defining messages and services. |
| ConnectRPC | A remote procedure call protocol that uses Protobuf service definitions. |
| HTTP | Hypertext Transfer Protocol, used for web requests and responses. |

## Public interface support

The platform supports web operations described by OpenAPI and ConnectRPC operations defined with Protobuf. The exact operation set may differ between interfaces. This does not require every web operation to have a ConnectRPC method or every ConnectRPC method to have a web operation.

For each shared request or response message, define one message type. The same Rust struct supports serialization and deserialization as JSON and Protobuf. Do not define parallel Rust structs for the two wire formats.

Use Protobuf definitions where needed to provide the Protobuf implementation for the shared message type. OpenAPI documents the web operations. It does not create a second definition of request and response data.

Standard OpenID Connect (OIDC) discovery, redirects, authorization, token exchange, UserInfo, introspection, device authorization, callbacks, and key publication keep their standard HTTP behavior. ConnectRPC does not replace or change those operations.

Where both interfaces expose the same operation, they use the same issuer rules and storage operations. This keeps identity, proof, session, and authorization behavior consistent.

## Local implementation evidence

`foundation_openapi` provides a pipeline for generating typed Rust artifacts from OpenAPI inputs. Its pipeline records source path, version pins, selection, and overlays. It separates a read-only freshness check from an explicit write operation. See [pipeline source](../../../backends/foundation_openapi/src/pipeline.rs), [unified generator](../../../backends/foundation_openapi/src/unified/generator.rs), [generated type tests](../../../backends/foundation_openapi/tests/generated_types.rs), and [pipeline tests](../../../backends/foundation_openapi/tests/pipeline.rs).

`foundation_connectrpc` documents Protobuf build generation, a Protobuf compiler plugin, and a Rust code-first macro. Generated outputs include procedure paths, service traits, registration functions, and typed clients. Its build script enables Buffa JSON support with `.generate_json(true)`. The crate enables Buffa's `json` feature. See [build configuration](../../../backends/foundation_connectrpc/build.rs#L24-L31) and [dependency features](../../../backends/foundation_connectrpc/Cargo.toml#L23).

The existing `JsonCodec` serializes and deserializes any Serde-compatible message. The `ProtoCodec` serializes and deserializes a Buffa `Message`. Buffa-generated messages carry Serde implementations for canonical Protobuf JSON. Thus, one generated message type can use both codecs. See [JSON codec](../../../backends/foundation_connectrpc/src/shared/codec/json.rs#L1-L18) and [Protobuf codec](../../../backends/foundation_connectrpc/src/shared/codec/proto.rs#L1-L39).

These crates provide relevant generation examples. The ConnectRPC crate already shows one Buffa-generated message type with JSON and binary Protobuf codecs. The feature plan can use this pattern for shared request and response types while OpenAPI documents web operations.

### Durable Streams example

The Durable Streams schema declares the Create operation and its request.
Buffa generates one Rust `CreateRequest` with Serde serialization, Serde deserialization, and a `buffa::Message` implementation.
The generated JSON mapping writes `ttl_ms` as `ttlMs` and represents the unsigned 64-bit integer as a decimal string.
The service generator selects both codecs for the same request and response types.
The handler takes one `Request<pb::CreateRequest>`.
[Message definition](../../../backends/foundation_connectrpc/proto/ewe/durable/v1/durable.proto#L41) · [Codec selection](../../../backends/foundation_connectrpc/src/shared/codec/procedure.rs#L210) · [Service generator](../../../backends/foundation_connectrpc_codegen/src/generator.rs#L353) · [Handler](../../../backends/foundation_connectrpc/src/shared/durable/mod.rs#L136)

The existing Durable Streams wire test uses the generated client with its default binary encoding.
The separate codec tests exercise both formats with a handwritten message.
This source review confirms the generated type and its wiring. It adds no runtime test result.
[Service test](../../../backends/foundation_connectrpc/tests/durable_stream_service_tests.rs#L112) · [Codec tests](../../../backends/foundation_connectrpc/tests/codec_tests.rs#L15)

## Current issuer surface

`foundation_auth` currently exposes an HTTP issuer. `IdpServer` registers discovery, key-set, authorize, token, UserInfo, introspection, device authorization, callback, registration, recovery, and multi-factor authentication routes. See [route registration](../../../backends/foundation_auth/src/server/idp_server.rs#L166-L190).

The server receives its SQL store, key-value cache, and host context through `HandlerStorage`. See [HandlerStorage](../../../backends/foundation_auth/src/server/storage.rs#L889-L920).

The crate exports cross-platform clients for discovery, upstream identity, UserInfo, and token introspection. See [crate exports](../../../backends/foundation_auth/src/lib.rs#L67-L95). These client helpers do not show ConnectRPC service generation.

## Historical evidence

The [earlier research](../research.md#api-contract-and-code-generation-research) records the initial open canonical-source question. The owner has since confirmed both public interfaces and one shared definition for request and response messages. The implementation mechanism remains for the feature plan.

- [Research status](../progress.md)
- [Discovery 09: public interface support](09-public-interface-support.md)
