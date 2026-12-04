# Discovery 09: public interface support

## Owner decision

The platform supports REST web operations described by OpenAPI and operations through Protobuf and ConnectRPC. Author OpenAPI schemas and endpoints to match the web interface. Define each shared request and response message once in a `.proto` file. Buffa generates the Rust types with Serde JSON and binary Protobuf support.

The REST and ConnectRPC adapters decode their protocol messages into the same typed request and call the same typed core. The core returns one typed result or typed error. Each adapter maps that result or error into its protocol response. Do not create parallel Rust models or core logic.

OpenAPI schemas are authored to match the shared Protobuf message shapes. Do not assume automatic generation between OpenAPI and Protobuf. The two interfaces may expose different operation sets. Standard OpenID Connect operations keep their standard HTTP behavior.

## Evidence

The [interface contract research](06-interface-contracts.md) records the repository's OpenAPI and ConnectRPC generation examples and the current issuer HTTP surface.
