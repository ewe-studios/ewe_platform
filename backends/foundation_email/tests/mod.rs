//! Integration and unit tests for `foundation_email`.

#[cfg(feature = "aws-ses")]
mod aws_ses;
mod cloudflare_rest;
mod memory;
mod mock_http;
mod validation;
