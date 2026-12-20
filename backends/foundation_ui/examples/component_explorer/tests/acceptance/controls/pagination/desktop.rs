//! Register the page scenarios for each desktop fixture.

use super::spec::{cases, PaginationSpec};
use crate::infra::{valtron, LocalDesktopFixture, SignedDesktopFixture};
use ewe_specs::AsyncFixture;

cases!(desktop_local, LocalDesktopFixture);
cases!(desktop_signed_server, SignedDesktopFixture);
