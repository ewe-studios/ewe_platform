//! Integration tests for the `protoc-gen-connect-ewe` compiler plugin.

use std::io::Write;
use std::process::{Command, Stdio};

use prost::Message;

const BIN: &str = env!("CARGO_BIN_EXE_protoc-gen-connect-ewe");

#[test]
fn empty_code_generator_request_produces_valid_response() {
    let request = prost_types::compiler::CodeGeneratorRequest::default();
    let mut input = Vec::new();
    request.encode(&mut input).expect("encode request");

    let mut child = Command::new(BIN)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn protoc-gen-connect-ewe");
    child
        .stdin
        .take()
        .expect("stdin handle")
        .write_all(&input)
        .expect("write request bytes");

    let output = child.wait_with_output().expect("wait for plugin");
    assert!(output.status.success(), "{output:?}");
    let response = prost_types::compiler::CodeGeneratorResponse::decode(output.stdout.as_slice())
        .expect("decode response");
    assert_eq!(response.file.len(), 1);
    assert_eq!(response.file[0].name.as_deref(), Some("_connectrpc.rs"));
}
