//! Google Cloud Platform (GCP) deployment providers for Foundation.
//!
//! `foundation_deployment` stays the central deployment crate. A provider that
//! speaks one cloud lives in its own `foundation_deployment_<platform>` crate.
//!
//! The `kms` module starts localgcp or reaches the real account, makes the key
//! ring and two keys, and returns them as a typed deployment. [`Deployable`]
//! and [`test_client`] are re-exported, so a consumer depends on this crate
//! alone.

pub mod kms;

pub use foundation_deployment::providers::kms::{test_client, KmsLayer};
pub use foundation_deployment::traits::Deployable;
