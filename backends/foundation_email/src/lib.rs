//! Cross-platform transactional email sender crate.
//!
//! This crate defines one asynchronous trait, [`EmailSender`], and typed message
//! structs for native and WebAssembly (Wasm) targets. It provides an in-memory
//! recorder for tests, a Cloudflare Email Sending Representational State
//! Transfer (REST) provider, a Cloudflare Workers binding provider, and an
//! Amazon Web Services (AWS) Simple Email Service (SES) version 2 provider.

pub mod error;
pub mod providers;
pub mod sender;
pub mod types;

pub use error::EmailError;
#[cfg(feature = "aws-ses")]
pub use providers::aws_ses::{AwsCredentials, AwsSesEmailSender};
#[cfg(all(feature = "wasm-cf-binding", target_family = "wasm"))]
pub use providers::cloudflare_binding::CloudflareBindingEmailSender;
pub use providers::cloudflare_rest::CloudflareRestEmailSender;
pub use providers::memory::{MemoryEmailSender, SentEmail};
pub use sender::EmailSender;
pub use types::{EmailAddress, EmailLimits, EmailMessage, EmailReceipt};
