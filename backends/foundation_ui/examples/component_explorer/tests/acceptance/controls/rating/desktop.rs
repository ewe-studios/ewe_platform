//! Bind Rating to both desktop fixtures.
use super::spec::{rating_cases, RatingSpec};
use crate::infra::{valtron, LocalDesktopFixture, SignedDesktopFixture};
use ewe_specs::AsyncFixture;

rating_cases!(desktop_local, LocalDesktopFixture);
rating_cases!(desktop_signed_server, SignedDesktopFixture);
