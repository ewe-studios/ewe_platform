//! Bind the same choices to the desktop delivery fixtures.
use super::spec::{select_cases, SelectSpec};
use crate::infra::{valtron, LocalDesktopFixture, SignedDesktopFixture};
use ewe_specs::AsyncFixture;
select_cases!(desktop_local, LocalDesktopFixture);
select_cases!(desktop_signed_server, SignedDesktopFixture);
