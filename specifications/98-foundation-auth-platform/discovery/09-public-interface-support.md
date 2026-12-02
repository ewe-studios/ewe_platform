# Discovery 09: public interface support

## Owner decision

The platform supports both web operations described by OpenAPI and operations through Protobuf and ConnectRPC. The two interfaces can expose different operation sets. Standard OpenID Connect operations keep their standard HTTP behavior.

For each request or response message shared by the interfaces, use one shared message definition. The same Rust struct supports JSON and Protobuf serialization and deserialization. Define the message through Protobuf where needed to provide that support. Do not create parallel request or response structs for each wire format.

OpenAPI documents web operations. It does not define a second copy of shared request or response messages. The exact operations exposed by each interface remain a feature-planning choice.

## Evidence

The [interface contract research](06-interface-contracts.md) records the repository's OpenAPI and ConnectRPC generation examples and the current issuer HTTP surface.
