//! The Amazon Web Services (AWS) key management service (KMS) test resource.

mod amazon;
mod util;

pub use amazon::{AwsKmsDeployment, AwsKmsTestResource};
