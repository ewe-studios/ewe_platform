//! Build script: generate the Cloud KMS protobuf messages.
//!
//! Generate the message types for the Cloud KMS service and its resources.
//! The gRPC backend uses binary Protocol Buffers. The deployment uses JSON.
//! The vendored protocol files define the API. The build runs `protoc` through
//! `buffa-build` and writes the generated module tree into `OUT_DIR`.

fn main() {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let root = format!("{manifest}/proto");
    let kms = format!("{root}/google/cloud/kms/v1");
    // The long-running operation answer and its status type: `DeleteCryptoKey`
    // returns `google.longrunning.Operation`, and that message carries a
    // `google.rpc.Status` when it fails.
    let files = [
        format!("{kms}/service.proto"),
        format!("{kms}/resources.proto"),
        format!("{root}/google/longrunning/operations.proto"),
        format!("{root}/google/rpc/status.proto"),
    ];

    buffa_build::Config::new()
        .files(&files)
        .includes(&[root.as_str()])
        // The deployment provider shares these messages over REST.
        .generate_json(true)
        // Owned messages only: the client sends and receives owned values, so
        // the zero-copy views are not used and only cost build time.
        .generate_views(false)
        // One include file that nests the generated packages as the proto
        // package tree nests them.
        .include_file("kms_proto.rs")
        .compile()
        .expect("buffa-build: compile the Cloud KMS protos");

    println!("cargo:rerun-if-changed={root}");
    println!("cargo:rerun-if-env-changed=PROTOC");
}
