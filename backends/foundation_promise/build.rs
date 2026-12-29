//! Build script that generates wire types and `ConnectRPC` service code from `proto/`.

use prost::Message;
use prost_types::FileDescriptorSet;

const PROTO: &str = "ewe/promise/v1/promise.proto";

fn main() {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let root = format!("{manifest}/proto");
    let file = format!("{root}/{PROTO}");

    buffa_build::Config::new()
        .files(&[file.as_str()])
        .includes(&[root.as_str()])
        .generate_json(true)
        .generate_views(false)
        .compile()
        .expect("buffa-build: compile promise protos");

    generate_services(&root, &file);
    println!("cargo:rerun-if-changed={root}");
    println!("cargo:rerun-if-env-changed=PROTOC");
}

fn generate_services(root: &str, file: &str) {
    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR");
    let protoc = std::env::var("PROTOC").unwrap_or_else(|_| "protoc".to_string());

    let desc_path = format!("{out_dir}/promise_descriptors.bin");
    let status = std::process::Command::new(&protoc)
        .arg("--include_imports")
        .arg(format!("--descriptor_set_out={desc_path}"))
        .arg(format!("-I{root}"))
        .arg(file)
        .status()
        .expect("run protoc for the descriptor set");
    assert!(status.success(), "protoc descriptor generation failed");

    let bytes = std::fs::read(&desc_path).expect("read descriptor set");
    let fds = FileDescriptorSet::decode(bytes.as_slice()).expect("decode descriptor set");
    let descriptor = fds
        .file
        .iter()
        .find(|f| f.name.as_deref() == Some(PROTO))
        .expect("promise.proto descriptor");

    let mut one = descriptor.clone();
    one.service
        .retain(|s| s.name.as_deref() == Some("PromiseService"));
    assert_eq!(one.service.len(), 1, "service PromiseService not found");
    let code = foundation_connectrpc_codegen::generate_services(&[one]);
    std::fs::write(format!("{out_dir}/promise_service.rs"), code)
        .expect("write promise_service.rs");
}
