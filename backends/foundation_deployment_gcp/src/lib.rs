//! Google Cloud Platform (GCP) deployment providers for Foundation.
//!
//! `foundation_deployment` stays the central deployment crate. A provider that
//! speaks one cloud lives in its own `foundation_deployment_<platform>` crate.
//!
//! The `kms` module is added by the next step. It starts localgcp or reaches
//! the real account, makes the key ring and two keys, and returns them as a
//! typed deployment.
