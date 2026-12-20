//! Bind the same choices to the desktop delivery fixtures.
use super::spec::{desktop_cases, SelectSpec};
use crate::infra::{valtron, LocalDesktopFixture, SignedDesktopFixture};
use ewe_specs::AsyncFixture;
desktop_cases!(desktop_local, LocalDesktopFixture);
desktop_cases!(desktop_signed_server, SignedDesktopFixture);
