//! Register the page scenarios for each desktop fixture.

use super::spec::{pagination_cases, PaginationSpec};
use crate::infra::{valtron, LocalDesktopFixture, SignedDesktopFixture};
use ewe_specs::AsyncFixture;

pagination_cases!(desktop_local, LocalDesktopFixture);
pagination_cases!(desktop_signed_server, SignedDesktopFixture);
