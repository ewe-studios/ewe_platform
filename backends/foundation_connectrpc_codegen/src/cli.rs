//! Protoc plugin command-line runner for `ConnectRPC` code generation.

use std::io::{Read, Write};

use prost::Message;

/// Read a `CodeGeneratorRequest` from standard input and write a `CodeGeneratorResponse` to standard output.
///
/// # Errors
///
/// Returns an error if reading standard input, decoding the protobuf request,
/// encoding the protobuf response, or writing standard output fails.
pub fn run_main() -> Result<(), Box<dyn std::error::Error>> {
    let mut buf = Vec::new();
    std::io::stdin().read_to_end(&mut buf)?;
    let request = prost_types::compiler::CodeGeneratorRequest::decode(buf.as_slice())?;

    let code = crate::generate_services(&request.proto_file);

    let response = prost_types::compiler::CodeGeneratorResponse {
        file: vec![prost_types::compiler::code_generator_response::File {
            name: Some("_connectrpc.rs".to_string()),
            content: Some(code),
            ..Default::default()
        }],
        ..Default::default()
    };

    let mut out = Vec::new();
    response.encode(&mut out)?;
    std::io::stdout().write_all(&out)?;

    Ok(())
}
