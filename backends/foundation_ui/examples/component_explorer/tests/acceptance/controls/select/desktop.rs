//! Bind the same choices to the desktop delivery fixtures.
use super::spec::{cases, SelectSpec};
use crate::infra::{valtron, LocalDesktopFixture, SignedDesktopFixture};
use ewe_specs::AsyncFixture;
cases!(desktop_local, LocalDesktopFixture);
cases!(desktop_signed_server, SignedDesktopFixture);
