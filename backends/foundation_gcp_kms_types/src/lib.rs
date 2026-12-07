//! Generated Google Cloud Key Management Service (KMS) messages.

/// The generated Cloud KMS messages.
///
/// The include file nests the packages as the proto package tree nests them,
/// so a message is `proto::google::cloud::kms::v1::EncryptRequest`, an
/// operation is `proto::google::longrunning::Operation`, and a failure is
/// `proto::google::rpc::Status`.
#[allow(
    clippy::all,
    clippy::pedantic,
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_imports,
    unused_qualifications,
    rustdoc::all
)]
pub mod proto {
    include!(concat!(env!("OUT_DIR"), "/kms_proto.rs"));
}
