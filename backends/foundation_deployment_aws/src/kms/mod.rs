//! The Amazon Web Services (AWS) key management service (KMS) test resource.

mod amazon;
mod util;
mod wire;

pub use amazon::{AwsKmsDeployment, AwsKmsTestResource};
